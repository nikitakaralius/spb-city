use crate::input::{InputEvent, MouseButton};
use crate::launch::{FirstPage, StartPlace};
use crate::part::{Part, Setup};
use crate::parts::car::Car;
use crate::screen::command::Command;
use crate::screen::desk::Desk;
use crate::screen::draw::{Ink, WHITE};
use crate::screen::hero::Hero;
use crate::screen::hud::label::Label;
use crate::screen::instruments::{Instruments, Surroundings};
use crate::screen::layer::{Layer, Place};
use crate::screen::map::addresses::Stand;
use crate::screen::map::big::{MapView, Sight};
use crate::screen::menu::graphics::FrameNews;
use crate::screen::menu::panel::MenuView;
use crate::screen::menu::tips;
use crate::screen::pages::{Page, Pages, Situation};
use crate::screen::shown::Shown;
use crate::screen::start::StartView;
use crate::world::{Request, World};
use canvas::Canvas;
use play::net::nickname;
use render::camera::Camera;
use render::frame_view::FrameView;
use render::sky::WeatherKind;
use render::stage::Stage;
use render::time_of_day::TimeOfDay;
use shared::js::round;
use shared::motion::PlayerMode;
use shared::view::CameraMatrices;

const CREDIT: &str = "© участники OpenStreetMap";
/// Кадры считают столько миллисекунд.
const COUNT_TIME: f64 = 500.;
/// Вода ниже этого: замёрзшая река, наводнения нет.
const CALM_WATER: f64 = -1.;

/// Частота кадров для настроек графики.
#[derive(Debug, Default)]
struct FrameCounter {
    since: f64,
    frames: u32,
    news: FrameNews,
}

impl FrameCounter {
    fn count(&mut self, now: f64, processor: f64) {
        self.frames += 1;
        let passed = now - self.since;
        if passed >= COUNT_TIME {
            let frame = passed / f64::from(self.frames);
            (self.news.fps, self.news.frame, self.news.processor) = (round(1000. / frame), frame, processor);
            (self.since, self.frames) = (now, 0);
        }
    }
}

/// Приборы, меню, карта и подсказки.
pub struct Screen {
    /// Сюда части кладут то, что показать в этом кадре.
    pub shown: Shown,
    /// Просьбы игрока, которые исполняют другие части. Живут один кадр.
    asked: Vec<Command>,
    /// Что показывали в прошлом кадре: по этому судят о нажатиях.
    last: Shown,
    layer: Layer,
    pages: Pages,
    instruments: Instruments,
    hero: Hero,
    camera: CameraMatrices,
    counter: FrameCounter,
    /// Забрать мышь или отпустить. Решение ждёт конца ввода: там Escape отпускает её сам.
    wants_capture: Option<bool>,
    had_card: bool,
    /// Сколько оставалось догрузить в самом начале.
    most_left: usize,
}

impl Screen {
    pub fn new(setup: &mut Setup) -> Self {
        let pages = Pages::new(nickname::clean(&setup.platform.storage.get(nickname::KEY).unwrap_or_default()));
        Self {
            shown: Shown::default(),
            asked: vec![],
            last: Shown::default(),
            layer: Layer::new(&mut setup.stage.scene.store, setup.studio.clone()),
            pages,
            instruments: Instruments::default(),
            hero: Hero::default(),
            camera: CameraMatrices::default(),
            counter: FrameCounter::default(),
            wants_capture: None,
            had_card: false,
            most_left: 0,
        }
    }

    /// Строка сверху экрана на пару секунд.
    pub fn say(&mut self, text: impl Into<String>, now: f64) {
        self.pages.say(text, now);
    }

    /// Забирает первую просьбу, которую понимает эта часть: `take(|command| match command { Command::Volume(level) => Some(*level), _ => None })`.
    pub fn take<T>(&mut self, pick: impl Fn(&Command) -> Option<T>) -> Option<T> {
        let (at, found) = self.asked.iter().enumerate().find_map(|(at, command)| Some((at, pick(command)?)))?;
        self.asked.remove(at);
        Some(found)
    }

    pub fn page(&self) -> Page {
        self.pages.page()
    }

    /// Камера последнего кадра: по ней ставят метки.
    pub const fn camera(&self) -> &CameraMatrices {
        &self.camera
    }

    fn has_card(&self) -> bool {
        self.last.battle.as_ref().is_some_and(|battle| battle.page.card.is_some())
    }
}

/// Переносит игрока. Летящий остаётся в полёте на своей высоте.
fn move_player(world: &mut World, at: [f64; 2], look: Option<(f64, f64)>) {
    let World { player, ground, .. } = world;
    let (yaw, pitch) = look.unwrap_or((player.yaw, player.pitch));
    let height = (player.mode == PlayerMode::Fly && look.is_none()).then_some(player.eye_height);
    let place = StartPlace { x: at[0], y: at[1], heading: yaw.to_degrees(), tilt: pitch.to_degrees(), height };
    player.start(&place, ground);
    world.ask(Request::Arrived);
}

