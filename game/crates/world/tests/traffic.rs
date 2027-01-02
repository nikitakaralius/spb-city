//! Сверка потока машин, трамваев, кортежа и судов со старой игрой бит в бит. Отпечатки снимает `game/tools/traffic-reference.ts`.
#![cfg(target_arch = "aarch64")]

use std::collections::HashMap;
use std::f64::consts::PI;
use std::sync::{Arc, LazyLock};

use render::time_of_day::{Sky, TimeOfDay};
use render::water::Sea;
use serde_json::Value;
use shared::city::City;
use shared::digest::Digest;
use shared::js;
use shared::random::SeededRandom;
use shared::traffic::TrafficSignals;
use world::physics::standing::{StandingCar, StandingCars, StruckBody};
use world::traffic::cars::{BodyScale, CarTraffic, PlayerCar, StreetPerson, StreetSurroundings, Viewer};
use world::traffic::drawing::{
    CarLook, DrawnCar, ParkedTile, PlayerCarDrawing, StreetState, VehicleDrawing, VehicleScene, VehicleView, WaterLook,
};
use world::traffic::models::VehicleKind;
use world::traffic::motorcade::MotorcadeCall;
use world::traffic::ships::{Ship, ShipKind, ShipTraffic, Waters};
use world::traffic::street::{NearbyRoads, SignalCrossings, is_road_shut, random_car_model};
use world::traffic::trams::{BellKind, StreetTrams, TramRails, TramSurroundings};

const STEP: f64 = 1.0 / 30.0;

static REFERENCE: LazyLock<HashMap<String, Value>> = LazyLock::new(|| serde_json::from_str(include_str!("traffic.json")).unwrap());

