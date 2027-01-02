//! Что слышно и что под рукой вокруг игрока, бит в бит. Отпечатки снимает `game/tools/surroundings-reference.ts`.

use std::collections::HashMap;
use std::sync::LazyLock;

use serde_json::Value;
use shared::city::{CITY_MIN_X, CITY_MIN_Y, tile_index_at};
use shared::digest::{Dice, Digest};
use shared::geometry::Mesh;
use shared::landmarks::{LandmarkTops, TopsCollector};
use shared::motion::PlayerMode;
use shared::random::Random;
use world::physics::ground::{CityGround, Roof, SurfaceKind};
use world::physics::standing::{CarId, StandingCar};
use world::physics::surroundings::{Around, Ear, Gulls, Listener, SoundLevels, StreetCar, Trees, look_nearby, near_cars};

use crate::ground::open_city;

const COLUMNS: usize = 65;
const METRO_ENTRANCE: u8 = 4;

static REFERENCE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("surroundings.json")).unwrap());

struct Luck<'a>(&'a mut Dice);

impl Random for Luck<'_> {
    fn unit(&mut self) -> f64 {
        self.0.unit()
    }
}

fn origin_of(tile: usize) -> [f64; 2] {
    [CITY_MIN_X + (tile % COLUMNS) as f64 * 500.0, CITY_MIN_Y + (tile / COLUMNS) as f64 * 500.0 + 500.0]
}

fn levels_print(ground: &CityGround, trees: &HashMap<usize, Vec<f32>>, dice: &mut Dice) -> String {
    let mut digest = Digest::new();
    let trees_in = |tile: usize| trees.get(&tile).map(|places| Trees { origin: origin_of(tile), places: places.into() });
    for i in 0..20000 {
        let road = &ground.city.roads[dice.below(ground.city.roads.len() as u32) as usize].points;
        let at = dice.below(road.len() as u32 / 2) as usize * 2;
        let place = [road[at], road[at + 1]].map(|value| f64::from(value) + dice.between(-90.0, 90.0));
        let SoundLevels { water, green, road, fort } = SoundLevels::measure(ground, place, i % 50 == 0, trees_in);
        digest.numbers(&[water, green, road, fort]);
    }
    digest.hex()
}

fn traffic_print(dice: &mut Dice) -> String {
    let mut digest = Digest::new();
    for _ in 0..3000 {
        let listener = Listener { x: dice.between(-20.0, 20.0), y: dice.between(-20.0, 20.0), yaw: dice.between(-4.0, 4.0) };
        let cars: Vec<StreetCar> = (0..12)
            .map(|voice| {
                let (x, y, speed) = (dice.between(-110.0, 110.0), dice.between(-110.0, 110.0), dice.between(0.0, 20.0));
                StreetCar { voice, x, y, speed, is_big: dice.below(2) == 1 }
            })
            .collect();
        for car in near_cars(cars, &listener, 6) {
            digest.numbers(&[car.car as f64, car.distance, car.speed, car.pan, f64::from(u8::from(car.is_big))]);
        }
    }
    digest.hex()
}

fn gulls_print(dice: &mut Dice) -> String {
    let mut digest = Digest::new();
    let mut gulls = Gulls::default();
    for i in 0..600 {
        let step = f64::from(i);
        let water = if i % 100 < 30 { 0.05 } else { 0.5 };
        gulls.step(0.016, [step * 3.0, -step], water, i > 400 && i < 450, &mut Luck(dice));
        for gull in gulls.instances([300.0, -200.0], (step + 1.0) * 16.0) {
            digest.numbers(&gull);
        }
    }
    digest.hex()
}

fn nearby_print(ground: &CityGround, dice: &mut Dice) -> String {
    use PlayerMode::{Car, Roof, Top, Tram, Walk};
    let mut digest = Digest::new();
    let entrances: Vec<_> = ground.city.street_nodes.iter().filter(|node| node.kind == METRO_ENTRANCE).collect();
    for i in 0..6000 {
        let (near, reach) = if i % 3 == 0 {
            ([-538.5, -552.3], 250.0)
        } else {
            let node = entrances[dice.below(entrances.len() as u32) as usize];
            ([node.x, node.y], 45.0)
        };
        let at = near.map(|value| value + dice.between(-reach, reach));
        let mode = [Walk, Walk, Walk, Walk, Roof, Tram, Top, Car][dice.below(8) as usize];
        let nearby = look_nearby(&ground.city, &[], mode, at, true, false);
        digest.text(nearby.action.map_or("", |action| action.label())).text(nearby.station.as_deref().unwrap_or(""));
    }
    digest.hex()
}

fn roof_at(x: f64, y: f64) -> f64 {
    if ((x / 6.0).floor() + (y / 6.0).floor()).abs() % 3.0 == 0.0 { -1.0 } else { 4.0 + x.floor().abs() % 23.0 }
}

