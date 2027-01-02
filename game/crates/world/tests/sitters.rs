//! Сверка сидящих, рыбаков, детей и пассажиров трамваев со старой игрой: эталон снимает `game/tools/sitters-reference.ts`.
#![cfg(target_arch = "aarch64")]

use std::collections::HashMap;
use std::fmt::Write as _;

use render::water::Sea;
use serde_json::Value;
use shared::city::{Road, TILE_SIZE, tile_index_at};
use shared::digest::{Dice, Digest};
use shared::geometry::PropMesh;
use shared::js::{atan2, cos, min, sin};
use shared::random::{Random, SeededRandom};
use world::people::clips::Clip;
use world::people::crowd::person::People;
use world::people::sitters::ice_fishers::ice_fisher_gear;
use world::people::sitters::tile_sitters::SittingTile;
use world::people::sitters::{Sitters, SittersMoment, SittingWeather};
use world::people::street::{StreetCar, StreetWorld};
use world::people::tram_passengers::{PassengerTram, TramMoment, TramPassengers, tram_door_leaf, tram_door_leaves};

fn reference() -> Value {
    serde_json::from_str(include_str!("sitters.json")).unwrap()
}

fn prop_print(mesh: &PropMesh) -> String {
    fn print<const SIZE: usize>(digest: &mut Digest, rows: &[[f64; SIZE]]) {
        digest.numbers(&rows.as_flattened().iter().map(|&number| number as f32).collect::<Vec<_>>());
    }
    let mut digest = Digest::new();
    print(&mut digest, &mesh.positions);
    print(&mut digest, &mesh.normals);
    print(&mut digest, &mesh.colors);
    digest.numbers(&mesh.indices).hex()
}

#[test]
fn build_gear_and_door_leaf_matches_old_game() {
    let reference = reference();
    assert_eq!(prop_print(&ice_fisher_gear()), reference["prints"]["gear"]);
    assert_eq!(prop_print(&tram_door_leaf()), reference["prints"]["doorLeaf"]);
}

/// Берег: вода на севере, дороги и машины сидящим не нужны.
struct Shore;

impl StreetWorld for Shore {
    fn streets(&self) -> &[Road] {
        &[]
    }
    fn is_inside_building(&self, x: f64, y: f64) -> bool {
        sin(x * 0.13) * cos(y * 0.11) > 0.7
    }
    fn is_water(&self, _: f64, y: f64) -> bool {
        y > 60.0
    }
    fn deck_height(&self, _: f64, _: f64, _: f64) -> Option<f64> {
        None
    }
    fn is_on_another_road(&self, _: usize, _: [f64; 2], _: f64, _: [f64; 2]) -> bool {
        false
    }
    fn is_on_tram_rails(&self, _: f64, _: f64) -> bool {
        false
    }
    fn road_direction(&self, _: f64, _: f64) -> Option<[f64; 2]> {
        None
    }
    fn is_road_shut(&self, _: &Road) -> bool {
        false
    }
    fn roads_at_node(&self, _: f64, _: f64) -> &[(usize, usize)] {
        &[]
    }
    fn cars(&self) -> &[StreetCar] {
        &[]
    }
    fn crossing_phase(&self, _: f64, _: f64, _: [f64; 2]) -> Option<f64> {
        None
    }
}

/// Мебель придуманной плитки.
struct Furniture {
    number: u64,
    origin: [f64; 2],
    benches: Vec<f32>,
    playgrounds: Vec<f32>,
    seats: Vec<f32>,
    loose: Vec<f32>,
}

fn furniture(number: u32, origin: [f64; 2]) -> Furniture {
    let mut dice = Dice::new(number + 100);
    let mut rows = |count: usize, row: &dyn Fn(&mut Dice) -> Vec<f64>| -> Vec<f32> {
        (0..count).flat_map(|_| row(&mut dice)).map(|number| number as f32).collect()
    };
    let spot = |dice: &mut Dice| {
        let (x, z, angle) = (dice.between(0.0, 120.0), dice.between(-120.0, 0.0), dice.between(-3.0, 3.0));
        vec![x, 0.0, z, angle, 1.0, 1.0, 1.0, 0.0]
    };
    let benches = rows(30, &spot);
    let playgrounds = rows(4, &spot);
    let seats = rows(12, &|dice| vec![dice.between(0.0, 120.0), dice.between(0.0, 120.0), 0.5, dice.between(-3.0, 3.0)]);
    let loose = rows(40, &|dice| {
        let kind = dice.between(0.0, 7.0).floor();
        let (x, y) = (origin[0] + dice.between(0.0, 120.0), origin[1] + dice.between(0.0, 120.0));
        vec![kind, x, y, dice.between(-3.0, 3.0), dice.unit()]
    });
    Furniture { number: u64::from(number), origin, benches, playgrounds, seats, loose }
}

