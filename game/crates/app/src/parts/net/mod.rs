//! Сеть: другие игроки, их машины и полиция, общая погода, места в машине. Сами правила в `play::net`.

mod blows;
mod news;
mod scene;
mod show;

pub use scene::view_of;

use crate::input::InputEvent;
use crate::part::{Part, Setup, TrackWalker};
use crate::parts::field::fork;
use crate::parts::player::News;
use crate::screen::command::Command;
use crate::screen::map::search::CityEvent;
use crate::screen::pages::Page;
use crate::world::World;
use play::net::address::choose_server;
use play::net::cabin::{CabinKey, OfflineCabin};
use play::net::nickname;
use play::net::protocol::{Game, ServerMessage};
use play::net::session::{self, NetEvent};
use play::shots::ropes::RopeLayer;
use render::camera::Camera;
use render::frame_view::FrameView;
use render::stage::Stage;
use shared::math::Vec4;
use shared::motion::PlayerMode;
use world::people::stage::screen::StageScreen;
use world::player::{Hold, PlayerEvent};

#[cfg(not(target_arch = "wasm32"))]
use play::net::native::NativeConnector as Wire;
#[cfg(target_arch = "wasm32")]
use play::net::web::WebConnector as Wire;

pub type Session = session::Net<Wire>;

/// Связь с другими играми.
pub struct Net {
    /// Нет, пока игрок не вошёл в город, а без сервера совсем. Пусто и пока сеть сама шагает.
    pub session: Option<Box<Session>>,
    /// Что сервер сказал бою в этом кадре; забирает бой.
    pub messages: Vec<ServerMessage>,
    /// Места в машине, когда сервера нет.
    offline: OfflineCabin,
    ropes: RopeLayer,
    players: Option<StageScreen>,
    officers: Option<StageScreen>,
    lights: Option<Vec4>,
}

/// Ночь под салют, если сейчас светло.
const DARK_ENOUGH: f64 = 0.5;

impl Net {
    pub fn new(_: &mut Setup) -> Self {
        Self {
            session: None,
            messages: vec![],
            offline: OfflineCabin::default(),
            ropes: RopeLayer::default(),
            players: None,
            officers: None,
            lights: None,
        }
    }

    /// Связь есть, сервер назвал номер.
    pub fn is_ready(&self) -> bool {
        self.session.as_ref().is_some_and(|session| session.is_ready())
    }

    /// Время по часам сервера.
    pub fn time(&self, now: f64) -> f64 {
        self.session.as_ref().map_or(now, |session| session.time(now))
    }

    /// Машина этого игрока едет по улицам.
    pub fn has_car_of(&self, driver: i32) -> bool {
        let Some(session) = &self.session else { return false };
        play::net::protocol::PlayerId::try_from(driver).is_ok_and(|driver| session.cars.has(driver))
    }

    /// Открыт ли список мест: тогда цифры выбирают место.
    pub fn is_cabin_open(&self) -> bool {
        let cabin = self.session.as_ref().map_or(&self.offline.cabin, |session| &session.cabin);
        cabin.panel(true).is_some_and(|panel| panel.seats.is_some())
    }

    /// Игру спрятали: слушает сервер, но о себе молчит.
    pub fn listen(world: &mut World) {
        let Some(mut session) = world.net.session.take() else { return };
        let events = scene::within(world, &mut session, |session, scene| session.listen(scene));
        world.net.session = Some(session);
        for event in events {
            news::take(world, event);
        }
    }

    /// Уходит от сервера: из города в бой или обратно.
    pub fn leave(world: &mut World, stage: &mut Stage) {
        if let Some(mut session) = world.net.session.take() {
            scene::within(world, &mut session, |session, scene| session.leave(scene));
        }
        let Net { messages, players, officers, .. } = &mut world.net;
        messages.clear();
        for screen in [players.take(), officers.take()].into_iter().flatten() {
            stage.scene.meshes[screen.mesh].is_on = false;
        }
        world.player.body.hold = Hold::Free;
        share(world);
    }
}

/// Адрес сервера. Пусто: играем без других.
pub fn server_of(world: &World) -> Option<String> {
    let address = choose_server(&world.platform.home.host(), world.launch.server.as_deref());
    address.filter(|_| !world.launch.is_bench)
}

/// Подключается, как только игрок вошёл в город.
fn join(world: &mut World) {
    let is_in_play = !world.is_veiled && world.screen.page() != Page::Start && world.player.mode != PlayerMode::Intro;
    if world.net.session.is_some() || !is_in_play {
        return;
    }
    let Some(address) = server_of(world) else { return };
    let name = nickname::clean(&world.platform.storage.get(nickname::KEY).unwrap_or_default());
    let game = if world.launch.is_battle { Game::Battle } else { Game::City };
    world.net.session = Some(Box::new(Session::new(Wire, address, name, game, world.moment.now)));
}

/// Рассказывает соседям, кто вокруг: людям под пулями, полиции и машине.
fn share(world: &mut World) {
    let World { net, car, police, people, player, weapon, .. } = world;
    let session = net.session.as_ref();
    let crew = session.map_or(&net.offline.cabin.crew, |session| &session.cabin.crew);
    car.crew = crew.clone();
    player.body.hold = match player.body.hold {
        Hold::Race => Hold::Race,
        _ if crew.is_riding() => Hold::Passenger,
        _ => Hold::Free,
    };
    let online = session.map_or(0, |session| session.peers.online());
    weapon.is_online = session.is_some_and(|session| session.is_ready());
    (player.health.is_crowded, police.has_company) = (online > 0, online > 0);
    people.around.guests = session.map_or_else(Vec::new, |session| session.targets());
    police.rivals = session.map_or_else(Vec::new, |session| session.peers.wanted());
    police.officers = session.map_or_else(Vec::new, |session| show::officers(session));
}

