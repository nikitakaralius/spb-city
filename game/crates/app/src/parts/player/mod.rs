//! Игрок: чем он управляет и что с ним происходит. Сами движения в `world::player`, силы и здоровье в `play::health`.

mod around;
mod keys;
mod legs;
mod panel;

pub use around::{Blocks, Traffic};
pub use keys::{held, request_mode};
pub use legs::{Hands, body_of, take_body};
pub use world::player::EYES;

use crate::input::InputEvent;
use crate::launch::StartPlace;
use crate::part::{Part, Setup};
use crate::parts::car;
use crate::parts::sights::Sights;
use crate::screen::pages::Page;
use crate::viewpoints::START;
use crate::world::{Request, World};
use around::Destination;
use legs::{Footing, GameLegs};
use play::health::feet::{Feet, FeetEvent, Ground};
use play::health::{Health, HealthEvent, PlayerBody, Scene};
use render::camera::Camera;
use render::camera_rig::CameraPose;
use render::frame::OwnVehicle;
use render::frame_view::{self, FrameView};
use render::settings::Setting;
use render::stage::Stage;
use render::water::{Vessel, VesselPose};
use shared::js;
use shared::math::{Mat4, Vec3, clamp};
use shared::motion::PlayerMode;
use shared::view::CameraMatrices;
use std::ops::{Deref, DerefMut};
use world::physics::ground::CityGround;
use world::physics::surroundings::{Nearby, look_nearby};
use world::player::{self, Around, CityEdge, Hold, Locomotion, Moment, PendingJump, PlayerEvent};
use world::props::BoatScene;
use world::town::{StreamCenter, Town};

/// Что случилось с игроком. Слушают звук, экран, сеть, машина и частицы.
#[derive(Clone, Debug)]
pub enum News {
    Moved(PlayerEvent),
    Feet(FeetEvent),
    Health(HealthEvent),
}

/// Игрок. Место и взгляд читаются прямо с него: `world.player.x`.
pub struct Player {
    /// ходьба, катер, трамвай, полёт и переносы
    pub body: Locomotion,
    /// присед, подкат, силы и крюк
    pub feet: Feet,
    pub health: Health,
    /// что можно сделать на этом месте
    pub nearby: Nearby,
    pub edge: CityEdge,
    /// меню, бой и выбывание: их пишут экран и бой, остальное игрок узнаёт сам
    pub scene: Scene,
    /// новости этого кадра; те, что случились после картинки, приходят в следующем
    pub news: Vec<News>,
    /// камеру ведёт замер или съёмка, а не игрок
    pub is_led: bool,
    /// летит на истребителе
    pub is_jet: bool,
    /// в этом кадре игрока уже подвинул другой: самолёт, сервер гонки
    pub is_moved: bool,
    fresh: Vec<News>,
    /// куда переносимся: там уже строят город
    expected_at: Option<[f64; 2]>,
    shake: f64,
    boat: BoatScene,
    camera: CameraMatrices,
}

impl Deref for Player {
    type Target = player::Player;

    fn deref(&self) -> &Self::Target {
        &self.body.player
    }
}

impl DerefMut for Player {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.body.player
    }
}

/// Скорость взгляда: радиан на точку.
const LOOK_SPEED: f64 = 0.0021;
const HIGHEST_LOOK: f64 = 1.5;

impl Player {
    pub fn new(setup: &mut Setup) -> Self {
        let mut body = Locomotion::default();
        (body.player.x, body.player.y, body.player.yaw) = (START.x, START.y, START.heading.to_radians());
        Self {
            body,
            feet: Feet::new(setup.launch.is_battle),
            health: Health::new(setup.launch.is_battle),
            nearby: Nearby::default(),
            edge: CityEdge::default(),
            scene: Scene::default(),
            news: vec![],
            is_led: false,
            is_jet: false,
            is_moved: false,
            fresh: vec![],
            expected_at: None,
            shake: 0.,
            boat: BoatScene::new(&mut setup.stage.scene),
            camera: CameraMatrices::default(),
        }
    }

    /// Ставит на место запуска: на землю или в воздух.
    pub fn start(&mut self, place: &StartPlace, ground: &CityGround) {
        let player = &mut self.body.player;
        (player.x, player.y) = (place.x, place.y);
        (player.yaw, player.pitch) = (place.heading.to_radians(), place.tilt.to_radians());
        player.ground = ground.height(place.x, place.y, 30.).unwrap_or(0.15);
        player.mode = if place.height.is_some() { PlayerMode::Fly } else { PlayerMode::Walk };
        player.eye_height = place.height.unwrap_or(player.ground + EYES);
        player.camera_height = player.eye_height;
    }

