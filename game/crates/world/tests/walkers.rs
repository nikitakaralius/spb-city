//! Сверка пешеходов на придуманных улицах с отпечатками старой игры: эталон снимает `game/tools/walkers-reference.ts`.
#![cfg(target_arch = "aarch64")]

use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_2, PI};
use std::fmt::Write as _;
use std::sync::Arc;

use serde_json::Value;
use shared::city::Road;
use shared::digest::Digest;
use shared::js::{cos, round, sin};
use shared::random::{Random, SeededRandom};
use world::people::clips::{Clip, HandSide};
use world::people::crowd::drawing::{CrowdDrawing, CrowdMoment};
use world::people::crowd::person::{People, Person, WalkRoad, YardPath};
use world::people::crowd::reactions::{Reactions, Viewer};
use world::people::street::{SpawnPlaces, SpawnSpot, StreetCar, StreetWorld};
use world::people::walkers::{StreetMoment, WalkerDemand, Walkers};

const STEP: f64 = 90.0;

fn road(class: u8, width: f64, points: &[f64]) -> Road {
    Road { class, width, points: points.iter().map(|&value| value as f32).collect(), ..Road::default() }
}

fn bridge(class: u8, width: f64, points: &[f64], heights: &[f32]) -> Road {
    Road { is_bridge: true, heights: Some(heights.to_vec()), ..road(class, width, points) }
}

fn yards(number: u64, paths: &[&[f64]]) -> Vec<Arc<YardPath>> {
    let path = |(i, points): (usize, &&[f64])| Arc::new(YardPath { number: number + i as u64, road: road(4, 3.0, points) });
    paths.iter().enumerate().map(path).collect()
}

struct Town {
    roads: Vec<Road>,
    nodes: HashMap<(i64, i64), Vec<(usize, usize)>>,
    cars: Vec<StreetCar>,
}

fn node(x: f64, y: f64) -> (i64, i64) {
    (round(x) as i64, round(y) as i64)
}

impl Town {
    fn new() -> Self {
        let mut roads = Vec::new();
        let style = [(3, 9.5), (2, 14.0), (1, 18.0)];
        for row in -2..=2 {
            let y = f64::from(row) * STEP + 3.3;
            let (class, width) = style[(row + 2) as usize % 3];
            let points: Vec<f64> = (-3..=2).flat_map(|column| [f64::from(column) * STEP, y]).collect();
            roads.push(Road { max_sidewalk_offset: (row == 1).then_some(1.2), ..road(class, width, &points) });
            roads.push(bridge(class, 12.0, &[180.0, y, 210.0, y, 240.0, y, 270.0, y], &[0.0, 2.5, 2.5, 0.0]));
            roads.push(road(class, width, &[270.0, y, 360.0, y]));
        }
        let nevsky = bridge(1, 16.0, &[180.0, 100.0, 210.0, 100.0, 240.0, 100.0, 270.0, 100.0], &[0.1, 2.2, 2.5, 0.1]);
        roads.push(Road { nevsky_half: 1, ..nevsky });
        roads.push(bridge(2, 10.0, &[180.0, 95.0, 215.0, 95.0, 245.0, 95.0, 270.0, 95.0], &[0.0, 2.4, 2.4, 0.0]));
        for column in -3i32..=4 {
            let points: Vec<f64> = (-2..=2).flat_map(|row| [f64::from(column) * STEP, f64::from(row) * STEP + 3.3]).collect();
            roads.push(road(if column % 2 == 0 { 2 } else { 3 }, f64::from(8 + (column & 3)), &points));
        }
        roads.push(road(0, 20.0, &[-300.0, -230.0, 400.0, -230.0]));
        roads.push(road(5, 4.0, &[-300.0, 60.0, 400.0, 60.0]));
        let mut nodes: HashMap<_, Vec<_>> = HashMap::new();
        for (index, road) in roads.iter_mut().enumerate() {
            road.index = index;
            for i in 0..road.point_count() {
                let [x, y] = road.point(i);
                nodes.entry(node(x, y)).or_default().push((index, i));
            }
        }
        Self { roads, nodes, cars: Vec::new() }
    }