static CITY: LazyLock<Arc<City>> = LazyLock::new(|| {
    let read = |name: &str| std::fs::read(format!("{}/../../../client/data/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    Arc::new(City::decode(&read("city.bin"), &read("roads/routes.json")).unwrap())
});

type Groups = Vec<(&'static str, Vec<f64>)>;

fn add_groups(digest: &mut Digest, groups: &Groups) {
    for (_, numbers) in groups {
        // ноль со знаком минус в машинах ничего не значит
        digest.numbers(&numbers.iter().map(|value| value + 0.0).collect::<Vec<_>>());
    }
}

/// Кадры по секундам: отпечаток вбирает все, числа остаются от последнего.
#[derive(Default)]
struct DrawnFrames {
    second: Option<Digest>,
    rows: Vec<Row>,
}

impl DrawnFrames {
    fn add(&mut self, step: usize, drawing: &VehicleDrawing) {
        let groups = describe_drawing(drawing);
        let mut second = self.second.take().unwrap_or_default();
        add_groups(&mut second, &groups);
        if step.is_multiple_of(30) {
            self.rows.push(Row { step, print: Some(second.hex()), groups });
        } else {
            self.second = Some(second);
        }
    }
}

/// Числа одного момента по группам.
struct Row {
    step: usize,
    /// Отпечаток секунды, если он вбирает и кадры до этого момента.
    print: Option<String>,
    groups: Groups,
}

impl Row {
    fn new(step: usize, groups: Groups) -> Self {
        Self { step, print: None, groups }
    }

    fn print(&self) -> String {
        self.print.clone().unwrap_or_else(|| {
            let mut digest = Digest::new();
            add_groups(&mut digest, &self.groups);
            digest.hex()
        })
    }

    /// Чем момент отличается от полного эталона, если он снят.
    fn describe(&self, scene: &str, index: usize) -> String {
        let path = format!("{}/../../reference/traffic-steps.json", env!("CARGO_MANIFEST_DIR"));
        let Ok(text) = std::fs::read_to_string(path) else { return "полный эталон не снят".into() };
        let expected = &serde_json::from_str::<Value>(&text).unwrap()[scene][index];
        for (name, numbers) in &self.groups {
            let mut flat = vec![];
            flatten(&expected[name], &mut flat);
            if flat.len() != numbers.len() {
                return format!("{name}: чисел {}, было {}", numbers.len(), flat.len());
            }
            let different = (0..flat.len()).find(|&i| flat[i] != numbers[i]);
            if let Some(i) = different {
                return format!("{name}[{i}]: {} вместо {}", numbers[i], flat[i]);
            }
        }
        "числа равны".into()
    }
}

fn flatten(value: &Value, out: &mut Vec<f64>) {
    match value {
        Value::Array(items) => items.iter().for_each(|item| flatten(item, out)),
        other => out.push(other.as_f64().unwrap()),
    }
}

fn assert_same(scene: &str, rows: &[Row]) {
    let expected = REFERENCE[scene].as_array().unwrap();
    assert_eq!(rows.len(), expected.len());
    for (index, (row, expected)) in rows.iter().zip(expected).enumerate() {
        assert!(row.print() == expected.as_str().unwrap(), "{scene}, шаг {}: {}", row.step, row.describe(scene, index));
    }
}

struct SceneSetup {
    name: &'static str,
    at: [f64; 2],
    yaw: f64,
    seed: u32,
    seconds: usize,
    night: f64,
    winter: f64,
    wetness: f64,
    /// На какой секунде вызвать кортеж, ноль: никогда.
    motorcade: usize,
    quality: usize,
    is_weak: bool,
    screen_rows: Option<f64>,
}

impl SceneSetup {
    fn nearby_roads(&self) -> Arc<[usize]> {
        let is_near = |point: [f64; 2]| (point[0] - self.at[0]).abs() < 700.0 && (point[1] - self.at[1]).abs() < 700.0;
        let roads = CITY.roads.iter().filter(|road| road.class <= 3 && road.point_count() >= 2);
        roads.filter(|road| (0..road.point_count()).any(|i| is_near(road.point(i)))).map(|road| road.index).collect()
    }

    fn people(&self) -> Vec<StreetPerson> {
        let person = |i: u32| StreetPerson {
            id: i,
            x: self.at[0] + f64::from((i * 37) % 240) - 120.0,
            y: self.at[1] + f64::from((i * 53) % 200) - 100.0,
            z: 0.0,
            yaw: f64::from(i) * 0.7,
            speed: 1.2,
            is_on_road: i.is_multiple_of(3),
            wait_time: if i % 3 == 1 { 1.0 } else { 0.0 },
        };
        (0..24).map(person).collect()
    }

    fn standing_cars(&self, roads: &[usize]) -> StandingCars {
        let mut cars = StandingCars::default();
        for (i, road) in roads.iter().take(40).enumerate() {
            let [x, y] = CITY.roads[*road].point(0);
            let n = i as f64;
            let sway = [0.02 * n, 0.0, -0.01 * n, 0.0, 0.004 * n, 0.0];
            let scale = BodyScale { height: 1.1, length: 1.2, width: 1.05 };
            cars.add(StandingCar {
                x: x + 3.0,
                y: y + 2.0,
                yaw: n * 0.3,
                kind: VehicleKind::from_index(i % 14).filter(|_| i % 7 != 3),
                color_seed: (n * 0.37) % 1.0,
                lit: if i % 4 == 0 { 7.0 } else { 0.0 },
                is_shown: i % 5 != 0,
                body: (i % 6 == 1).then(|| StruckBody { sway, ..StruckBody::default() }),
                scale: (i % 9 == 2).then_some(scale),
                ..StandingCar::default()
            });
        }
        cars
    }

    fn run(&self) -> [Vec<Row>; 2] {
        let mut drawing = StreetDrawing::new(self);
        let signals = TrafficSignals::new(&CITY);
        let mut traffic = CarTraffic::new(Arc::clone(&CITY), &signals, random_car_model);
        let mut trams = StreetTrams::new(&CITY);
        let mut random = SeededRandom::new(self.seed);
        let sky = Sky { night: self.night, winter: self.winter, wetness: self.wetness, ..TimeOfDay::Day.sky() };
        let roads = self.nearby_roads();
        let mut people = self.people();
        let standing_cars = self.standing_cars(&roads);
        let has_motorcade = self.motorcade > 0;
        let mut viewer = Viewer { x: self.at[0], y: self.at[1], ground: 0.0, yaw: self.yaw, eye_height: 2.0, is_walking: !has_motorcade };
        let mut player_car =
            PlayerCar { x: self.at[0] + 60.0, y: self.at[1] + 30.0, ground: 0.0, yaw: self.yaw, speed: 5.0, side_speed: 0.3 };
        let mut time = f64::from(self.seed) * 1.7;
        let (mut rows, mut news) = (vec![], vec![]);
        for step in 1..=self.seconds * 30 {
            time += STEP;
            viewer.x += js::sin(viewer.yaw) * 1.5 * STEP;
            viewer.y += js::cos(viewer.yaw) * 1.5 * STEP;
            viewer.yaw += 0.1 * STEP;
            for person in people.iter_mut().filter(|person| person.is_on_road) {
                person.x += js::sin(person.yaw) * person.speed * STEP;
                person.y += js::cos(person.yaw) * person.speed * STEP;
            }
            player_car.x += js::sin(player_car.yaw) * 2.0 * STEP;
            player_car.y += js::cos(player_car.yaw) * 2.0 * STEP;
            let calls_motorcade = has_motorcade && step == self.motorcade * 30;
            let is_shut = |road: &_| is_road_shut(&CITY, road, 1.0);
            if calls_motorcade {
                let mut around = StreetSurroundings {
                    viewer,
                    player_car: Some(player_car),
                    people: &people,
                    tram_passengers: &[],
                    standing_cars: &standing_cars,
                    trams: &trams.trams,
                    roads: &roads,
                    is_road_shut: &is_shut,
                    density: 1.0,
                    allows_motorcade: false,
                    sky: &sky,
                    time,
                    clock: &mut || 0.0,
                    random: &mut random,
                };
                let call = MotorcadeCall { faces_player: true, ..MotorcadeCall::default() };
                news.push(f64::from(u8::from(traffic.start_motorcade(call, &mut around))));
            }
            let bells = trams.step(
                STEP,
                &mut TramSurroundings {
                    city: &CITY,
                    player: [viewer.x, viewer.y],
                    is_player_in_the_way: !has_motorcade,
                    signals: &signals.posts,
                    time,
                    block_distance: &|tram| traffic.tram_block_distance(tram),
                    is_free: &|x, y| traffic.is_spot_free(x, y),
                    ground_height: &mut |x, y, _| Some(2.0 + js::sin(x / 90.0) * js::cos(y / 70.0) * 0.5),
                    random: &mut random,
                },
            );

            news.extend(bells.iter().flat_map(|bell| [0.0, f64::from(u8::from(bell.kind == BellKind::Doors))]));
            let mut around = StreetSurroundings {
                viewer,
                player_car: has_motorcade.then_some(player_car),
                people: &people,
                tram_passengers: &[],
                standing_cars: &standing_cars,
                trams: &trams.trams,
                roads: &roads,
                is_road_shut: &is_shut,
                density: 1.0,
                allows_motorcade: false,
                sky: &sky,
                time,
                clock: &mut || 0.0,
                random: &mut random,
            };
            let motorcade = traffic.step(STEP, &mut around);
            if let Some(siren) = motorcade.siren {
                news.extend([siren.at.map_or(0.0, |at| at[0]), siren.distance, f64::from(u8::from(motorcade.is_passing_by))]);
            }
            if step % 30 == 0 || step < 30 {
                rows.push(Row::new(step, describe_street(&traffic, &trams, std::mem::take(&mut news))));
            }
            drawing.draw(self, step, viewer, player_car, &traffic, &mut trams, &standing_cars);
        }
        [rows, drawing.frames.rows]
    }
}

/// Стоянки вокруг места: плитки по 500 м.
fn parked_around([x, y]: [f64; 2]) -> Vec<([f64; 2], Vec<f32>)> {
    let tile = |tile: usize| {
        let origin = [x - 500.0 + (tile % 2) as f64 * 500.0, y - 500.0 + (tile >> 1) as f64 * 500.0];
        let car = |car: usize| {
            let code = (car as f64 * 0.618) % 1.0 + (car % 2) as f64;
            [((car * 37 + tile * 11) % 500) as f64, -(((car * 53) % 500) as f64), car as f64 * 0.7, code].map(|number| number as f32)
        };
        (origin, (0..300).flat_map(car).collect())
    };
    (0..4).map(tile).collect()
}

fn describe_drawing(drawing: &VehicleDrawing) -> Groups {
    let list = |count: usize, copies: &[f32]| {
        let mut numbers = vec![count as f64];
        numbers.extend(copies.iter().map(|number| f64::from(*number)));
        numbers
    };
    let pools = drawing.pools().iter().flat_map(|pool| list(pool.count(), pool.copies())).collect();
    vec![("pools", pools), ("lamps", list(drawing.lamps().count(), drawing.lamps().copies()))]
}

/// То, что из улицы нарисовали бы.
struct StreetDrawing {
    drawing: VehicleDrawing,
    parked: Vec<([f64; 2], Vec<f32>)>,
    ships: ShipTraffic,
    rails: TramRails,
    own_look: CarLook,
    random: SeededRandom,
    frames: DrawnFrames,
}

impl StreetDrawing {
    fn new(scene: &SceneSetup) -> Self {
        Self {
            drawing: VehicleDrawing::new(),
            parked: parked_around(scene.at),
            ships: ShipTraffic::default(),
            rails: TramRails::new(&CITY),
            own_look: CarLook::default(),
            random: SeededRandom::new(77),
            frames: DrawnFrames::default(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw(
        &mut self,
        scene: &SceneSetup,
        step: usize,
        viewer: Viewer,
        player_car: PlayerCar,
        traffic: &CarTraffic,
        trams: &mut StreetTrams,
        standing_cars: &StandingCars,
    ) {
        let is_high = step > scene.seconds * 12 && step < scene.seconds * 18;
        let eye_height = if is_high { 75.0 + (step % 400) as f64 * 0.1 } else { 2.0 };
        let street = match scene.seconds * 30 - step {
            0..45 => StreetState::UnderWater,
            45..90 => StreetState::Flooded,
            _ => StreetState::Open,
        };
        self.own_look.steer_angle = 0.2;
        self.own_look.brake_light = if step % 200 > 100 { 1.0 } else { 0.0 };
        self.own_look.turn_signal = 2;
        let own_car = DrawnCar {
            x: player_car.x,
            y: player_car.y,
            z: 0.1,
            yaw: player_car.yaw,
            pitch: 0.0,
            speed: 2.0,
            kind: VehicleKind::from_index(26).unwrap(),
            color_seed: 0.3,
            scale: [1.0; 3],
            is_body_hidden: false,
            lights: 0,
            bus: None,
        };
        let view = VehicleView {
            dt: STEP,
            viewer: Viewer { eye_height, ..viewer },
            quality: scene.quality,
            is_weak: scene.is_weak,
            screen_rows: scene.screen_rows,
            is_winter: scene.winter > 0.5,
            parked_version: (step / 400) as f64,
        };
        self.drawing.draw(
            &view,
            VehicleScene {
                traffic,
                traffic_lag: (step % 3) as f64 * 0.01,
                street,
                player_car: (scene.motorcade > 0).then_some(PlayerCarDrawing { car: own_car, look: &mut self.own_look }),
                standing_cars,
                parked: &mut self.parked.iter().map(|(origin, cars)| ParkedTile { origin: *origin, cars }),
                ridden_tram: trams.trams.first().map(|tram| tram.id),
                trams: &mut trams.trams,
                ships: &mut self.ships,
                water: WaterLook { level: 0.0, wave_height: &|_, _| 0.0 },
                rails: &self.rails,
                random: &mut self.random,
            },
        );
        self.frames.add(step, &self.drawing);
    }
}

fn describe_street(traffic: &CarTraffic, trams: &StreetTrams, news: Vec<f64>) -> Groups {
    let cars = traffic.cars().iter().flat_map(|car| {
        let (kind, is_bus) = (f64::from(car.kind as u8), f64::from(u8::from(car.is_bus)));
        [kind, is_bus, car.color_seed, car.x, car.y, car.z, car.yaw, car.pitch, car.speed, car.side_shift]
    });
    let trams = trams.trams.iter().flat_map(|tram| {
        let place = tram.place.unwrap();
        let [heading_x, heading_y] = place.heading;
        let height = tram.height.unwrap();
        [place.x, place.y, height, heading_x, heading_y, tram.speed, tram.wait, tram.path_distance, tram.stop_distance]
    });
    vec![("want", vec![traffic.wanted_count()]), ("news", news), ("cars", cars.collect()), ("trams", trams.collect())]
}

const NEVSKY: SceneSetup = SceneSetup {
    name: "Невский",
    at: [700.8, -424.2],
    yaw: 106.0 * (PI / 180.0),
    seed: 11,
    seconds: 60,
    night: 0.0,
    winter: 0.0,
    wetness: 0.0,
    motorcade: 0,
    quality: 2,
    is_weak: false,
    screen_rows: Some(1080.0),
};

fn check(scene: &SceneSetup) {
    // Act
    let [rows, drawn] = scene.run();

    // Assert
    assert_same(scene.name, &rows);
    assert_same(&format!("рисование: {}", scene.name), &drawn);
}

#[test]
fn nevsky_by_day() {
    check(&NEVSKY);
}

#[test]
fn ligovsky_on_rainy_night() {
    check(&SceneSetup {
        name: "Лиговский ночью",
        at: [1900.0, -900.0],
        yaw: 0.4,
        seed: 23,
        night: 0.8,
        wetness: 0.3,
        quality: 1,
        screen_rows: None,
        ..NEVSKY
    });
}

#[test]
fn vasilyevsky_island_in_winter() {
    check(&SceneSetup {
        name: "Васильевский зимой",
        at: [-1500.0, 300.0],
        yaw: 3.0,
        seed: 37,
        winter: 1.0,
        quality: 0,
        is_weak: true,
        screen_rows: None,
        ..NEVSKY
    });
}

#[test]
fn motorcade_on_nevsky() {
    check(&SceneSetup {
        name: "Кортеж на Невском", seed: 41, seconds: 90, motorcade: 12, screen_rows: Some(1500.0), ..NEVSKY
    });
}

#[test]
fn motorcade_on_moskovsky() {
    let scene = SceneSetup {
        name: "Кортеж на Московском",
        at: [200.0, -4200.0],
        yaw: 0.2,
        seed: 59,
        seconds: 90,
        motorcade: 10,
        quality: 0,
        screen_rows: None,
        ..NEVSKY
    };
    check(&scene);
}

fn list(ships: &[Ship]) -> Vec<f64> {
    let numbers = |ship: &Ship| {
        let kind = ShipKind::ALL.iter().position(|kind| *kind == ship.kind).unwrap();
        let kind = if ship.kind == ShipKind::Rowboat { 7 } else { kind };
        [kind as f64, ship.x, ship.y, ship.heading, ship.speed, ship.color_seed, ship.roll]
    };
    ships.iter().flat_map(numbers).collect()
}

fn check_ships(name: &str, at: [f64; 2], is_icy: bool) {
    // Arrange
    let is_water = |x: f64, y: f64| {
        let along = x % 700.0;
        (y - 60.0 * js::sin(x / 400.0)).abs() < 190.0 && along * along + (y - 40.0) * (y - 40.0) > 2500.0
    };
    let waters = Waters { is_water: &is_water, is_bridge: &|x, _| (x - 350.0).abs() < 12.0 };
    let mut random = SeededRandom::new(7);
    let mut traffic = ShipTraffic::default();
    traffic.is_icy = is_icy;
    let berths = [
        ([-40.0, 190.0], ShipKind::Hydrofoil),
        ([-120.0, 185.0], ShipKind::Cruise),
        ([210.0, 250.0], ShipKind::Cruise),
        ([420.0, 320.0], ShipKind::Excursion),
        ([-700.0, 250.0], ShipKind::Tugboat),
        ([900.0, -180.0], ShipKind::Sailboat),
    ];
    for (at, kind) in berths {
        traffic.berth(at, kind, waters, &mut random);
    }
    let mut player = at;
    let empty_traffic = CarTraffic::new(Arc::clone(&CITY), &TrafficSignals::new(&CITY), random_car_model);
    let (mut sea, mut drawing, rails) = (Sea::default(), VehicleDrawing::new(), TramRails::new(&CITY));

    // Act
    let (mut rows, mut frames) = (vec![], DrawnFrames::default());
    for step in 1..=120 * 30 {
        player[0] += 2.0 * STEP;
        traffic.step(STEP, player, waters, &mut random);
        sea.set_time(step as f64 * STEP);
        let view = VehicleView {
            dt: STEP,
            viewer: Viewer { x: player[0], y: player[1], ground: 0.0, yaw: 1.0, eye_height: 3.0, is_walking: false },
            quality: 1,
            is_weak: false,
            screen_rows: (!is_icy).then_some(1080.0),
            is_winter: is_icy,
            parked_version: 0.0,
        };
        drawing.draw(
            &view,
            VehicleScene {
                traffic: &empty_traffic,
                traffic_lag: 0.0,
                street: StreetState::Open,
                player_car: None,
                standing_cars: &StandingCars::default(),
                parked: &mut std::iter::empty(),
                trams: &mut [],
                ridden_tram: None,
                ships: &mut traffic,
                water: WaterLook { level: 0.3, wave_height: &|x, y| sea.height(x, y) },
                rails: &rails,
                random: &mut SeededRandom::new(77),
            },
        );
        frames.add(step, &drawing);
        if step % 30 == 0 {
            rows.push(Row::new(step, vec![("ships", list(&traffic.ships)), ("moored", list(&traffic.moored))]));
        }
    }

    // Assert
    assert_same(name, &rows);
    assert_same(&format!("рисование: {name}"), &frames.rows);
}

#[test]
fn ships_on_open_water() {
    check_ships("суда", [200.0, 0.0], false);
}

#[test]
fn ships_among_ice() {
    check_ships("суда во льду", [-900.0, 60.0], true);
}

#[test]
fn random_models() {
    // Act
    let models: Vec<f64> = (0..2000).map(|i| f64::from(random_car_model(f64::from(i) / 2000.0) as u8)).collect();

    // Assert
    assert_eq!(Digest::new().numbers(&models).hex(), REFERENCE["модели"].as_str().unwrap());
}

#[test]
fn crossings_and_roads_underfoot() {
    // Arrange
    let signals = TrafficSignals::new(&CITY);
    let crossings = SignalCrossings::new(&signals);
    let [center_x, center_y] = [700.0, -400.0];
    let is_near = |point: [f64; 2]| (point[0] - center_x).abs() < 900.0 && (point[1] - center_y).abs() < 900.0;
    let near = CITY.roads.iter().filter(|road| (0..road.point_count()).any(|i| is_near(road.point(i)))).map(|road| road.index);
    let mut roads = NearbyRoads::default();

    // Act
    let mut numbers = vec![roads.update(&CITY, &near.collect()).len() as f64];
    for i in 0..20000_usize {
        let post = &signals.posts[(i * 7919) % signals.posts.len()];
        let n = i as f64;
        let turn = n * 0.37;
        let (x, y) = (post.x + (n * 1.37) % 36.0 - 18.0, post.y + (n * 2.11) % 36.0 - 18.0);
        let crossed = crossings.find(x, y, [js::sin(turn), js::cos(turn)]);
        numbers.extend(crossed.map_or(vec![-1.0], |post| vec![post.x, post.y]));
        let direction = roads.direction_at(&CITY, center_x - 800.0 + (n * 13.7) % 1600.0, center_y - 800.0 + (n * 29.3) % 1600.0);
        numbers.extend(direction.map_or(vec![-1.0], |direction| direction.to_vec()));
    }

    // Assert
    let numbers: Vec<f64> = numbers.iter().map(|number| number + 0.0).collect();
    assert_eq!(Digest::new().numbers(&numbers).hex(), REFERENCE["улица"].as_str().unwrap());
}
