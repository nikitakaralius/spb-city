pub mod fleet;
mod look;
mod panel;
pub mod seats;

pub use fleet::with_fleet;

use crate::cover;
use crate::input::InputEvent;
use crate::part::{Part, Setup};
use crate::parts::field::fork;
use crate::parts::people::Crossing;
use crate::parts::player::{self, Player};
use crate::world::World;
use look::CarLooks;
use play::car::{
    Advice, Boarding, BoardingNews, CarControls, CarStreet, CarTiles, Crash, CrashEvent, CrashMoment, DriveEvent, DriverLook, Obstacles,
    Pedestrian, PlayerCar, PlayerPlace, Ride, RoadGrip, TurnSignal, get_out,
};
use render::camera::Camera;
use render::camera_rig::CameraPose;
use render::frame::OwnVehicle;
use render::frame_view::FrameView;
use render::stage::Stage;
use shared::driving::drive::PedalKeys;
use shared::js;
use shared::math::clamp;
use shared::motion::PlayerMode;
use sound::car::SlidingBody;
use world::physics::driving::Crew;
use world::physics::loose::StreetCar;
use world::player::{Hold, edge_slowdown};
use world::traffic::drawing::{ParkedTile, PlayerCarDrawing};
use world::traffic::fleet::CityFleet;

/// Сидят в машине: ближняя граница камеры почти у глаз.
const NEAR: f64 = 0.12;
const GAS: [&str; 3] = ["KeyW", "ArrowUp", "Gas"];
const BRAKE: [&str; 3] = ["KeyS", "ArrowDown", "Brake"];
/// Оси ниже дороги под машиной на столько.
const AXLES: f64 = 0.15;

/// Машина игрока: посадка, езда, битые машины и то, как всё это видно.
pub struct Car {
    pub vehicle: PlayerCar,
    pub boarding: Boarding,
    pub crash: Crash,
    /// плитки города глазами кузова; кладёт и убирает их город
    pub tiles: CarTiles,
    /// кто сидит в чужих машинах: пишет сеть
    pub crew: Crew,
    /// что услышать и показать за этот кадр
    pub events: Vec<DriveEvent>,
    pub crunches: Vec<CrashEvent>,
    /// сколько прохожих сбила за кадр
    pub people_hit: usize,
    /// что сказать игроку внизу экрана; забирает экран
    pub said: Option<String>,
    /// поворотник щёлкнул: загорелся или погас
    pub blinked: Option<bool>,
    /// общие машины боя
    pub fleet: CityFleet,
    /// номер общей машины, в которую просится игрок; забирает бой и спрашивает сервер
    pub asked: Option<u8>,
    /// с какого расстояния показывать общие машины; пишет бой
    pub advice: Advice,
    /// игрок пересел со своего руля на другое место: машина стоит вместе с ним
    pub is_wheel_free: bool,
    /// игрок просится за руль: салон пора собирать
    pub wants_cockpit: bool,
    obstacles: Obstacles,
    looks: CarLooks,
    /// короткие нажатия живут до ближайшего шага
    handbrake_tap: bool,
    clutch_tap: bool,
}

impl Car {
    pub fn new(setup: &mut Setup) -> Self {
        Self {
            vehicle: PlayerCar::default(),
            boarding: Boarding::default(),
            crash: Crash::default(),
            tiles: CarTiles::default(),
            crew: Crew::default(),
            events: vec![],
            crunches: vec![],
            people_hit: 0,
            said: None,
            blinked: None,
            fleet: CityFleet::default(),
            asked: None,
            advice: Advice::default(),
            is_wheel_free: false,
            wants_cockpit: false,
            obstacles: Obstacles::default(),
            looks: CarLooks::new(&mut setup.stage.scene),
            handbrake_tap: false,
            clutch_tap: false,
        }
    }

    /// Машина, в которой едет игрок, для сглаживания.
    pub fn own_vehicle(&self) -> Option<OwnVehicle> {
        self.vehicle.own.is_driving.then(|| self.vehicle.own_motion())
    }