/// Плита памятника над клетками от -400 до 400.
fn slab() -> LandmarkTops {
    let corners = [[-400.0, 20.0, 400.0], [400.0, 55.0, 400.0], [400.0, 20.0, -400.0], [-400.0, 30.0, -400.0]];
    let positions = corners.iter().flat_map(|&[x, y, z]| [x, y, z, 0.0]).collect();
    let mut collector = TopsCollector::default();
    collector.add(&Mesh { positions, indices: vec![0, 1, 2, 0, 2, 3], ..Mesh::default() });
    let mut tops = LandmarkTops::default();
    tops.add(&collector.finish());
    tops
}

fn tops_print(ground: &CityGround, trees: &HashMap<usize, Vec<f32>>, dice: &mut Dice) -> String {
    let mut digest = Digest::new();
    for i in 0..30000 {
        let (x, y) = (dice.between(-1500.0, 1500.0), dice.between(-1500.0, 1500.0));
        let height = if i % 10 == 0 { dice.between(150.0, 200.0) } else { dice.between(0.0, 60.0) };
        let water = if i % 7 == 0 { 1.2 } else { -2.2 };
        let is_loading = tile_index_at(x, y).is_some_and(|tile| !trees.contains_key(&tile));
        let surface = ground.surface(x, y, height, water, || if is_loading { Roof::Loading } else { Roof::At(roof_at(x, y)) });
        let is_solid = ground.is_solid(x, y, height, water, || Some(roof_at(x, y)));
        let kind = match surface.kind {
            SurfaceKind::Ground => 0.0,
            SurfaceKind::Water => 1.0,
            SurfaceKind::Roof => 2.0,
            SurfaceKind::Sight => 3.0,
            SurfaceKind::Loading => 4.0,
        };
        digest.numbers(&[surface.height, kind, f64::from(u8::from(is_solid))]);
    }
    digest.hex()
}

#[test]
fn look_around_everywhere_matches_old_game() {
    // Arrange
    let mut ground = CityGround::new(open_city());
    ground.landmark_tops = slab();
    let mut dice = Dice::new(17);
    let trees =
        (0..COLUMNS * COLUMNS).step_by(2).map(|tile| (tile, (0..3000).map(|_| dice.between(0.0, 500.0) as f32).collect())).collect();

    // Act
    let levels = levels_print(&ground, &trees, &mut dice);
    let traffic = traffic_print(&mut dice);
    let gulls = gulls_print(&mut dice);
    let nearby = nearby_print(&ground, &mut dice);
    let tops = tops_print(&ground, &trees, &mut dice);

    // Assert
    let prints = serde_json::json!({ "levels": levels, "traffic": traffic, "gulls": gulls, "nearby": nearby, "tops": tops });
    assert_eq!(prints, REFERENCE["prints"]);
}

fn street(ground: &CityGround, mode: PlayerMode, eye_height: f64) -> Around<'_> {
    Around {
        listener: Listener { x: 300.0, y: -300.0, yaw: 0.0 },
        mode,
        eye_height,
        own_speed: 0.0,
        pour: 2.0,
        is_winter: false,
        is_night: false,
        is_flooded: false,
        time: (12, 0),
        ground,
        trees_in: &|_| None,
        cars: &Vec::new,
        trams: &[],
        voices: 6,
    }
}

#[test]
fn listen_short_frames_speaks_ten_times_second_except_metro() {
    // Arrange
    let ground = CityGround::new(open_city());
    let count = |mode, eye_height| {
        let mut ear = Ear::default();
        (0..60).filter_map(|_| ear.listen(&street(&ground, mode, eye_height), 0.0251)).collect::<Vec<_>>()
    };

    // Act
    let (walk, metro, sky) = (count(PlayerMode::Walk, 1.9), count(PlayerMode::Sub, 1.9), count(PlayerMode::Fly, 500.0));

    // Assert
    assert_eq!([walk.len(), metro.len(), sky.len()], [15, 60, 15]);
    assert!(metro[0].ambience.is_none() && metro[0].place.space.hall == 1.0);
    assert_eq!((walk[0].place.rain, walk[0].traffic.wetness, sky[0].place.rain), (2.0, 1.0, 0.0));
}

#[test]
fn measure_frames_looks_again_after_pause() {
    // Arrange
    let ground = CityGround::new(open_city());
    let mut ear = Ear::default();

    // Act
    let looked: Vec<usize> = (0..9).filter(|_| ear.measure(&street(&ground, PlayerMode::Walk, 1.9), 0.11)).collect();

    // Assert
    assert_eq!(looked, [0, 4, 8]);
}

#[test]
fn of_standing_hears_only_driving_cars_of_other_players() {
    // Arrange
    let driving = StandingCar { is_foreign: true, vx: 3.0, vy: 4.0, ..StandingCar::default() };
    let cars = [driving, StandingCar { vx: 0.1, vy: 0.0, ..driving }, StandingCar { is_foreign: false, ..driving }];

    // Act
    let speeds = cars.map(|car| StreetCar::of_standing(CarId(1), &car).map(|car| car.speed));

    // Assert
    assert_eq!(speeds, [Some(5.0), None, None]);
}