    fn place_cars(&mut self, frame: usize) {
        let car = |i: usize| {
            let row = (i % 5) as f64 - 2.0;
            let speed = [0.0, 0.4, 4.0, 9.0, 1.2][i % 5] * if frame % 200 < 120 { 1.0 } else { 0.1 };
            let offset = ((i * 53) as f64 + frame as f64 * speed * 0.05) % 540.0 - 250.0;
            let lane = if i % 2 == 1 { 1.0 } else { -1.0 } * if i.is_multiple_of(4) { 6.0 } else { 2.4 };
            let (x, y, yaw) = if i.is_multiple_of(3) {
                (row * STEP + lane, offset * 0.7, if i % 2 == 1 { 0.02 } else { PI })
            } else {
                (offset, row * STEP + 3.3 + lane, if i % 2 == 1 { FRAC_PI_2 } else { -FRAC_PI_2 })
            };
            StreetCar {
                number: i as u64,
                x,
                y,
                yaw,
                speed,
                half_length: 2.1 + (i % 3) as f64 * 0.6,
                half_width: 0.9 + (i % 2) as f64 * 0.3,
                is_in_convoy: i.is_multiple_of(11),
            }
        };
        self.cars = (0..26).map(car).collect();
    }
}

/// Направление отрезка дороги, если точка ближе `reach` к её середине.
fn direction_near(road: &Road, x: f64, y: f64, reach: f64) -> Option<[f64; 2]> {
    (1..road.point_count()).find_map(|i| {
        let ([start_x, start_y], [end_x, end_y]) = (road.point(i - 1), road.point(i));
        let (dx, dy) = (end_x - start_x, end_y - start_y);
        let length = (dx * dx + dy * dy).sqrt();
        let along = ((x - start_x) * dx + (y - start_y) * dy) / length;
        let across = ((x - start_x) * dy - (y - start_y) * dx).abs() / length;
        (along >= 0.0 && along <= length && across < reach).then_some([dx / length, dy / length])
    })
}

impl StreetWorld for Town {
    fn streets(&self) -> &[Road] {
        &self.roads
    }

    fn is_inside_building(&self, x: f64, y: f64) -> bool {
        let (column, row) = ((x / STEP).floor(), ((y - 3.3) / STEP).floor());
        let (dx, dy) = (x - column * STEP, y - 3.3 - row * STEP);
        let edge = if (column * 7.0 + row * 3.0) % 4.0 == 0.0 { 6.4 } else { 11.0 };
        let is_within = |edge: f64| dx > edge && dx < STEP - edge && dy > edge && dy < STEP - edge;
        let is_yard = dx > edge + 9.0 && dx < STEP - edge - 9.0 && dy > edge + 9.0 && dy < STEP - edge - 9.0;
        (is_within(edge) && !is_yard) || (is_yard && (dx - 52.0).abs() < 3.0 && (dy - 40.0).abs() < 3.0)
    }

    fn is_water(&self, x: f64, y: f64) -> bool {
        x > 200.0 && x < 250.0 && y < 1000.0
    }

    fn deck_height(&self, x: f64, y: f64, _: f64) -> Option<f64> {
        let is_over = |road: &Road| road.is_bridge && (180.0..=270.0).contains(&x) && (y - road.point(0)[1]).abs() < road.width / 2.0 + 2.0;
        self.roads.iter().any(is_over).then_some(2.3)
    }

    fn is_on_another_road(&self, street: usize, [x, y]: [f64; 2], height: f64, _: [f64; 2]) -> bool {
        let is_other = |road: &Road| road.index != street && road.is_bridge && height > 0.5;
        self.roads.iter().any(|road| is_other(road) && direction_near(road, x, y, road.width / 2.0 - 0.2).is_some())
    }

    fn is_on_tram_rails(&self, x: f64, y: f64) -> bool {
        (y - 60.0).abs() < 1.5 || (x + 84.0).abs() < 0.9
    }

    fn road_direction(&self, x: f64, y: f64) -> Option<[f64; 2]> {
        self.roads.iter().filter(|road| road.class <= 3).find_map(|road| direction_near(road, x, y, road.width / 2.0 + 0.25))
    }

    fn is_road_shut(&self, _: &Road) -> bool {
        false
    }

    fn roads_at_node(&self, x: f64, y: f64) -> &[(usize, usize)] {
        self.nodes.get(&node(x, y)).map_or(&[], Vec::as_slice)
    }

    fn cars(&self) -> &[StreetCar] {
        &self.cars
    }

    fn crossing_phase(&self, x: f64, y: f64, _: [f64; 2]) -> Option<f64> {
        let (column, row) = (round(x / STEP), round((y - 3.3) / STEP));
        let is_near = (x - column * STEP).abs() < 20.0 && (y - 3.3 - row * STEP).abs() < 20.0;
        is_near.then(|| (column * 0.37 + row * 0.21).abs() % 1.0)
    }
}