    /// Огни и тень своей машины и стоянки вокруг: всё, что от неё нужно рисующему поток.
    pub fn in_traffic(&mut self) -> (Option<PlayerCarDrawing<'_>>, impl Iterator<Item = ParkedTile<'_>>) {
        (self.vehicle.drawing(&mut self.looks.lights), self.tiles.drawn_parked())
    }

    /// Игрок сам за рулём, а не рядом с пустым.
    pub fn is_at_wheel(&self) -> bool {
        self.vehicle.own.is_driving && !self.is_wheel_free
    }

    pub fn is_inside(&self) -> bool {
        self.is_at_wheel() && self.vehicle.car.camera.is_inside()
    }
}

/// Всё, что двигают вместе с машиной. Улица занимает остальной мир.
struct Seat<'a> {
    vehicle: &'a mut PlayerCar,
    boarding: &'a mut Boarding,
    crash: &'a mut Crash,
    crew: &'a Crew,
    look: DriverLook,
    /// прохожие на пути машин
    people: Crossing<'a>,
}

/// Даёт машине улицу. Взгляд водителя и взгляд игрока одно и то же.
fn on_street<T>(world: &mut World, act: impl FnOnce(&mut Seat<'_>, &mut CarStreet<'_>, &mut dyn shared::random::Random) -> T) -> T {
    let World { car, streets, ground, player, outdoors, random, people, props, net, police, moment, .. } = world;
    let mut blows = net.blows(police, moment.now);
    let mut own_random = fork(random);
    let viewer = [player.x, player.y, player.yaw];
    let people = Crossing::new(people, ground, outdoors.flood.water_level(), &mut props.particles.cloud, viewer, &mut own_random);
    let Car { vehicle, boarding, crash, crew, tiles, obstacles, .. } = car;
    let mut street = CarStreet {
        ground,
        tiles,
        obstacles,
        traffic: &mut streets.traffic,
        standing: &mut streets.standing,
        trams: &streets.trams.trams,
        rails: &streets.rails,
        roads: &streets.roads,
        scenery: None,
        is_winter: outdoors.day.sky().winter > 0.5,
        own_parked: vehicle.own.parked,
        blows: blows.as_mut().map(|blows| blows as _),
    };
    let mut seat = Seat { vehicle, boarding, crash, crew, look: DriverLook { yaw: player.yaw, pitch: player.pitch }, people };
    let answer = act(&mut seat, &mut street, random);
    (player.yaw, player.pitch) = (seat.look.yaw, seat.look.pitch);
    answer
}

/// Битые машины, которые ещё несёт: визг их шин.
pub fn sliding(world: &mut World) -> Vec<SlidingBody> {
    on_street(world, |seat, street, _| seat.crash.sliding(street))
}

fn pedestrian(player: &Player) -> Pedestrian {
    let is_busy = player.is_led || player.mode == PlayerMode::Intro || player.body.hold != Hold::Free;
    let place = PlayerPlace { mode: player.mode, x: player.x, y: player.y };
    Pedestrian { place, ground: player.ground, yaw: player.yaw, is_busy }
}

/// Рядом своя стоящая машина или общая машина боя, в которую можно сесть.
pub fn can_board(world: &World) -> bool {
    play::car::can_board(&world.car.vehicle, &world.streets.standing, &pedestrian(&world.player))
}

fn take_news(world: &mut World, news: BoardingNews) {
    match news {
        BoardingNews::TookSeat => {
            world.cover.ask(cover::LONG);
            world.player.mode = PlayerMode::Car;
        }
        BoardingNews::Stood(place) => world.player.body.stand_beside_car(place),
        BoardingNews::GoWalking => {
            player::act(world, 0., Default::default(), |body, moment| body.set_mode(moment, PlayerMode::Walk));
        }
        BoardingNews::Say(text) => world.car.said = Some(text),
    }
}