/// Без сервера места в машине раздаёт сама игра.
fn step_offline(world: &mut World) {
    if world.launch.is_battle || world.launch.is_bench {
        return;
    }
    let mut cabin = std::mem::take(&mut world.net.offline);
    let now = world.moment.now;
    let said = scene::with_own_car(world, |player, car| cabin.step(player, car, now));
    world.net.offline = cabin;
    for words in said {
        world.screen.say(words, now);
    }
}

fn step_online(world: &mut World, mut session: Box<Session>) {
    let (reports, shots) = (std::mem::take(&mut world.weapon.reports), std::mem::take(&mut world.police.shots));
    news::tell(world, &mut session);
    let mut events = scene::within(world, &mut session, |session, scene| {
        let mut events: Vec<NetEvent> = reports.iter().flat_map(|report| session.shot(report, scene)).collect();
        shots.iter().for_each(|shot| session.officer_shot(shot, scene));
        events.extend(session.step(scene));
        events
    });
    for _ in 0..std::mem::take(&mut world.police.killed) {
        events.push(NetEvent::Fight(session.fight.felled()));
    }
    world.net.session = Some(session);
    for event in events {
        news::take(world, event);
    }
}

fn cabin_key(world: &World, code: &str) -> Option<CabinKey> {
    match code {
        "KeyF" if world.input.is_any_down(&["ShiftLeft", "ShiftRight"]) => Some(CabinKey::Toggle),
        "KeyF" => Some(CabinKey::Leave),
        "Escape" => Some(CabinKey::Escape),
        _ => code.strip_prefix("Digit")?.parse().ok().filter(|seat| *seat < 5).map(CabinKey::Seat),
    }
}

fn press_cabin(world: &mut World, key: CabinKey, is_repeat: bool) -> bool {
    if let Some(mut session) = world.net.session.take() {
        let (is_used, orders) = scene::with_own_car(world, |_, car| {
            let mut orders = vec![];
            (session.cabin.press_key(key, is_repeat, car, &mut orders), orders)
        });
        let said = session.obey(orders);
        world.net.session = Some(session);
        said.into_iter().for_each(|event| news::take(world, event));
        return is_used;
    }
    let mut cabin = std::mem::take(&mut world.net.offline);
    let (is_used, said) = scene::with_own_car(world, |player, car| {
        let mut orders = vec![];
        let is_used = cabin.cabin.press_key(key, is_repeat, car, &mut orders);
        (is_used, cabin.answer(orders, player, car))
    });
    world.net.offline = cabin;
    for words in said {
        world.screen.say(words, world.moment.now);
    }
    if is_used {
        share(world);
    }
    is_used
}

/// Пускает салют над Невой или прекращает его.
fn toggle_salute(world: &mut World) {
    let outdoors = &mut world.outdoors;
    if outdoors.salute_left > 0. {
        outdoors.play_salute(0.);
        return;
    }
    if matches!(outdoors.weather(), render::sky::WeatherKind::Rain | render::sky::WeatherKind::Storm) {
        outdoors.set_rain(false);
    }
    let sky = outdoors.day.sky();
    if sky.night < DARK_ENOUGH {
        use render::time_of_day::TimeOfDay;
        outdoors.set_time(if sky.winter > DARK_ENOUGH { TimeOfDay::Winter } else { TimeOfDay::Night });
    }
    outdoors.play_salute(crate::parts::outdoors::SALUTE);
    world.screen.say("Салют над Невой", world.moment.now);
}

impl Part for Net {
    fn handle(world: &mut World, _: &mut Stage, event: &InputEvent) -> bool {
        let InputEvent::KeyDown { code, is_repeat } = event else { return false };
        if world.screen.page() != Page::Game || world.player.is_led {
            return false;
        }
        cabin_key(world, code).is_some_and(|key| press_cabin(world, key, *is_repeat))
    }

    fn live(world: &mut World, _: &mut Stage, _: f64) {
        let view = view_of(world);
        if let Some(session) = &mut world.net.session {
            session.catch_up(&view);
        }
    }

    fn show(world: &mut World, stage: &mut Stage, _: &FrameView, _: &Camera, _: f64) {
        show::show(world, stage);
    }

    fn show_figures(world: &mut World, stage: &mut Stage, track: TrackWalker<'_>) {
        show::show_figures(world, stage, track);
    }

    fn step(world: &mut World, _: &mut Stage, _: f64) {
        join(world);
        let salute = |command: &Command| matches!(command, Command::Event(CityEvent::Fireworks)).then_some(());
        if world.screen.take(salute).is_some() && !world.launch.is_battle {
            toggle_salute(world);
        }
        while let Some(key) = world.screen.take(|command| if let Command::Cabin(key) = command { Some(*key) } else { None }) {
            press_cabin(world, key, false);
        }
        let has_left = world.player.news.iter().any(|news| matches!(news, News::Moved(PlayerEvent::SeatLeft)));
        if has_left {
            press_cabin(world, CabinKey::Leave, false);
        }
        match world.net.session.take() {
            Some(session) => step_online(world, session),
            None => {
                world.weapon.pleas.clear();
                step_offline(world);
            }
        }
        share(world);
        show::report(world);
    }
}

/// Случай для правил сети: город тратит общий.
fn own_random(world: &mut World) -> shared::random::SeededRandom {
    fork(&mut world.random)
}
