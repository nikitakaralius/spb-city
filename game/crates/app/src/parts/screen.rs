use crate::input::{InputEvent, MouseButton};
use crate::launch::FirstPage;
use crate::part::{Part, Setup};
use crate::parts::bridge;
use crate::parts::car::Car;
use crate::parts::player::Player;
use crate::screen::command::Command;
use crate::screen::desk::Desk;
use crate::screen::draw::Ink;
use crate::screen::hero::Hero;
use crate::screen::hud::label::Label;
use crate::screen::instruments::{Instruments, Surroundings};
use crate::screen::last_walk::{Diary, LastWalk};
use crate::screen::layer::{Layer, Place};
use crate::screen::map::big::{MapView, Sight};
use crate::screen::menu::graphics::FrameNews;
use crate::screen::menu::panel::MenuView;
use crate::screen::menu::tips;
use crate::screen::pages::{Page, Pages, Situation};
use crate::screen::shown::Shown;
use crate::screen::start::StartView;
use crate::world::{Request, World};
use canvas::Canvas;
use gpu::draw::Counters;
use play::net::nickname;
use render::camera::Camera;
use render::frame_view::FrameView;
use render::sky::WeatherKind;
use render::stage::Stage;
use render::time_of_day::TimeOfDay;
use shared::js::round;
use shared::motion::PlayerMode;
use shared::view::CameraMatrices;
use world::player::Arrival;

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
    /// Сколько было нарисовано к началу отсчёта.
    drawn: Counters,
    news: FrameNews,
}