/// Место появления: до какой суммы весов тянется и где лежит.
struct Piece {
    total: f64,
    road: WalkRoad,
    segment: usize,
    along: [f64; 2],
    place: [[f64; 2]; 2],
}

/// Та же таблица мест, что у старой игры, но строится сразу.
#[derive(Default)]
struct Spots {
    streets: Vec<Road>,
    pieces: Vec<Piece>,
    timer: f64,
    is_ready: bool,
}

impl SpawnPlaces for Spots {
    fn update(&mut self, dt: f64, yards: &[Arc<YardPath>], [x, y]: [f64; 2]) -> bool {
        self.timer -= dt;
        if self.timer >= 0.0 && self.is_ready {
            return true;
        }
        (self.timer, self.is_ready) = (1.0, true);
        self.pieces.clear();
        let mut total = 0.0;
        let streets = (0..self.streets.len()).map(WalkRoad::Street);
        for walk_road in streets.chain(yards.iter().cloned().map(WalkRoad::Yard)) {
            let road = walk_road.road(&self.streets);
            let weight = [0.0, 0.05, 0.035, 0.02, 0.016, 0.0][road.class as usize];
            if weight == 0.0 {
                continue;
            }
            for i in 1..road.point_count() {
                let ([start_x, start_y], [end_x, end_y]) = (road.point(i - 1), road.point(i));
                let (dx, dy) = (end_x - start_x, end_y - start_y);
                let length = (dx * dx + dy * dy).sqrt();
                let count = (length / 16.0).ceil();
                for k in 0..count as usize {
                    let k = k as f64;
                    let t = (k + 0.5) / count;
                    let (px, py) = (start_x + dx * t - x, start_y + dy * t - y);
                    if px * px + py * py > if road.class == 4 { 18000.0 } else { 36100.0 } {
                        continue;
                    }
                    total += (length / count) * weight * 1.0;
                    self.pieces.push(Piece {
                        total,
                        road: walk_road.clone(),
                        segment: i - 1,
                        along: [(length * k) / count, length / count],
                        place: [[start_x + (dx * k) / count, start_y + (dy * k) / count], [dx / count, dy / count]],
                    });
                }
            }
        }
        true
    }

    fn total(&self) -> f64 {
        self.pieces.last().map_or(0.0, |piece| piece.total)
    }

    fn pick(&mut self, random: &mut dyn Random) -> Option<SpawnSpot> {
        let target = random.unit() * self.total();
        let last = self.pieces.len().checked_sub(1)?;
        let piece = &self.pieces[self.pieces.partition_point(|piece| piece.total < target).min(last)];
        let u = random.unit();
        let [[x, y], [dx, dy]] = piece.place;
        Some(SpawnSpot {
            road: piece.road.clone(),
            segment: piece.segment,
            along: piece.along[0] + piece.along[1] * u,
            place: [x + dx * u, y + dy * u],
        })
    }

    fn reset(&mut self) {
        self.is_ready = false;
    }
}

fn clip_number(clip: Clip) -> f64 {
    Clip::all().position(|other| other == clip).unwrap() as f64
}

fn person_row(person: &Person) -> [f64; 17] {
    let route = person.route.as_ref().filter(|_| person.following.is_none());
    let of_route = |get: &dyn Fn(&world::people::crowd::person::Route) -> f64| route.map_or(0.0, get);
    [
        person.x,
        person.y,
        person.z,
        person.yaw.unwrap_or(f64::NAN),
        person.speed,
        person.walk_speed,
        person.seed,
        person.height_scale,
        of_route(&|route| route.direction),
        of_route(&|route| route.side),
        of_route(&|route| route.segment as f64),
        of_route(&|route| route.along),
        f64::from(u8::from(person.is_on_road)),
        if person.following.is_some() { 0.0 } else { person.wait_time },
        person.act.map_or(-1.0, |act| clip_number(act.clip)),
        match person.hand {
            Some(HandSide::Left) => 1.0,
            Some(HandSide::Right) => -1.0,
            None => 0.0,
        },
        person.gaze.yaw,
    ]
}