/// Сесть или выйти.
pub fn switch(world: &mut World) {
    let news = if world.car.vehicle.own.is_driving {
        Some(on_street(world, |seat, street, _| get_out(seat.vehicle, street, seat.crew)))
    } else {
        let (person, is_battle) = (pedestrian(&world.player), world.launch.is_battle);
        if is_battle && fleet::ask(world) {
            return;
        }
        on_street(world, |seat, street, _| seat.boarding.want(seat.vehicle, street.standing, &person, &mut seat.look, is_battle))
    };
    if let Some(news) = news {
        take_news(world, news);
    }
}

/// Ставит застрявшую машину на ближайшую дорогу.
fn return_to_road(world: &mut World) {
    if on_street(world, |seat, street, _| seat.vehicle.return_to_road(street, &mut seat.look)) {
        world.cover.ask(cover::SHORT);
    } else {
        world.car.said = Some("Рядом нет дороги".into());
    }
}

/// Клавиша за рулём. true: больше никому не нужна.
fn press_at_wheel(world: &mut World, code: &str) -> bool {
    let is_braking = world.input.is_any_down(&BRAKE);
    let Car { vehicle, handbrake_tap, clutch_tap, .. } = &mut world.car;
    match code {
        "KeyQ" => vehicle.toggle_turn_signal(TurnSignal::Left),
        "KeyE" => vehicle.toggle_turn_signal(TurnSignal::Right),
        "KeyL" => vehicle.car.camera.next_view(),
        "Backspace" => {
            if world.launch.is_battle {
                return false;
            }
            return_to_road(world);
        }
        _ => {
            match code {
                "Space" => *handbrake_tap = true,
                "Backquote" => *clutch_tap = true,
                "KeyS" | "ArrowDown" if !is_braking => vehicle.state.is_brake_held = false,
                _ => {}
            }
            return false;
        }
    }
    true
}

fn drive(world: &mut World, stage: &Stage, dt: f64) {
    let input = &world.input;
    let gas = input.axis(&GAS, &BRAKE);
    let forward = input.axis(&["KeyW", "ArrowUp"], &["KeyS", "ArrowDown"]);
    let tap = std::mem::take(&mut world.car.handbrake_tap);
    let controls = CarControls {
        gas: clamp(gas, -1., 1.),
        steering: input.axis(&["KeyD", "ArrowRight"], &["KeyA", "ArrowLeft"]),
        keys: PedalKeys { is_back: input.is_any_down(&BRAKE), is_partial: input.is_any_down(&["ShiftLeft", "ShiftRight"]) },
        handbrake: tap || input.is_down("Space"),
        clutch: std::mem::take(&mut world.car.clutch_tap),
    };
    let player = &world.player;
    let way = if forward == 0. { 1. } else { forward };
    let dt = dt * edge_slowdown(player.x, player.y, [js::sin(player.yaw) * way, js::cos(player.yaw) * way]);
    let shared = &stage.scene.shared;
    let road = RoadGrip { wet: shared.wet.number(), winter: shared.winter.number() };
    let time = world.moment.seconds;
    let news = on_street(world, |seat, street, random| {
        let mut ride = Ride { crash: seat.crash, people: Some(&mut seat.people), road, time, random };
        seat.vehicle.step(street, &mut seat.look, controls, &mut ride, dt)
    });
    let World { car, player, props, random, .. } = world;
    let state = &car.vehicle.state;
    (player.x, player.y, player.ground) = (state.x, state.y, state.ground);
    (player.eye_height, player.camera_height) = (car.vehicle.eye.y, car.vehicle.eye.y);
    car.events.extend(news.events);
    car.people_hit += news.people_hit;
    for puff in &news.smoke {
        props.particles.cloud.emit(puff, random);
    }
}