fn furniture_around([x, y]: [f64; 2], first: u32) -> Vec<Furniture> {
    let corner = |i: u32| [x - 120.0 + f64::from(i & 1) * 120.0, y - 120.0 + f64::from(i >> 1) * 120.0];
    (0..4).map(|i| furniture(first + i, corner(i))).collect()
}

/// Кладёт числа кадров в файл из DUMP, чтобы найти первое расхождение.
fn dump(name: &str, text: &str) {
    if let Ok(path) = std::env::var("DUMP") {
        std::fs::write(format!("{path}.{name}"), text).unwrap();
    }
}

#[test]
fn step_sitters_through_weather_matches_old_game() {
    // Arrange
    let reference = reference();
    let (mut people, mut sitters, sea) = (People::new(), Sitters::default(), Sea::default());
    let mut player = [-590.0, 470.0];
    let mut tiles = furniture_around(player, 0);
    let mut stairs: HashMap<Option<usize>, Vec<f32>> = HashMap::new();
    let (mut now, mut clock, mut version) = (50.0, 1000.0, 1);
    let (mut frames, mut counts, mut text) = (Vec::new(), Vec::new(), String::new());
    // Act
    for frame in 0..400 {
        now += 0.1;
        clock += 0.1 * 1000.0;
        player[0] += 0.4;
        player[1] -= 0.3;
        let stage = frame / 50;
        if frame == 100 || frame == 250 {
            player = if frame == 100 { [-300.0, 150.0] } else { [-520.0, -540.0] };
            tiles = furniture_around(player, frame);
            version += 1;
        }
        if frame % 50 == 0 {
            stairs.clear();
            for i in [-1.0, 0.0, 1.0] {
                let (x, y) = (player[0] + i * 30.0, player[1]);
                let row = [x + 20.0, y + 5.0, 0.0, 1.0, x + 40.0, y + 9.0, 0.6, -0.8];
                stairs.insert(tile_index_at(player[0] + i * TILE_SIZE, player[1]), row.map(|number| number as f32).to_vec());
            }
        }
        let sitting: Vec<SittingTile<'_>> = (tiles.iter().enumerate())
            .map(|(index, tile)| SittingTile {
                index,
                revision: tile.number,
                origin: tile.origin,
                benches: &tile.benches,
                playgrounds: &tile.playgrounds,
                seats: &tile.seats,
                loose: &tile.loose,
            })
            .collect();
        let moment = SittersMoment {
            world: &Shore,
            sea: &sea,
            tiles: &sitting,
            tiles_version: version,
            water_stairs: &|x, y| stairs.get(&tile_index_at(x, y)).map(Vec::as_slice),
            is_chair_home: &|chair| !(frame > 20 && frame < 300 && chair.index == 8),
            weather: SittingWeather {
                winter: if stage == 2 || stage == 5 { 0.9 } else { 0.0 },
                wetness: if stage == 3 { 0.6 } else { 0.0 },
                night: if stage == 4 { 0.8 } else { 0.0 },
            },
            water_level: if stage == 6 && frame % 50 < 25 { 1.0 } else { -2.2 },
            player,
            now,
            clock,
        };
        sitters.step(&mut people, &moment);
        let mut numbers = Vec::new();
        for sitter in sitters.shown() {
            let person = people.get(sitter.id).unwrap();
            let clip = person.act.map_or(-1.0, |act| Clip::all().position(|clip| clip == act.clip).unwrap() as f64);
            numbers.extend([person.x, person.y, person.z, person.heading(), person.seed, person.height_scale, person.speed]);
            numbers.extend([sitter.threshold, f64::from(u8::from(person.sits_in_pair)), clip]);
        }
        let count = sitters.shown().len();
        write!(text, "сидящие кадр {frame} людей {count}").unwrap();
        numbers.iter().for_each(|number| write!(text, " {number}").unwrap());
        text.push('\n');
        let gear = sitters.gear_places(&people, [-500.0, 400.0]);
        let mut digest = Digest::new();
        digest.number(count as f64).numbers(&numbers).numbers(gear.as_flattened());
        for i in 0..40 {
            let (x, y) = (player[0] - 60.0 + f64::from(i) * 3.1, player[1] - 50.0 + f64::from(i) * 2.7);
            let is_free = sitters.obstacles.is_free(x, y) && !Shore.is_inside_building(x, y) && x * x + y * y >= 90.0 && y <= 60.0;
            digest.number(u8::from(is_free));
        }
        frames.push(digest.hex());
        if frame % 50 == 30 {
            counts.push([count, gear.len()]);
        }
    }
    // Assert
    dump("sit", &text);
    let expected: Vec<String> = serde_json::from_value(reference["frames"].clone()).unwrap();
    assert_eq!(serde_json::to_value(counts).unwrap(), reference["counts"]);
    assert_eq!(frames.iter().zip(&expected).position(|(own, old)| own != old), None, "первый разошедшийся кадр");
}

fn track_point(number: u64, distance: f64) -> [f64; 2] {
    [distance - 100.0, 20.0 + number as f64 * 24.0 + sin(distance * 0.02) * 4.0]
}