#[test]
fn step_walkers_for_a_minute_matches_old_game() {
    // Arrange
    let reference: Value = serde_json::from_str(include_str!("walkers.json")).unwrap();
    let mut town = Town::new();
    let first: [&[f64]; 4] = [
        &[12.0, 20.0, 45.0, 22.0, 70.0, 20.0],
        &[45.0, 22.0, 46.0, 70.0],
        &[-70.0, -60.0, -40.0, -58.0, -20.0, -62.0, -15.0, -20.0],
        &[-40.0, -58.0, -41.0, -12.0],
    ];
    let second: [&[f64]; 2] = [&[-75.0, 20.0, -30.0, 25.0, -28.0, 70.0], &[45.0, 22.0, 44.0, 75.0, 20.0, 76.0]];
    let first = yards(0, &first);
    let second = [vec![first[0].clone()], yards(10, &second)].concat();
    let mut spots = Spots { streets: town.roads.clone(), ..Spots::default() };
    let (mut people, mut walkers, mut reactions) = (People::new(), Walkers::default(), Reactions::default());
    let mut drawing = CrowdDrawing::default();
    walkers.sidewalks.set_yards(first);
    let mut random = SeededRandom::new(11);
    let mut viewer = Viewer { x: 8.0, y: -20.0, yaw: 0.3, eye_height: 1.7, is_driving: false };
    let mut now = 100.0;
    let mut obstacles = Vec::new();
    let (mut text, mut frames, mut counts) = (String::new(), Vec::new(), Vec::new());
    // Act
    for frame in 0..1500 {
        let dt = [1.0 / 30.0, 1.0 / 60.0, 0.05, 0.02][frame % 4];
        now += dt;
        let speed = if frame % 300 < 220 { 1.6 } else { 4.6 };
        viewer.yaw += sin(frame as f64 * 0.01) * 0.02;
        viewer.x += sin(viewer.yaw) * speed * dt;
        viewer.y += cos(viewer.yaw) * speed * dt;
        viewer.eye_height = if frame > 400 && frame < 430 { 40.0 } else { 1.7 };
        match frame {
            700 => (viewer.x, viewer.y) = (186.0, 30.0),
            1100 => (viewer.x, viewer.y) = (-60.0, 9.0),
            900 => walkers.sidewalks.set_yards(second.clone()),
            _ => {}
        }
        viewer.is_driving = frame % 500 > 470;
        if frame % 50 == 0 {
            let obstacle = |i: usize| {
                let side = if i % 2 == 1 { 9.1 } else { -9.3 };
                let x = viewer.x + ((i as f64 * 17.3) % 60.0) - 30.0;
                [x, round(viewer.y / STEP) * STEP + 3.3 + side + (i % 5) as f64 * 0.3, 0.5 + (i % 3) as f64 * 0.3]
            };
            obstacles = (0..30).map(obstacle).collect();
        }
        town.place_cars(frame);
        let damping: f64 = if frame > 1200 { 0.5 } else { 0.0 };
        let moment = StreetMoment {
            world: &town,
            viewer,
            is_on_foot: !viewer.is_driving,
            player_height: 0.0,
            now,
            dt,
            demand: WalkerDemand {
                sky: 1.0 - (1.0 - 0.27) * damping,
                crowd: if frame > 1300 { 0.4 } else { 1.0 },
                economy: if frame > 600 && frame < 650 { 0.7 } else { 1.0 },
                ..WalkerDemand::FULL
            },
            obstacles: &obstacles,
            clock: &|| 0.0,
        };
        walkers.step(&mut people, &mut reactions, &mut spots, &moment, &mut random);
        drawing.draw(
            &mut people,
            walkers.list(),
            &reactions,
            &mut CrowdMoment {
                viewer,
                origin: [0.0; 2],
                now,
                is_winter: false,
                rain: 0.0,
                night: 0.0,
                quality: 0,
                is_lean: false,
                has_breath: true,
                can_build: &mut || true,
                track: None,
            },
            &mut random,
        );
        let numbers: Vec<f64> = walkers.list().iter().flat_map(|&id| person_row(people.get(id).unwrap())).collect();
        let (count, wanted) = (walkers.list().len(), walkers.wanted());
        write!(text, "пешеходы кадр {frame} людей {count} ждём {wanted}").unwrap();
        numbers.iter().for_each(|number| write!(text, " {number}").unwrap());
        text.push('\n');
        frames.push(Digest::new().number(count as f64).number(wanted as f64).numbers(&numbers).hex());
        if frame % 100 == 99 {
            counts.push(count);
        }
    }
    // Assert
    if let Ok(path) = std::env::var("DUMP") {
        std::fs::write(path, text).unwrap();
    }
    let expected: Vec<String> = serde_json::from_value(reference["frames"].clone()).unwrap();
    let first = frames.iter().zip(&expected).position(|(own, old)| own != old);
    assert_eq!((first, frames.len()), (None, expected.len()), "первый разошедшийся кадр");
    assert_eq!(serde_json::to_value(counts).unwrap(), reference["counts"]);
    assert_eq!(Some(random.unit()), reference["after"].as_f64(), "порядок случайных чисел");
}