fn step_crash(world: &mut World, stage: &Stage) {
    let shared = &stage.scene.shared;
    let road = RoadGrip { wet: shared.wet.number(), winter: shared.winter.number() };
    let moment = CrashMoment { now: world.moment.now, player: [world.player.x, world.player.y], road };
    on_street(world, |seat, street, random| seat.crash.step(street, Some(&mut seat.people), &moment, random));
    let World { car, town, props, random, .. } = world;
    for spot in car.tiles.take_hidden() {
        town.around.hide_parked(spot);
    }
    for event in car.crash.take_events() {
        match event {
            CrashEvent::Puff(puff) => props.particles.cloud.emit(&puff, random),
            CrashEvent::Crunch { .. } => car.crunches.push(event),
        }
    }
}

impl Part for Car {
    fn handle(world: &mut World, _: &mut Stage, event: &InputEvent) -> bool {
        let InputEvent::KeyDown { code, is_repeat: false } = event else { return false };
        if world.player.is_led || world.player.mode == PlayerMode::Intro {
            return false;
        }
        if code == "KeyF" {
            let wanted = if world.player.mode == PlayerMode::Car { PlayerMode::Walk } else { PlayerMode::Car };
            player::request_mode(world, "car", wanted);
            return true;
        }
        world.car.is_at_wheel() && press_at_wheel(world, code)
    }

    fn walk(world: &mut World, stage: &mut Stage, dt: f64) {
        let car = &mut world.car;
        car.events.clear();
        car.crunches.clear();
        car.people_hit = 0;
        // посадили в другое место: по воздуху, катером или телепортом
        if car.is_at_wheel() && world.player.mode != PlayerMode::Car {
            car.vehicle.leave(&mut world.streets.standing);
        }
        if world.car.is_at_wheel() && !world.player.is_led {
            drive(world, stage, dt);
        }
        let Car { vehicle: PlayerCar { own, state, .. }, .. } = &world.car;
        world.props.passing.driven = own.is_driving.then_some(StreetCar {
            x: state.x,
            y: state.y,
            yaw: state.heading,
            speed: state.speed,
            height: state.ground - AXLES,
            is_bus: false,
            has_alarm: false,
        });
    }

    fn live(world: &mut World, stage: &mut Stage, dt: f64) {
        let person = pedestrian(&world.player);
        if std::mem::take(&mut world.car.wants_cockpit) || play::car::can_board(&world.car.vehicle, &world.streets.standing, &person) {
            let (date, clock) = (world.platform.clock.date(), world.moment.now);
            world.car.vehicle.is_ready |= world.car.looks.prepare(stage, &world.studio, date, clock);
        }
        let delivers = !world.launch.is_battle;
        if !delivers {
            fleet::step(world, dt);
        }
        let news = on_street(world, |seat, street, _| seat.boarding.step(dt, seat.vehicle, street, &person, &mut seat.look, delivers));
        if let Some(news) = news {
            take_news(world, news);
        }
    }

    fn describe(world: &World, view: &mut FrameView) {
        let state = &world.car.vehicle.state;
        (view.car, view.car_turn) = ([state.x, state.y], state.heading);
        view.car_speed = state.speed;
    }

    fn place_camera(world: &mut World, pose: &mut CameraPose, dt: f64) {
        let World { car, player, ground, .. } = world;
        if !car.is_at_wheel() {
            return;
        }
        let look = DriverLook { yaw: player.yaw, pitch: player.pitch };
        let (place, [pitch, roll]) = car.vehicle.aim_camera(look, dt, |x, y| ground.is_inside_building(x, y));
        pose.position = place;
        pose.pitch += pitch;
        pose.roll += roll;
        pose.near = Some(NEAR);
    }

    fn show(world: &mut World, stage: &mut Stage, view: &FrameView, camera: &Camera, dt: f64) {
        if !view.is_veiled {
            step_crash(world, stage);
        }
        look::show(world, stage, view, camera, dt);
    }

    fn show_last(world: &mut World, stage: &mut Stage) {
        world.car.looks.aim(&stage.scene);
    }

    fn arrive(world: &mut World, _: &mut Stage) {
        // машина не едет следом за тем, кого перенесли
        world.car.vehicle.leave(&mut world.streets.standing);
    }
}