    /// Место, с которого начинают без просьбы о другом.
    pub fn usual_place() -> StartPlace {
        StartPlace { x: START.x, y: START.y, heading: START.heading, tilt: 0.04_f64.to_degrees(), height: None }
    }

    /// Ставит камеру точно сюда: замер и съёмка ведут её сами.
    pub fn lead(&mut self, [x, y, height]: [f64; 3], yaw: f64, pitch: f64) {
        self.is_led = true;
        self.mode = PlayerMode::Fly;
        (self.x, self.y, self.eye_height, self.camera_height) = (x, y, height, height);
        (self.yaw, self.pitch) = (yaw, pitch);
    }

    /// Тело для правил боя, здоровья и оружия.
    pub fn as_body(&self) -> PlayerBody {
        PlayerBody { is_jet: self.is_jet, ..body_of(self, &self.feet) }
    }

    /// Меняет тело правилами боя или сети.
    pub fn change<T>(&mut self, work: impl FnOnce(&mut PlayerBody, &mut Health, &Scene) -> T) -> T {
        let (mut body, scene) = (self.as_body(), self.scene());
        let answer = work(&mut body, &mut self.health, &scene);
        self.take(&body);
        answer
    }

    /// Ставит тело таким, каким его оставили правила боя или сети.
    pub fn take(&mut self, body: &PlayerBody) {
        self.is_jet = body.is_jet;
        take_body(self, body);
    }

    /// Что сейчас с игрой вокруг тела.
    pub fn scene(&self) -> Scene {
        Scene { is_dead: self.health.life.is_dead(), is_passenger: self.body.hold == Hold::Passenger, ..self.scene }
    }

    /// Поворот катера по строкам и его место в сцене.
    pub fn boat_pose(&self) -> Option<([f64; 9], Vec3)> {
        let heading = self.boat_yaw.unwrap_or(self.yaw);
        let place = Vec3::new(self.x, self.body.boat.body.height, -self.y);
        (self.mode == PlayerMode::Boat).then(|| (self.body.boat.body.rotation(heading), place))
    }

    /// Катер игрока для сглаживания.
    pub fn own_vehicle(&self) -> Option<OwnVehicle> {
        let ([a, b, c, d, e, f, g, h, i], at) = self.boat_pose()?;
        let matrix = Mat4::from_rows([[a, b, c, at.x], [d, e, f, at.y], [g, h, i, at.z], [0., 0., 0., 1.]]);
        Some(OwnVehicle { center: Vec3::new(at.x, at.y + 0.4, at.z), radius: 3.9, matrix, depth: None })
    }
}