/// Просьбы о перемещении, которые за кадр никто не взял.
fn obey_late(world: &mut World, command: &Command) {
    let at = [world.player.x, world.player.y];
    let look = (world.player.yaw, world.player.pitch);
    match *command {
        Command::Jump(at) => move_player(world, at, None),
        Command::Stand(Stand { at, yaw, pitch }) => move_player(world, at, Some((yaw, pitch))),
        Command::Mode(PlayerMode::Fly) => world.player.mode = PlayerMode::Fly,
        Command::Mode(PlayerMode::Walk) => move_player(world, at, Some(look)),
        _ => {}
    }
}

/// Просьбы, которые игра исполняет сама. Остальные ждут свою часть.
fn obey(world: &mut World, command: Command) {
    let now = world.moment.now;
    match command {
        Command::Play(name) => {
            world.platform.storage.set(nickname::KEY, &name);
            world.holds_veil = false;
            world.screen.asked.push(Command::Play(name));
        }
        Command::Battle(is_battle) => {
            world.launch.is_battle = is_battle;
            world.screen.pages.open(Page::Start, [world.player.x, world.player.y]);
            world.screen.asked.push(command);
        }
        Command::Time(time) => world.outdoors.set_time(time),
        Command::Weather(weather) => world.outdoors.set_weather(weather),
        Command::Rain => {
            let is_raining = !matches!(world.outdoors.weather(), WeatherKind::Rain | WeatherKind::Storm);
            world.outdoors.set_rain(is_raining);
        }
        Command::Flood => {
            let is_on = !world.outdoors.flood.is_flooding();
            if world.outdoors.set_flood(is_on) {
                let words = if is_on {
                    "Вода поднимается. 19 ноября 1824 года она поднялась на 4 метра 21 сантиметр"
                } else {
                    "Вода уходит"
                };
                world.screen.say(words, now);
            }
        }
        Command::Bridge => {
            let bridge = &mut world.ground.palace_bridge;
            bridge.set_raised(!bridge.is_raising());
        }
        Command::Quality(level) => world.ask(Request::Quality(level)),
        Command::Setting(setting, value) => world.ask(Request::Setting(setting, value)),
        Command::ResetSetting(setting) => world.ask(Request::ResetSetting(setting)),
        Command::ResetSettings => world.ask(Request::ResetSettings),
        Command::FullScreen => world.ask(Request::FullScreen),
        command => world.screen.asked.push(command),
    }
}

fn tips_situation(world: &World) -> tips::Situation {
    let Screen { shown, .. } = &world.screen;
    tips::Situation {
        mode: world.player.mode,
        is_in_jet: shown.jet.is_some(),
        can_leave_plane: shown.can_leave_plane,
        is_flooded: world.outdoors.flood.is_on_streets(),
        is_battle: world.launch.is_battle,
    }
}

fn start_view(world: &World) -> StartView {
    let World { left, launch, screen, .. } = world;
    let loading = (world.is_veiled && *left > 0).then(|| {
        if *left == usize::MAX {
            return (0., "Строю город".to_owned());
        }
        let whole = screen.most_left.max(1);
        ((whole - left) as f64 / whole as f64, format!("Строю кварталы: осталось {left}"))
    });
    let is_lonely = launch.server.as_deref() == Some("");
    StartView { is_battle: launch.is_battle, loading, is_alone: screen.shown.is_alone || is_lonely }
}

/// Подпись, которую просит лицензия карты.
fn show_credit(desk: &mut Desk) {
    let credit = Label { text: CREDIT.to_owned(), ink: Ink::new(10., 400, WHITE) };
    desk.put("credit", credit, Place::new(desk.width() - 10., desk.height() - 2., [1., 1.]).faded(0.6));
}