/// Трамвай едет по своему пути и стоит на остановках.
fn drive(tram: &mut PassengerTram, player: [f64; 2], dt: f64) {
    if tram.wait > 0.0 {
        tram.wait -= dt;
        tram.speed = 0.0;
        if tram.wait <= 0.0 {
            tram.stop_distance += 150.0;
        }
    } else {
        tram.speed = min(9.0, tram.speed + dt * 2.0);
        tram.path_distance += tram.speed * dt;
        if tram.path_distance >= tram.stop_distance {
            tram.wait = 9.0 + tram.number as f64;
        }
        if tram.path_distance > 420.0 {
            (tram.path_distance, tram.stop_distance) = (0.0, 110.0 + tram.number as f64 * 20.0);
        }
    }
    let sections = [7.0, 21.0].map(|back| {
        let [x, y] = track_point(tram.number, tram.path_distance - back);
        let [next_x, next_y] = track_point(tram.number, tram.path_distance - back + 1.0);
        [x, y, atan2(next_x - x, next_y - y)]
    });
    [tram.x, tram.y, _] = sections[0];
    let (dx, dy) = (tram.x - player[0], tram.y - player[1]);
    tram.distance = (dx * dx + dy * dy).sqrt();
    tram.sections = (tram.distance < 220.0).then_some(sections);
}

#[test]
fn step_tram_passengers_for_two_minutes_matches_old_game() {
    // Arrange
    let reference = reference();
    let mut random = SeededRandom::new(21);
    let mut trams = [0u64, 1, 2].map(|number| PassengerTram {
        number,
        z: 0.1 * number as f64,
        speed: 9.0,
        path_distance: number as f64 * 30.0,
        stop_distance: 110.0 + number as f64 * 20.0,
        stop_side_distance: [0.0, 5.0, 9.0][number as usize],
        color_seed: number as f64 * 0.3,
        is_chizhik: number == 2,
        ..PassengerTram::default()
    });
    let (mut people, mut passengers) = (People::new(), TramPassengers::default());
    let (mut player, mut player_yaw) = ([0.0, 12.0], 0.2);
    let (mut frames, mut text) = (Vec::new(), String::new());
    // Act
    for frame in 0..3600 {
        let dt = [1.0 / 30.0, 1.0 / 60.0, 0.05, 0.02][frame % 4];
        trams.iter_mut().for_each(|tram| drive(tram, player, dt));
        let stage = frame / 600;
        let ridden = (stage % 2 == 1).then_some((stage % 3) as u64);
        player = match ridden.and_then(|number| trams[number as usize].sections) {
            Some([[x, y, _], _]) => [x + 0.3, y - 1.0],
            None => [20.0, 12.0],
        };
        player_yaw += 0.003;
        if frame == 3000 {
            passengers.clear(&mut people);
        } else {
            let moment = TramMoment {
                dt,
                player,
                player_yaw,
                ridden,
                path_point: &|index, distance| track_point(index as u64, distance),
                is_inside_building: &|x, y| (x - 40.0).abs() < 6.0 && (y - 8.0).abs() < 4.0,
                ground: &|x, y, level| (x <= 150.0).then(|| min(level, 0.15 + y.abs() * 0.001)),
            };
            passengers.step(&mut people, &mut trams, &moment, &mut random);
        }
        let mut numbers = Vec::new();
        for passenger in passengers.list() {
            let person = people.get(passenger.id).unwrap();
            numbers.extend([person.x, person.y, person.z, person.heading(), person.speed, person.seed, person.height_scale]);
            numbers.extend([
                f64::from(u8::from(person.is_hidden)),
                passenger.trip as u8 as f64,
                passenger.elapsed(),
                passenger.tram as f64,
            ]);
        }
        write!(text, "трамвай кадр {frame} людей {}", passengers.list().len()).unwrap();
        numbers.iter().for_each(|number| write!(text, " {number}").unwrap());
        text.push('\n');
        // после сброса двери остаются прежними
        let leaves = tram_door_leaves(&trams).into_iter();
        let leaves: Vec<f64> = leaves.flat_map(|leaf| [leaf.place[0], leaf.place[1], leaf.place[2], leaf.yaw, leaf.color_seed]).collect();
        let mut digest = Digest::new();
        digest.numbers(&numbers).numbers(&leaves);
        for tram in &trams {
            digest.numbers(&[tram.wait, tram.door_openness, tram.hold_time]);
        }
        frames.push(digest.hex());
    }
    // Assert
    dump("tram", &text);
    let expected: Vec<String> = serde_json::from_value(reference["tramFrames"].clone()).unwrap();
    let wrong: Vec<usize> = (0..3600).filter(|&frame| frame != 3000 && frames[frame] != expected[frame]).collect();
    assert_eq!(wrong.first(), None, "разошлось кадров: {}", wrong.len());
    assert_eq!(Some(random.unit()), reference["after"].as_f64(), "порядок случайных чисел");
}