/// Даёт игроку дело в городе: перенос, посадку, шаг. Новости дела уходят в [`Player::news`].
pub fn act<T>(world: &mut World, dt: f64, input: player::Input, work: impl FnOnce(&mut Locomotion, &mut Moment<'_>) -> T) -> T {
    act_in(world, dt, input, |body, moment, _| work(body, moment))
}

fn act_in<T>(world: &mut World, dt: f64, input: player::Input, work: impl FnOnce(&mut Locomotion, &mut Moment<'_>, &Town) -> T) -> T {
    let World { player, ground, town, outdoors, streets, car, props, weapon, random, moment: clock, .. } = world;
    let scene = player.scene();
    let seen = player.as_body();
    let Player { body, feet, health, .. } = player;
    let Traffic { ships, festival_ship, trams, buses, wakes, cars } = Traffic::of(streets);
    let water_level = outdoors.flood.water_level();
    let is_winter = outdoors.day.sky().winter > 0.5;
    let blocks = Blocks { town: &town.around, ground, water_level, passing: &cars, streets, car, props };
    let around = Around {
        ground,
        streets: &blocks,
        sea: &outdoors.drawing.sea,
        water_level,
        is_winter,
        ships,
        festival_ship,
        trams,
        buses: &buses,
        wakes: &wakes,
    };
    let mut legs =
        GameLegs { feet, health, hands: weapon, scene, footing: Footing { blocks: &blocks, is_winter }, now: clock.now, body: seen };
    let mut events = vec![];
    let mut moment = Moment { dt, input, around: &around, legs: &mut legs, random, events: &mut events };
    let answer = work(body, &mut moment, &town.around);
    for event in events {
        match event {
            PlayerEvent::StreetsEmptied => world.ask(Request::Arrived),
            PlayerEvent::KeysReleased => world.input.release_all(),
            PlayerEvent::MapClosed => world.is_map_open = false,
            PlayerEvent::Puff(puff) => world.props.particles.cloud.emit(&puff, &mut world.random),
            PlayerEvent::Splash { place, strength } => world.props.particles.cloud.splash(place, strength, &mut world.random),
            PlayerEvent::ViewCut(fade) => world.cover.ask(fade),
            PlayerEvent::CarWanted | PlayerEvent::CarLeft => car::switch(world),
            PlayerEvent::TramBoarded(id) => seat_in_tram(world, id, true),
            PlayerEvent::TramLeft(id) => seat_in_tram(world, id, false),
            event => world.player.fresh.push(News::Moved(event)),
        }
    }
    answer
}

fn seat_in_tram(world: &mut World, id: u32, is_inside: bool) {
    if let Some(tram) = world.streets.trams.get_mut(id) {
        tram.has_player = is_inside;
    }
}

/// Крыша над точкой, если её плитка построена.
pub fn roof_at(world: &World, [x, y]: [f64; 2]) -> Option<f64> {
    let World { town, ground, streets, car, props, .. } = world;
    player::roof_height(&Blocks { town: &town.around, ground, water_level: 0., passing: &[], streets, car, props }, x, y)
}

/// Даёт ногам дело на земле: прыжок с крюка, выстрел крюком.
fn on_feet<T>(world: &mut World, work: impl FnOnce(&mut Feet, &mut Ground<'_>, &CameraMatrices) -> T) -> T {
    let World { player, ground, town, outdoors, streets, car, props, moment, .. } = world;
    let (scene, mut body) = (player.scene(), player.as_body());
    let traffic = Traffic::of(streets);
    let water_level = outdoors.flood.water_level();
    let blocks = Blocks { town: &town.around, ground, water_level, passing: &traffic.cars, streets, car, props };
    let mut footing = Footing { blocks: &blocks, is_winter: outdoors.day.sky().winter > 0.5 };
    let mut ground = Ground { player: &mut body, scene: &scene, world: &mut footing, now: moment.now };
    let answer = work(&mut player.feet, &mut ground, &player.camera);
    take_body(player, &body);
    answer
}

/// Переносит, когда место построится. Вокруг него уже готовят город.
fn step_jump(world: &mut World, stage: &mut Stage, dt: f64) {
    let at = world.player.body.jump().map(|jump| jump.arrival.at());
    let graphics = &stage.scene.graphics;
    if std::mem::replace(&mut world.player.expected_at, at) != at {
        let [far, near] = PendingJump::stream_radii(graphics.settings[Setting::Reach]);
        let centers = at.iter().map(|&[x, y]| StreamCenter { x, y, far, near, penalty: 0. });
        world.town.around.streaming.set_extra(centers.collect());
        if at.is_none() {
            world.sights.landmarks.forget_place();
        }
    }
    let Some(at) = at else { return };
    let (is_mobile, is_behind_veil, now) = (world.platform.is_mobile, world.is_veiled, world.moment.now);
    let (is_plain, has_full_walls) = (graphics.level() < 1, world.town.around.has_right_walls(graphics));
    let has_sights = Sights::prepare_place(world, stage, at);
    act_in(world, dt, player::Input::default(), |body, moment, town| {
        let mut place = Destination { town, is_mobile, is_plain, is_behind_veil, has_full_walls, has_sights };
        body.step_jump(moment, now, &mut place);
    });
}

fn step_body(world: &mut World, stage: &mut Stage, dt: f64) {
    let is_held = world.is_map_open && !world.launch.is_battle && !world.player.is_carried();
    let is_free = !world.player.is_led && world.player.mode != PlayerMode::Intro && !is_held;
    if is_free && !std::mem::take(&mut world.player.is_moved) && world.player.body.jump().is_none() {
        let input = keys::held(&world.input);
        act(world, dt, input, Locomotion::step);
    }
    step_jump(world, stage, dt);
}

fn seen_mode(mode: PlayerMode) -> frame_view::PlayerMode {
    use frame_view::PlayerMode as Seen;
    match mode {
        PlayerMode::Intro => Seen::Intro,
        PlayerMode::Walk => Seen::Walk,
        PlayerMode::Fly | PlayerMode::Jet => Seen::Fly,
        PlayerMode::Boat => Seen::Boat,
        PlayerMode::Car => Seen::Car,
        PlayerMode::Tram => Seen::Tram,
        PlayerMode::Top => Seen::Top,
        PlayerMode::Roof => Seen::Roof,
        PlayerMode::Sub => Seen::Metro,
        PlayerMode::Plane => Seen::Plane,
        PlayerMode::Glide | PlayerMode::Fall => Seen::Glide,
    }
}

impl Part for Player {
    /// Начали в воде или в стене: ставит рядом, на берег или на катер.
    fn connect(world: &mut World, _: &mut Stage) {
        let player = &world.player;
        let (x, y, yaw, pitch) = (player.x, player.y, player.yaw, player.pitch);
        if player.mode == PlayerMode::Walk {
            act(world, 0., player::Input::default(), |body, moment| body.place(moment, [x, y], yaw.to_degrees(), None));
            world.player.pitch = pitch;
            if world.launch.is_in_boat {
                keys::request_mode(world, "boat", PlayerMode::Boat);
            }
        }
    }

    fn handle(world: &mut World, stage: &mut Stage, event: &InputEvent) -> bool {
        if world.player.is_led || world.player.mode == PlayerMode::Intro {
            return false;
        }
        // пока игрок мёртв, игра не получает клавиш и нажатий
        if !world.player.health.life.has_control() {
            return !matches!(event, InputEvent::KeyDown { code, .. } if code == "Escape") && !event.is_for_all();
        }
        match event {
            InputEvent::Look { dx, dy } => {
                let hands: &dyn Hands = &world.weapon;
                let speed = LOOK_SPEED * stage.scene.graphics.settings[Setting::LookSpeed] * hands.look_speed(&world.player.as_body());
                let player = &mut world.player;
                player.yaw += dx * speed;
                player.pitch = clamp(player.pitch - dy * speed, -HIGHEST_LOOK, HIGHEST_LOOK);
                true
            }
            InputEvent::KeyDown { code, is_repeat: false } => keys::press(world, code),
            InputEvent::Focused(false) => {
                let (body, now) = (world.player.as_body(), world.moment.now);
                world.player.feet.blur(&body, now);
                false
            }
            _ => false,
        }
    }

    fn walk(world: &mut World, stage: &mut Stage, dt: f64) {
        world.player.scene.is_map_open = world.is_map_open;
        world.player.scene.is_menu_open = world.screen.page() != Page::Game;
        step_body(world, stage, dt);
        let player = &mut world.player;
        player.shake = player.body.calm_shake(dt);
        player.news = std::mem::take(&mut player.fresh);
        world.props.passing.is_player_swimming = player.is_swimming;
    }

    fn live(world: &mut World, _: &mut Stage, dt: f64) {
        follow_flood(world);
        let seconds = world.moment.seconds;
        act(world, dt, player::Input::default(), |body, moment| body.step_tram_ride(moment, seconds));
        let World { player, city, streets, ground, outdoors, launch, .. } = world;
        let is_flooded = outdoors.flood.water_level() > 0.9;
        let (mode, at) = (player.mode, [player.x, player.y]);
        player.nearby = look_nearby(city, Traffic::of(streets).trams, mode, at, !launch.is_battle, is_flooded);
        let can_return = matches!(mode, PlayerMode::Walk | PlayerMode::Fly | PlayerMode::Boat | PlayerMode::Car);
        if player.edge.step(dt, ground, at, can_return && player.nearby == Nearby::default()) {
            player.news.push(News::Moved(PlayerEvent::Say("Дальше город кончается".into())));
        }
        let boat = player.body.boat;
        outdoors.boat_speed = (mode == PlayerMode::Boat).then(|| boat.speed * js::max(0.2, 1. - boat.body.air_time * 4.));
        if outdoors.boat_speed.is_some() {
            let heading = player.boat_yaw.unwrap_or(0.);
            let pose = VesselPose { x: at[0], y: at[1], heading, half_width: 1.25, length: 7., speed: boat.speed };
            outdoors.vessels.push((Vessel::Player, pose));
        }
    }

    fn describe(world: &World, view: &mut FrameView) {
        let player = &world.player;
        let Locomotion { ride, glide, .. } = &player.body;
        view.mode = seen_mode(player.mode);
        (view.x, view.y, view.ground) = (player.x, player.y, player.ground);
        (view.yaw, view.pitch, view.roll) = (player.yaw, player.pitch, player.roll);
        (view.pitch_offset, view.shake) = (player.pitch_offset, player.shake);
        (view.eye_height, view.camera_height) = (player.eye_height, player.camera_height);
        view.boat_yaw = player.boat_yaw;
        (view.ride_height, view.ride_distance) = (ride.camera.height, ride.distance);
        if let Some(flight) = glide.flight() {
            (view.glider_speed, view.glider_sink) = (flight.speed, flight.sink);
        }
        view.is_jumping = player.body.jump().is_some();
    }

    fn place_camera(world: &mut World, pose: &mut CameraPose, dt: f64) {
        act(world, dt, player::Input::default(), |body, moment| body.place_camera(dt, moment.around, pose));
    }

    fn adjust_camera(world: &mut World, camera: &mut Camera) {
        let player = &world.player;
        let (angles, zoom) = player.feet.view(camera.angles(), player.bob_phase);
        let (height, roll) = player.health.camera(&player.as_body(), camera.position.y, angles[2]);
        camera.position.y = height;
        camera.set_angles([angles[0], angles[1], roll]);
        camera.set_fov(camera.fov() * zoom);
    }

    fn show(world: &mut World, stage: &mut Stage, _: &FrameView, camera: &Camera, _: f64) {
        let player = &mut world.player;
        player.camera = CameraMatrices { world: camera.world, projection: camera.projection };
        let is_rich = stage.scene.graphics.level() > 1;
        player.boat.show(&mut stage.scene, player.boat_pose(), is_rich);
    }

    /// Здоровье и силы: после картинки, как и остальные правила игры.
    fn step(world: &mut World, _: &mut Stage, dt: f64) {
        {
            let World { player, ground, town, outdoors, streets, car, props, .. } = &mut *world;
            let traffic = Traffic::of(streets);
            let water_level = outdoors.flood.water_level();
            let blocks = Blocks { town: &town.around, ground, water_level, passing: &traffic.cars, streets, car, props };
            player.change(|body, health, scene| health.step(body, scene, &blocks, dt));
        }
        for event in world.player.health.take_events() {
            match event {
                HealthEvent::LetGo => {
                    world.input.release_all();
                    on_feet(world, |feet, ground, _| feet.blur(ground.player, ground.now));
                }
                HealthEvent::Revive { x, y, yaw } => act(world, 0., player::Input::default(), |body, moment| {
                    if body.player.mode != PlayerMode::Walk {
                        body.set_mode(moment, PlayerMode::Walk);
                    }
                    body.place(moment, [x, y], yaw.to_degrees(), None);
                }),
                event => world.player.fresh.push(News::Health(event)),
            }
        }
        if !world.player.health.life.has_control() {
            world.input.release_all();
        }
        on_feet(world, |feet, ground, _| feet.frame(ground, dt));
        let player = &mut world.player;
        for event in player.feet.take_events() {
            match event {
                FeetEvent::Dust(puff) => world.props.particles.cloud.emit(&puff, &mut world.random),
                event => player.fresh.push(News::Feet(event)),
            }
        }
    }

    fn arrive(world: &mut World, _: &mut Stage) {
        world.player.nearby = Nearby::default();
    }

    fn sleep(world: &mut World, is_asleep: bool) {
        if is_asleep {
            world.input.release_all();
        }
    }
}

/// Вода на улицах сажает в катер, ушедшая ставит обратно на ноги.
fn follow_flood(world: &mut World) {
    let news = world.outdoors.flood_news;
    if !(news.loses_tram || news.boards_boat || news.is_aground) {
        return;
    }
    act(world, 0., player::Input::default(), |body, moment| {
        if news.loses_tram {
            body.set_mode(moment, PlayerMode::Walk);
        }
        if news.boards_boat {
            body.set_mode(moment, PlayerMode::Boat);
        }
        if news.is_aground {
            let (x, y, yaw) = (body.player.x, body.player.y, body.player.yaw);
            body.place(moment, [x, y], yaw.to_degrees(), None);
        }
    });
}
