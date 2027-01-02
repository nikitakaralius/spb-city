//! Поездки по настоящему городу с одинаковыми нажатиями: путь сверяется со старой игрой. Снимает `game/tools/rides-reference.ts`.

use std::sync::{Arc, LazyLock};

use canvas::Studio;
use city::tiles::CityGenerator;
use play::car::{
    CarControls, CarSpot, CarStreet, CarTiles, Crash, CrashEvent, CrashMoment, DriveEvent, DriverLook, Obstacles, PlayerCar, Ride, RoadGrip,
};
use serde::Deserialize;
use shared::city::{City, tile_index_at};
use shared::driving::drive::PedalKeys;
use shared::driving::vehicles::vehicles;
use shared::random::SeededRandom;
use shared::traffic::TrafficSignals;
use world::physics::driving::Crew;
use world::physics::ground::CityGround;
use world::physics::standing::{StandingCar, StandingCars};
use world::traffic::cars::{CarOptions, CarTraffic};
use world::traffic::street::{NearbyRoads, random_car_model};
use world::traffic::trams::TramRails;

use crate::plan_kit;

const ACCURACY: f64 = 1e-6;
/// Как часто записан путь, кадры.
const EVERY: usize = 20;

static CITY: LazyLock<Arc<City>> = LazyLock::new(|| {
    let file = |name: &str| std::fs::read(format!("{}/../../../client/data/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    Arc::new(City::open(&file("city.bin"), &file("roads/routes.json")).unwrap())
});

#[derive(Deserialize)]
struct Trip {
    name: String,
    at: [f64; 3],
    heading: f64,
    model: usize,
    winter: f64,
    tiles: Vec<usize>,
    parked: [f64; 4],
    traffic: Vec<[f64; 5]>,
    waiting: [f64; 4],
    probes: Vec<[f64; 4]>,
    legs: Vec<[f64; 8]>,
    track: Vec<Vec<f64>>,
    events: Vec<serde_json::Value>,
    exit: [f64; 3],
    left: [f64; 4],
    bodies: Vec<[f64; 4]>,
}

/// Город вокруг одной поездки.
pub struct Town {
    ground: CityGround,
    tiles: CarTiles,
    obstacles: Obstacles,
    traffic: CarTraffic,
    pub standing: StandingCars,
    rails: TramRails,
    roads: NearbyRoads,
    is_winter: bool,
}

fn open_tiles(generator: &mut CityGenerator, ground: &mut CityGround, numbers: &[usize]) -> CarTiles {
    let mut tiles = CarTiles::default();
    for &number in numbers {
        let buildings = generator.building_tile(number);
        let fences: Vec<[f64; 5]> =
            buildings.fences.iter().map(|part| [part.from[0], part.from[1], part.to[0], part.to[1], part.top]).collect();
        let fences = fences.iter().map(|part| part.map(|value| f64::from(value as f32))).collect::<Vec<_>>();
        if !fences.is_empty() {
            ground.add_fences(number, &fences);
        }
        tiles.add_buildings(&buildings);
        tiles.add_street(&generator.street_tile(number));
    }
    tiles
}

impl Town {
    pub fn new(generator: &mut CityGenerator, tiles: &[usize], is_winter: bool) -> Self {
        let mut ground = CityGround::new(Arc::clone(&CITY));
        let tiles = open_tiles(generator, &mut ground, tiles);
        let traffic = CarTraffic::new(Arc::clone(&CITY), &TrafficSignals::new(&CITY), random_car_model);
        Self {
            ground,
            tiles,
            obstacles: Obstacles::default(),
            traffic,
            standing: StandingCars::default(),
            rails: TramRails::new(&CITY),
            roads: NearbyRoads::default(),
            is_winter,
        }
    }

    pub fn look_around(&mut self, x: f64, y: f64) {
        let near = self.ground.roads_near(x, y, 1);
        self.roads.update(&CITY, &near);
    }

    pub fn street(&mut self) -> CarStreet<'_> {
        CarStreet {
            ground: &self.ground,
            tiles: &mut self.tiles,
            obstacles: &mut self.obstacles,
            traffic: &mut self.traffic,
            standing: &mut self.standing,
            trams: &[],
            rails: &self.rails,
            roads: &self.roads,
            scenery: None,
            is_winter: self.is_winter,
            own_parked: None,
            blows: None,
        }
    }

    fn add_traffic(&mut self, cars: &[[f64; 5]]) {
        let graph = &mut self.traffic.streets.graph;
        let edge = CITY.roads.iter().find_map(|road| graph.road_edges(road.index).next()).unwrap();
        let arc = graph.arc_of(edge, 1);
        let lane = self.traffic.streets.lane(arc, 0);
        for &[x, y, z, yaw, speed] in cars {
            let mut car = self.traffic.build_car(lane, 0.0, CarOptions::default(), &mut SeededRandom::new(1));
            (car.x, car.y, car.z, car.yaw, car.speed) = (x, y, z, yaw, speed);
            (car.half_length, car.half_width, car.is_bus, car.convoy) = (2.2, 0.95, false, None);
            self.traffic.push(car);
        }
    }
}

fn place(car: &StandingCar) -> [f64; 4] {
    [car.x, car.y, car.yaw, car.z]
}

fn row(car: &PlayerCar, look: DriverLook, traffic: usize) -> Vec<f64> {
    let state = &car.state;
    vec![
        state.x,
        state.y,
        state.heading,
        state.speed,
        state.side_speed,
        state.yaw_rate,
        state.ground,
        state.pitch,
        state.roll,
        state.heave,
        state.slope_pitch,
        state.slope_roll,
        car.cap,
        car.distance,
        f64::from(car.hits),
        f64::from(u8::from(car.is_stuck)),
        look.yaw,
        look.pitch,
        car.eye.y,
        traffic as f64,
    ]
}

fn assert_near(actual: &[f64], expected: &[f64], what: &str) {
    assert_eq!(actual.len(), expected.len(), "{what}");
    for (index, (a, b)) in actual.iter().zip(expected).enumerate() {
        assert!((a - b).abs() <= ACCURACY, "{what}, число {index}: {a} вместо {b}\n{actual:?}\n{expected:?}");
    }
}

fn expected_events(trip: &Trip) -> Vec<(String, f64)> {
    trip.events.iter().map(|event| (event[0].as_str().unwrap().to_string(), event[1].as_f64().unwrap_or(0.0))).collect()
}

fn named(event: &DriveEvent) -> (String, f64) {
    let (name, strength) = match *event {
        DriveEvent::Bump { volume, .. } => ("bump", volume),
        DriveEvent::Honk => ("honk", 0.0),
        DriveEvent::RailThud(strength) => ("rail", strength),
        DriveEvent::StuckChanged(_) => ("hud", 0.0),
    };
    (name.to_string(), strength)
}

fn ride(generator: &mut CityGenerator, trip: &Trip) {
    let name = &trip.name;
    let mut town = Town::new(generator, &trip.tiles, trip.winter > 0.5);
    let (mut car, mut look, mut crash) = (PlayerCar::default(), DriverLook::default(), Crash::default());
    let [x, y, ground] = trip.at;
    town.look_around(x, y);

    // машина игрока встаёт у обочины, потом он берёт другую модель
    assert!(car.park_near(&mut town.street(), CarSpot { x, y, heading: trip.heading, ground }), "{name}: место");
    let parked = *town.standing.get(car.parked().unwrap()).unwrap();
    assert_near(&place(&parked), &trip.parked, &format!("{name}: стоянка"));
    car.is_ready = true;
    assert!(car.board(&mut town.standing, &mut look));
    let spot = CarSpot { x: parked.x, y: parked.y, heading: parked.yaw, ground: parked.z + 0.15 };
    assert!(car.take_vehicle(&mut town.standing, trip.model, spot, &mut look));
    assert_eq!(car.car.garage.profile.id, vehicles()[trip.model].id);
    car.car.camera.next_view();

    town.add_traffic(&trip.traffic);
    let [x, y, z, yaw] = trip.waiting;
    town.standing.add(StandingCar { x, y, z, yaw, color_seed: 0.5, ..StandingCar::default() });
    for &[x, y, heading, blocked] in &trip.probes {
        let answer = car.blocked_at(&mut town.street(), CarSpot { x, y, heading, ground: spot.ground });
        assert_eq!(f64::from(answer as u8), blocked, "{name}: кузов в точке {x} {y} {heading}");
    }

    let road = RoadGrip { wet: if town.is_winter { 0.0 } else { 0.3 }, winter: trip.winter };
    let (mut random, mut now, mut frame, mut events) = (SeededRandom::new(1), 1000.0, 0, Vec::new());
    for &[frames, dt, gas, steering, handbrake, clutch, glance, back] in &trip.legs {
        if back != 0.0 {
            car.return_to_road(&mut town.street(), &mut look);
            events.push(("hud".to_string(), 0.0));
        }
        look.yaw += glance;
        for step in 0..frames as usize {
            now += dt * 1000.0;
            town.look_around(car.state.x, car.state.y);
            let controls = CarControls {
                gas,
                steering,
                keys: PedalKeys { is_back: gas < 0.0, is_partial: false },
                handbrake: handbrake != 0.0,
                clutch: clutch != 0.0 && step == 0,
            };
            let mut around = Ride { crash: &mut crash, people: None, road, time: now / 1000.0, random: &mut random };
            let news = car.step(&mut town.street(), &mut look, controls, &mut around, dt);
            events.extend(news.events.iter().map(named));
            let moment = CrashMoment { now, player: [car.state.x, car.state.y], road };
            crash.step(&mut town.street(), None, &moment, &mut random);
            frame += 1;
            if frame % EVERY == 0 {
                let actual = row(&car, look, town.traffic.cars().len());
                assert_near(&actual, &trip.track[frame / EVERY - 1], &format!("{name}: кадр {frame}"));
            }
        }
    }

    let expected = expected_events(trip);
    assert_eq!(
        events.iter().map(|event| &event.0).collect::<Vec<_>>(),
        expected.iter().map(|event| &event.0).collect::<Vec<_>>(),
        "{name}"
    );
    for (actual, expected) in events.iter().zip(&expected) {
        assert_near(&[actual.1], &[expected.1], name);
    }
    let crunches = crash.take_events().iter().filter(|event| matches!(event, CrashEvent::Crunch { .. })).count();
    assert!(crunches >= car.hits as usize, "{name}: удары слышно");
    assert_near(&car.exit_spot(&mut town.street(), &Crew::default(), None), &trip.exit, &format!("{name}: выход"));
    car.leave(&mut town.standing);
    assert_near(&place(town.standing.get(car.parked().unwrap()).unwrap()), &trip.left, &format!("{name}: оставлена"));
    let bodies: Vec<_> = town.standing.iter().filter(|(id, _)| Some(*id) != car.parked()).map(|(_, body)| place(body)).collect();
    assert_eq!(bodies.len() + 1, trip.bodies.len(), "{name}: битые машины");
    for (actual, expected) in bodies.iter().zip(&trip.bodies) {
        assert_near(actual, expected, &format!("{name}: битая машина"));
    }
}

#[test]
fn езда_одинаковые_нажатия_тот_же_путь_что_в_старой_игре() {
    // Arrange
    let trips: Vec<Trip> = serde_json::from_str(include_str!("rides.json")).unwrap();
    let mut generator = CityGenerator::new(Arc::new(plan_kit::open_plan()), Studio::fingerprint());

    // Act, Assert: сверка внутри поездки, чтобы видеть первый разошедшийся кадр
    for trip in &trips {
        assert_eq!(tile_index_at(trip.at[0], trip.at[1]), Some(trip.tiles[4]));
        ride(&mut generator, trip);
    }
}
