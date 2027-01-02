//! Улицы: поток машин, светофоры, трамваи, суда и кортеж.
//!
//! Образец: `client/src/engine/page/traffic/street-traffic.ts`, `player/surroundings.ts` и `boot/startup/traffic.ts`.

mod extras;
mod life;
mod requests;

use crate::pacing::Chore;
use crate::part::{Part, Setup};
use crate::world::World;
use extras::Extras;
pub use extras::step_gulls;
use render::camera::Camera;
use render::frame::MovingVehicle;
use render::frame_view::FrameView;
use render::post::{VehicleBox, VehicleTrack};
use render::stage::Stage;
use shared::math::Vec3;
use shared::motion::PlayerMode;
use shared::traffic::TrafficSignals;
use std::collections::HashMap;
use std::sync::Arc;
use world::physics::standing::StandingCars;
use world::traffic::cars::{CarTraffic, StreetPerson, TrafficCar, Viewer};
use world::traffic::drawing::{ParkedTile, StreetState, VehicleDrawing, VehicleMeshes, VehicleScene, VehicleView, WaterLook};
use world::traffic::motorcade::Siren;
use world::traffic::ships::ShipTraffic;
use world::traffic::street::{NearbyRoads, random_car_model};
use world::traffic::trams::{BellKind, StreetTram, StreetTrams, TramRails};

/// Наводнение началось, и улицы под водой: рисуются одни суда.
const FLOODED: f64 = 0.0;
const UNDER_WATER: f64 = 1.7;
/// С такой высоты улиц не видно: они стоят и не рисуются.
pub const TOO_HIGH: f64 = 420.;

/// Звонок трамвая.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bell {
    pub at: [f64; 2],
    /// метров до игрока
    pub distance: f64,
    pub kind: BellKind,
}

/// Чей след запомнен.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Mover {
    Car(u32),
    Tram(u32, usize),
}

/// Поток машин, трамваи, суда и светофоры.
pub struct Streets {
    pub traffic: CarTraffic,
    /// стоящие и битые машины, среди них машина игрока
    pub standing: StandingCars,
    pub trams: StreetTrams,
    pub ships: ShipTraffic,
    pub rails: TramRails,
    pub signals: TrafficSignals,
    /// дороги вокруг игрока, где ездят машины
    pub roads: NearbyRoads,
    /// кого пропускают машины; кладёт часть `people`
    pub walkers: Vec<StreetPerson>,
    /// кто идёт к трамваю или от него: x, y, z; кладёт часть `people`
    pub tram_passengers: Vec<[f64; 3]>,
    /// звонки этого кадра
    pub bells: Vec<Bell>,
    /// новость о сирене кортежа; нет: слышно то же, что и раньше
    pub siren: Option<Siren>,
    /// когда заказать кортеж: игрока уже перенесли туда, где он проедет
    motorcade: requests::Motorcade,
    nearby: Arc<[usize]>,
    /// суда уже у причалов
    is_berthed: bool,
    /// улицы прогнали один раз под заставкой
    is_warm: bool,
    /// доля обычного числа людей и машин в прошлом кадре
    crowd: f64,
    tracks: HashMap<Mover, VehicleTrack>,
    extras: Extras,
    drawing: VehicleDrawing,
    meshes: VehicleMeshes,
}

impl Streets {
    pub fn new(setup: &mut Setup) -> Self {
        let drawing = VehicleDrawing::new();
        let signals = TrafficSignals::new(setup.city);
        Self {
            traffic: CarTraffic::new(Arc::clone(setup.city), &signals, random_car_model),
            standing: StandingCars::default(),
            trams: StreetTrams::new(setup.city),
            ships: ShipTraffic::default(),
            rails: TramRails::new(setup.city),
            signals,
            roads: NearbyRoads::default(),
            walkers: vec![],
            tram_passengers: vec![],
            bells: vec![],
            siren: None,
            motorcade: requests::Motorcade::default(),
            nearby: Arc::default(),
            is_berthed: false,
            is_warm: false,
            crowd: 1.,
            tracks: HashMap::new(),
            extras: Extras::new(&mut setup.stage.scene),
            meshes: VehicleMeshes::new(&mut setup.stage.scene, &drawing),
            drawing,
        }
    }

    /// Машины потока и трамваи исчезают: бой или другое место.
    fn empty(&mut self) {
        self.traffic.clear();
        self.trams.trams.clear();
        self.ships.ships.clear();
        self.ships.moored.clear();
        self.is_berthed = false;
    }