/// Раскладывает весь экран.
fn lay_out(world: &mut World, stage: &mut Stage) {
    let now = world.moment.now;
    let at = [world.player.x, world.player.y];
    let situation = tips_situation(world);
    if world.left < usize::MAX {
        world.screen.most_left = world.screen.most_left.max(world.left);
    }
    let start = start_view(world);
    let World { screen, player, ground, outdoors, window, is_veiled, .. } = world;
    let Screen { shown, layer, pages, instruments, hero, camera, counter, .. } = screen;
    let is_bare = pages.is_bare() && pages.page() == Page::Game;
    let scene = &mut stage.scene;
    let size = scene.size;
    layer.begin(&mut scene.store, [window.width, window.height], window.pixel_ratio);
    pages.begin();
    let mut desk = Desk { layer, store: &mut scene.store, now };
    if !is_bare {
        hero.show(&mut desk, *is_veiled);
    }
    if pages.has_hud() {
        let around = Surroundings {
            ground,
            at,
            yaw: player.yaw,
            height: player.eye_height,
            situation,
            water_level: outdoors.flood.water_level(),
            camera,
            are_labels_on: pages.are_labels_on(),
            is_paused: pages.page() != Page::Game,
        };
        instruments.show(&mut desk, pages.spots(), shown, &around);
        if let Some(table) = shown.roster.as_ref().filter(|_| pages.is_roster_open()) {
            crate::screen::hud::people::show_roster(&mut desk, table);
        }
    }
    let volume = shown.volume.unwrap_or_default();
    let view = MenuView {
        situation,
        time: outdoors.day.time(),
        weather: outdoors.weather(),
        is_flooding: outdoors.flood.is_flooding(),
        is_frozen: matches!(outdoors.day.time(), TimeOfDay::Winter | TimeOfDay::Frost) && outdoors.flood.water_level() < CALM_WATER,
        car: shown.car.unwrap_or_default(),
        volume: volume.level,
        is_sound_on: volume.is_on,
    };
    pages.show_menu(&mut desk, ground, &view);
    if pages.page() == Page::Graphics {
        counter.news.size = [size.0, size.1];
        pages.show_graphics(&mut desk, &scene.graphics, &counter.news);
    }
    if pages.page() == Page::Map {
        let stations = if situation.is_battle { vec![] } else { pages.stations(ground) };
        let view = MapView { at, yaw: player.yaw, stations: &stations, finds: &shown.finds };
        let marks = &mut shown.map_marks;
        let mut overlay = |canvas: &mut Canvas, sight: &Sight| marks.iter_mut().for_each(|draw| draw(canvas, sight));
        pages.show_map(&mut desk, ground, &view, Some(&mut overlay), situation.is_battle);
    }
    if !is_bare {
        show_credit(&mut desk);
    }
    pages.show_start(&mut desk, &start);
    pages.show_toast(&mut desk);
}

impl Part for Screen {
    fn connect(world: &mut World, stage: &mut Stage) {
        let at = [world.player.x, world.player.y];
        let first = match world.launch.first_page {
            Some(page) => page,
            None if world.launch.is_bench => FirstPage::Bare,
            None => FirstPage::Start,
        };
        let Screen { pages, hero, counter, .. } = &mut world.screen;
        counter.news.card = stage.renderer.gpu_name().to_owned();
        match first {
            FirstPage::Start => world.holds_veil = true,
            FirstPage::Bare => pages.strip(),
            FirstPage::Game => pages.open(Page::Game, at),
            FirstPage::Menu => pages.open(Page::Menu, at),
            FirstPage::Map => pages.open(Page::Map, at),
            FirstPage::Graphics => pages.open(Page::Graphics, at),
        }
        if first != FirstPage::Start {
            *hero = Hero::gone();
        }
    }

    fn handle(world: &mut World, _: &mut Stage, event: &InputEvent) -> bool {
        let World { screen, ground, player, launch, outdoors, moment, left, is_veiled, .. } = world;
        let has_card = screen.has_card();
        let situation = Situation {
            ground,
            now: moment.now,
            at: [player.x, player.y],
            mode: player.mode,
            is_battle: launch.is_battle,
            is_armed: screen.last.weapon.as_ref().is_some_and(|hud| hud.is_armed),
            time: outdoors.day.time(),
            volume: screen.last.volume.unwrap_or_default().level,
            is_ready: !*is_veiled || *left == 0,
            has_card,
        };
        let before = screen.pages.page();
        let is_taken = screen.pages.handle(event, &situation);
        let after = screen.pages.page();
        if before != after {
            screen.wants_capture = Some(after == Page::Game && !has_card);
        }
        let commands = std::mem::take(screen.pages.commands());
        commands.into_iter().for_each(|command| obey(world, command));
        // пока на экране итог боя, щелчок мимо кнопок мышь не забирает
        is_taken || (has_card && matches!(event, InputEvent::MouseDown(MouseButton::Left)))
    }

    fn stream(world: &mut World, _: &mut Stage, _: f64) {
        let World { screen, input, launch, .. } = world;
        let has_card = screen.has_card();
        if std::mem::replace(&mut screen.had_card, has_card) != has_card {
            screen.wants_capture = Some(!has_card && screen.pages.wants_capture());
        }
        if let Some(wants) = screen.wants_capture.take() {
            input.wants_capture = wants;
        }
        world.is_map_open = screen.pages.page() == Page::Map && !launch.is_battle;
    }

    fn show(world: &mut World, _: &mut Stage, _: &FrameView, camera: &Camera, _: f64) {
        world.screen.camera = CameraMatrices { world: camera.world, projection: camera.projection };
    }

    fn step(world: &mut World, _: &mut Stage, _: f64) {
        Car::report(world);
        let processor = world.pacer.cpu_time();
        world.screen.counter.count(world.moment.now, processor);
        for command in std::mem::take(&mut world.screen.asked) {
            obey_late(world, &command);
        }
    }

    fn draw_over(world: &mut World, stage: &mut Stage, _: f64) {
        lay_out(world, stage);
        let Screen { layer, shown, last, .. } = &mut world.screen;
        let gun = shown.gun;
        *last = std::mem::take(shown);
        layer.render(&mut stage.renderer, &mut stage.scene.store, gun);
    }
}