impl FrameCounter {
    fn count(&mut self, now: f64, processor: f64, drawn: Counters) {
        self.frames += 1;
        let passed = now - self.since;
        if passed >= COUNT_TIME {
            let frame = passed / f64::from(self.frames);
            (self.news.fps, self.news.frame, self.news.processor) = (round(1000. / frame), frame, processor);
            self.news.calls = drawn.calls.wrapping_sub(self.drawn.calls) / self.frames;
            self.news.triangles = (drawn.triangles - self.drawn.triangles) / f64::from(self.frames);
            (self.since, self.frames, self.drawn) = (now, 0, drawn);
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
    /// Город один раз уже был готов. Дальше догружается даль, кнопку входа из-за неё не прячут.
    can_enter: bool,
    diary: Diary,
}

impl Screen {
    pub fn new(setup: &mut Setup) -> Self {
        let storage = &*setup.platform.storage;
        let pages = Pages::new(nickname::clean(&storage.get(nickname::KEY).unwrap_or_default()), LastWalk::read(storage));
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
            can_enter: false,
            diary: Diary::default(),
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub const fn is_typing(&self) -> bool {
        self.pages.is_typing()
    }

    /// Строка сверху экрана на пару секунд.
    pub fn say(&mut self, text: impl Into<String>, now: f64) {
        self.pages.say(text, now);
    }

    /// Строка, которая сейчас сверху экрана.
    pub fn words(&self) -> Option<&str> {
        self.pages.words()
    }

    /// Убирает строку сверху экрана.
    pub fn hide_words(&mut self) {
        self.pages.hide_toast();
    }

    /// Подписи над памятниками, которые видно с высоты.
    pub fn show_sight_labels(&mut self, are_on: bool) {
        self.pages.show_labels(are_on);
    }

    /// Забирает первую просьбу, которую понимает эта часть: `take(|command| match command { Command::Volume(level) => Some(*level), _ => None })`.
    pub fn take<T>(&mut self, pick: impl Fn(&Command) -> Option<T>) -> Option<T> {
        let (at, found) = self.asked.iter().enumerate().find_map(|(at, command)| Some((at, pick(command)?)))?;
        self.asked.remove(at);
        Some(found)
    }

    /// Просит от имени игрока, как из меню.
    pub fn ask(&mut self, command: Command) {
        self.asked.push(command);
    }

    pub fn page(&self) -> Page {
        self.pages.page()
    }

    /// Камера последнего кадра: по ней ставят метки.
    pub const fn camera(&self) -> &CameraMatrices {
        &self.camera
    }

    /// Забирает мышь или отпускает её.
    pub const fn capture(&mut self, is_wanted: bool) {
        self.wants_capture = Some(is_wanted);
    }

    /// Закрывает меню и карту, чтобы нажать кнопку боя.
    pub fn free_cursor(&mut self) {
        self.enter(true);
        self.capture(false);
    }

    /// Сразу в игру или на страницу входа.
    pub fn enter(&mut self, is_in_game: bool) {
        self.pages.open(if is_in_game { Page::Game } else { Page::Start }, [0.; 2]);
        self.capture(is_in_game);
    }

    fn has_card(&self) -> bool {
        self.last.battle.as_ref().is_some_and(|battle| battle.page.card.is_some())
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
        Command::Return(LastWalk { at, yaw_degrees, time, .. }) => {
            world.outdoors.set_time(time);
            world.outdoors.day.snap();
            world.player.body.jump_to(Arrival::Walk { at, yaw_degrees });
        }
        Command::Battle(is_battle) => {
            if world.launch.is_battle != is_battle {
                world.ask(Request::CrossOver);
            }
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
            bridge::toggle(world);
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
    let is_alone = crate::parts::net::server_of(world).is_none();
    let loading = (world.is_veiled && !screen.can_enter).then(|| {
        if *left == usize::MAX {
            return (0., "Строю город".to_owned());
        }
        let whole = screen.most_left.max(1);
        ((whole - left) as f64 / whole as f64, format!("Строю кварталы: осталось {left}"))
    });
    let way_back = screen.pages.way_back().filter(|_| !launch.is_battle);
    StartView { is_battle: launch.is_battle, loading, is_alone, way_back }
}

/// Запоминает место прогулки: в следующий раз с него можно продолжить.
fn write_diary(world: &mut World) {
    let World { screen, player, ground, outdoors, launch, platform, moment, is_veiled, .. } = world;
    let is_walking = !*is_veiled && !matches!(screen.pages.page(), Page::Start | Page::Map) && player.mode != PlayerMode::Intro;
    if is_walking && !launch.is_battle && !launch.is_bench {
        let place = || LastWalk {
            at: [player.x, player.y],
            yaw_degrees: player.yaw.to_degrees(),
            time: outdoors.day.time(),
            street: ground.street_name(player.x, player.y, 90.).unwrap_or_default().to_owned(),
        };
        if screen.diary.keep(&*platform.storage, moment.now, place) {
            screen.pages.remember(LastWalk::read(&*platform.storage));
        }
    }
}

/// Подпись, которую просит лицензия карты.
fn show_credit(desk: &mut Desk) {
    let credit = Label { text: CREDIT.to_owned(), ink: Ink::new(10., 500, "rgba(255,255,255,.75)") };
    desk.put("credit", credit, Place::new(desk.width() - 10., desk.height() - 2., [1., 1.]).faded(0.6));
}

/// Раскладывает весь экран.
fn lay_out(world: &mut World, stage: &mut Stage) {
    let now = world.moment.now;
    let at = [world.player.x, world.player.y];
    let situation = tips_situation(world);
    if world.left < usize::MAX {
        world.screen.most_left = world.screen.most_left.max(world.left);
        world.screen.can_enter |= world.left == 0;
    }
    let start = start_view(world);
    let World { screen, player, ground, outdoors, window, is_veiled, platform, sights, .. } = world;
    let Screen { shown, layer, pages, instruments, hero, camera, counter, .. } = screen;
    let is_bare = pages.is_bare() && pages.page() == Page::Game;
    let scene = &mut stage.scene;
    let size = scene.size;
    layer.begin(&mut scene.store, [window.width, window.height], window.pixel_ratio);
    pages.begin();
    let mut desk = Desk { layer, store: &mut scene.store, now };
    if !is_bare {
        hero.show(&mut desk, &*platform.files, *is_veiled);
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
            is_tuning: pages.page() == Page::Graphics,
            has_opened_menu: pages.has_opened_menu(),
        };
        instruments.show(&mut desk, pages.spots(), shown, &mut sights.landmarks.labels, &around);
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
        finish: shown.finish,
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
    pages.show_start(&mut desk, &start);
    if !is_bare {
        show_credit(&mut desk);
    }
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
        let World { screen, ground, player, launch, outdoors, moment, is_veiled, .. } = world;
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
            is_ready: !*is_veiled || screen.can_enter,
            has_card,
        };
        let before = screen.pages.page();
        let is_taken = screen.pages.handle(event, &situation);
        // поверх итога боя меню не открывается
        if has_card && before == Page::Game && screen.pages.page() == Page::Menu {
            screen.pages.open(Page::Game, situation.at);
        }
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
        world.player.scene.is_menu_open = matches!(screen.pages.page(), Page::Menu | Page::Graphics);
        world.is_map_open = screen.pages.page() == Page::Map && !launch.is_battle;
    }

    fn show(world: &mut World, _: &mut Stage, _: &FrameView, camera: &Camera, _: f64) {
        world.screen.camera = CameraMatrices { world: camera.world, projection: camera.projection };
    }

    fn step(world: &mut World, stage: &mut Stage, _: f64) {
        Car::report(world);
        Player::report(world);
        write_diary(world);
        let processor = world.pacer.cpu_time();
        world.screen.counter.count(world.moment.now, processor, stage.renderer.counters());
        // чего не взяла ни одна часть, то забыто
        world.screen.asked.clear();
    }

    fn draw_over(world: &mut World, stage: &mut Stage, _: f64) {
        lay_out(world, stage);
        let Screen { layer, shown, last, .. } = &mut world.screen;
        let gun = shown.gun;
        *last = std::mem::take(shown);
        layer.render(&mut stage.renderer, &mut stage.scene.store, gun);
    }
}