    /// Перебирает едущие машины и вагоны для сглаживания.
    pub fn visit_vehicles(&mut self, visit: &mut dyn FnMut(&mut VehicleTrack, &MovingVehicle)) {
        let Self { traffic, trams, tracks, .. } = self;
        let cars = traffic.cars().iter().map(|car| (Mover::Car(car.id), moving_car(car)));
        let movers: Vec<_> = cars.chain(trams.trams.iter().flat_map(moving_sections)).collect();
        if tracks.len() > movers.len() * 2 + 16 {
            tracks.retain(|mover, _| movers.iter().any(|(own, _)| own == mover));
        }
        for (mover, vehicle) in movers {
            visit(tracks.entry(mover).or_default(), &vehicle);
        }
    }
}

fn moving_car(car: &TrafficCar) -> MovingVehicle {
    let height = if car.is_bus { 3.7 } else { 2.3 };
    MovingVehicle {
        place: Vec3::new(car.x, car.y, car.z),
        yaw: car.yaw,
        size: VehicleBox { half_width: car.half_width + 0.2, half_length: car.half_length + 0.25, height },
    }
}

fn moving_sections(tram: &StreetTram) -> impl Iterator<Item = (Mover, MovingVehicle)> {
    const SIZE: VehicleBox = VehicleBox { half_width: 1.45, half_length: 7.6, height: 4. };
    let (id, height) = (tram.id, tram.height.unwrap_or(0.));
    let sections = tram.place.into_iter().flat_map(|place| place.sections).enumerate();
    sections.map(move |(index, section)| {
        (Mover::Tram(id, index), MovingVehicle { place: Vec3::new(section.x, section.y, height), yaw: section.yaw, size: SIZE })
    })
}

fn street_state(water: f64) -> StreetState {
    if water > UNDER_WATER {
        StreetState::UnderWater
    } else if water > FLOODED {
        StreetState::Flooded
    } else {
        StreetState::Open
    }
}

fn viewer_of(world: &World) -> Viewer {
    let player = &world.player;
    Viewer {
        x: player.x,
        y: player.y,
        ground: player.ground,
        yaw: player.yaw,
        eye_height: player.eye_height,
        is_walking: player.mode == PlayerMode::Walk,
    }
}

impl Part for Streets {
    fn connect(world: &mut World, _: &mut Stage) {
        if !world.launch.is_battle {
            life::berth(world);
        }
    }

    fn stream(world: &mut World, _: &mut Stage, _: f64) {
        let World { streets, ground, player, city, .. } = world;
        streets.nearby = Arc::clone(streets.roads.update(city, &ground.roads_near(player.x, player.y, 1)));
    }

    fn live(world: &mut World, stage: &mut Stage, dt: f64) {
        world.streets.bells.clear();
        world.streets.siren = None;
        life::step(world, stage, dt);
        life::tell_props(world);
    }

    fn show(world: &mut World, stage: &mut Stage, view: &FrameView, _: &Camera, dt: f64) {
        if view.is_veiled && !world.streets.is_warm && world.town.around.waiting() + world.town.around.streaming.missing() == 0 {
            world.streets.is_warm = true;
            life::step(world, stage, 0.05);
        }
        extras::show(world, stage);
        if view.eye_height > TOO_HIGH {
            world.streets.meshes.hide(&mut stage.scene);
            return;
        }
        let viewer = viewer_of(world);
        let World { streets, car, town, outdoors, random, player, window, pacer, .. } = world;
        let water = outdoors.flood.water_level();
        let look = VehicleView {
            dt,
            viewer: Viewer { x: view.x, y: view.y, ground: view.ground, yaw: view.yaw, eye_height: view.eye_height, ..viewer },
            quality: stage.scene.graphics.level(),
            is_weak: stage.scene.graphics.care.is_weak,
            screen_rows: Some(window.height * window.pixel_ratio),
            is_winter: view.sky.winter > 0.5,
            parked_version: town.around.version() as f64 + f64::from(car.crash.version()) / 4096.,
        };
        let sea = &outdoors.drawing.sea;
        let Streets { traffic, standing, trams, ships, rails, drawing, meshes, .. } = streets;
        let (player_car, parked) = car.in_traffic();
        let hero = drawing.draw(
            &look,
            VehicleScene {
                traffic,
                traffic_lag: pacer.pending(Chore::Cars),
                street: street_state(water),
                player_car,
                standing_cars: standing,
                parked: &mut parked.map(|ParkedTile { origin, cars }| ParkedTile { origin, cars }),
                trams: &mut trams.trams,
                ridden_tram: player.body.tram.tram(),
                ships,
                water: WaterLook { level: water, wave_height: &|x, y| sea.height(x, y) },
                rails,
                random,
            },
        );
        meshes.show(&mut stage.scene, drawing, &look, hero);
    }

    fn step(world: &mut World, _: &mut Stage, _: f64) {
        requests::obey(world);
    }

    fn arrive(world: &mut World, _: &mut Stage) {
        world.streets.traffic.clear();
        requests::arrive(world);
    }
}
