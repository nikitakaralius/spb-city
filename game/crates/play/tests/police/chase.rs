//! Погоня на сетке улиц. Игрок едет на север от точки (0, 10), машины двигаются по скоростям, которые им задала погоня.

use std::f64::consts::{FRAC_PI_2, PI};

use play::net::peers::Rival;
use play::net::protocol::Mode;
use play::police::chase::{Chase, Role, SirenSound, Unit};
use play::police::suspect::{Fugitive, FugitiveCar};
use play::police::wanted::{LastSeen, Wanted};
use play::police::world::PoliceCar;
use play::road::Roads;
use play::road::driver::Driven;
use play::road::graph::Street;
use serde_json::json;
use shared::js::{cos, hypot, round, sin, to_fixed};
use shared::motion::PlayerMode;
use shared::random::SeededRandom;

use crate::golden::matches_golden;
use crate::town::{Eyes, Road, Stand, Town, grid, pedestrian, road};

const FPS: f64 = 60.0;
const BLOCK: f64 = 80.0;
const TOUCHING: f64 = 5.2;

struct ChaseStand {
    stand: Stand,
    chase: Chase,
    wanted: Wanted,
    sirens: Vec<SirenSound>,
    travelled: f64,
    /// За какой по счёту машиной следим.
    followed: usize,
}

struct Setup {
    seed: u32,
    level: usize,
    speed: f64,
    roads: Vec<Road>,
}

impl Default for Setup {
    fn default() -> Self {
        Self { seed: 1, level: 1, speed: 15.0, roads: grid() }
    }
}

fn long_street() -> Vec<Road> {
    vec![road(&std::array::from_fn::<[f32; 2], 41, _>(|i| [0.0, -1000.0 + i as f32 * 100.0]))]
}

impl ChaseStand {
    fn new(Setup { seed, level, speed, roads }: Setup) -> Self {
        let town = Town { roads, eyes: Eyes::Given { player_seen: true, rivals_seen: true }, ..Town::default() };
        let car = FugitiveCar { y: 10.0, speed, ..FugitiveCar::default() };
        let player = Fugitive { mode: PlayerMode::Car, y: 10.0, car, ..pedestrian() };
        let stand = Stand { player, random: SeededRandom::new(seed), ..Stand::new(town) };
        let wanted = Wanted { level, spot: Some(LastSeen { x: 0.0, y: 10.0, height: 0.0 }), ..Wanted::default() };
        Self { stand, chase: Chase::default(), wanted, sirens: Vec::new(), travelled: 10.0, followed: 0 }
    }

    fn bodies(&self) -> Vec<PoliceCar> {
        self.chase.units().iter().map(|unit| self.stand.town.cars[&unit.car]).collect()
    }

    fn body(&mut self) -> &mut PoliceCar {
        let id = self.chase.units()[self.followed].car;
        &mut self.stand.town.cars[&id]
    }

    fn unit(&mut self) -> &mut Unit {
        &mut self.chase.units_mut()[self.followed]
    }

    fn away(&mut self) -> f64 {
        let [x, y] = self.body().place();
        hypot(&[x - self.stand.player.x, y - self.stand.player.y])
    }

    fn speed(&mut self) -> f64 {
        let motion = self.body().motion;
        hypot(&[motion.vx, motion.vy])
    }

    fn frame(&mut self) {
        let dt = 1.0 / FPS;
        if self.wanted.is_on() {
            self.wanted.unseen += dt;
        }
        self.sirens.extend(self.chase.step(&mut self.stand.beat(), &mut self.wanted, dt));
        for car in self.stand.town.cars.values_mut() {
            let Driven { vx, vy, w, .. } = car.motion;
            (car.motion.x, car.motion.y, car.motion.yaw) = (car.motion.x + vx * dt, car.motion.y + vy * dt, car.motion.yaw + w * dt);
        }
        let player = &mut self.stand.player;
        if player.is_driving() {
            let car = &mut player.car;
            car.x += sin(car.yaw) * car.speed * dt;
            car.y += cos(car.yaw) * car.speed * dt;
            self.travelled += car.speed * dt;
            (player.x, player.y, player.yaw) = (car.x, car.y, car.yaw);
        }
    }

    fn run(&mut self, seconds: f64, mut each: impl FnMut(&mut Self, usize)) {
        for i in 0..round(seconds * FPS) as usize {
            self.frame();
            each(self, i);
        }
    }

    /// Игрок ездит вокруг квартала и не уезжает от погони.
    fn circle(&mut self, seconds: f64, mut each: impl FnMut(&mut Self, usize)) {
        self.run(seconds, |chase, i| {
            if chase.travelled >= BLOCK {
                let car = &mut chase.stand.player.car;
                car.yaw += FRAC_PI_2;
                (car.x, car.y) = (round(car.x / BLOCK) * BLOCK, round(car.y / BLOCK) * BLOCK);
                chase.travelled = 0.0;
            }
            each(chase, i);
        });
    }

    fn run_until(&mut self, limit: f64, mut is_ready: impl FnMut(&mut Self) -> bool) -> f64 {
        for i in 0..(limit * FPS) as usize {
            if is_ready(self) {
                return i as f64 / FPS;
            }
            self.frame();
        }
        panic!("Не дождались нужного состояния");
    }

    /// Одна машина, стоящая в нужном месте и готовая гнаться.
    fn with_car(setup: Setup, motion: Driven) -> Self {
        let mut stand = Self::new(setup);
        stand.run_until(60.0, |stand| stand.chase.units().len() == 1);
        stand.body().motion = motion;
        stand
    }

    fn record(&mut self, seconds: f64) -> serde_json::Value {
        let mut frames = Vec::new();
        self.run(seconds, |stand, i| {
            if i % 12 == 0 {
                let speed = stand.speed();
                let motion = stand.body().motion;
                frames.push([motion.x, motion.y, motion.yaw, speed, stand.stand.player.y].map(short));
            }
        });
        json!(frames)
    }
}

fn short(value: f64) -> f64 {
    to_fixed(value, 3).parse().unwrap()
}

fn on_street(level: usize, speed: f64) -> Setup {
    Setup { level, speed, roads: long_street(), ..Setup::default() }
}

fn at(x: f64, y: f64) -> Driven {
    Driven { x, y, ..Driven::default() }
}

#[test]
fn pursuit_long_ride_around_block_matches_recording() {
    // Arrange
    let mut stand = ChaseStand::new(Setup { level: 4, seed: 7, ..Setup::default() });
    let mut frames = Vec::new();

    // Act
    stand.circle(45.0, |stand, i| {
        if i % 45 == 0 {
            let numbers = |PoliceCar { motion: Driven { x, y, yaw, vx, vy, w }, sway, .. }: PoliceCar| {
                [x, y, yaw, vx, vy, w, sway[1], sway[3]].map(short)
            };
            frames.push(stand.bodies().into_iter().map(numbers).collect::<Vec<_>>());
        }
    });

    // Assert
    matches_golden("police/pursuit", &json!(frames));
}

#[test]
fn pursuit_many_rides_cars_stay_on_roads() {
    let list = grid();
    let streets = list.iter().map(|road| Street { points: &road.points, width: road.width, class: road.class });
    let roads = Roads::new(streets);
    for seed in 1..=4 {
        // Arrange
        let mut stand = ChaseStand::new(Setup { level: 5, seed, ..Setup::default() });
        let mut farthest = f64::NEG_INFINITY;

        // Act
        stand.circle(30.0, |stand, _| {
            farthest = stand.bodies().iter().map(|car| roads.outside(car.motion.x, car.motion.y, 1)).fold(farthest, f64::max);
        });

        // Assert
        assert!(farthest < 0.95, "{farthest}");
    }
}

#[test]
fn ram_contact_with_drifting_player_matches_recording() {
    // Arrange
    let mut stand = ChaseStand::with_car(on_street(1, 15.0), Driven { vy: 15.0, ..at(3.0, 0.0) });
    let car = &mut stand.stand.player.car;
    (car.x, car.y, car.yaw) = (-3.0, 22.0, 0.03);

    // Act
    let frames = stand.record(8.0);

    // Assert
    matches_golden("police/ram", &frames);
}

/// Вторая машина появилась впереди игрока, стоит в 45 м носом к нему. Остальные не мешают.
fn with_car_ahead(seed: u32) -> ChaseStand {
    let roads = long_street().into_iter().map(|road| Road { width: 20.0, ..road }).collect();
    let mut stand = ChaseStand::new(Setup { seed, speed: 10.0, roads, ..Setup::default() });
    stand.run_until(60.0, |stand| stand.chase.units().len() == 2);
    let y = stand.stand.player.y;
    let behind = &mut stand.body().motion;
    (behind.y, behind.vx, behind.vy) = (y - 200.0, 0.0, 0.0);
    stand.followed = 1;
    stand.body().motion = Driven { yaw: PI, ..at(-3.0, y + 45.0) };
    stand
}

fn stands_across(stand: &mut ChaseStand) -> bool {
    stand.speed() < 0.3 && sin(stand.body().motion.yaw).abs() > 0.97
}

/// Первая из машин впереди, которая решила перекрыть дорогу.
fn blocking() -> ChaseStand {
    let ready = (1..=20).find_map(|seed| {
        let mut stand = with_car_ahead(seed);
        stand.run(3.0, |_, _| {});
        stands_across(&mut stand).then_some(stand)
    });
    ready.expect("кто-нибудь перекрыл дорогу")
}

#[test]
fn block_car_comes_from_far_matches_recording() {
    // Arrange
    let mut stand = blocking();
    let y = stand.stand.player.y + 80.0;
    stand.body().motion = Driven { yaw: PI * 1.1, ..at(-3.0, y) };

    // Act
    let frames = stand.record(12.0);

    // Assert
    matches_golden("police/block", &frames);
}

#[test]
fn block_cars_ahead_about_half_stop_across_road() {
    let blocked = (1..=30).filter(|&seed| {
        let mut stand = with_car_ahead(seed);
        stand.run(3.0, |_, _| {});
        stands_across(&mut stand)
    });
    assert!((9..=24).contains(&blocked.count()));
}

#[test]
fn block_player_drives_past_car_starts_chasing() {
    // Arrange
    let mut stand = blocking();
    stand.run_until(10.0, |stand| stand.stand.player.y > stand.body().motion.y + 5.0);
    let from = stand.body().motion.y;

    // Act
    stand.run(8.0, |_, _| {});

    // Assert
    assert!(stand.body().motion.y > from + 20.0 && stand.unit().role == Role::Ram);
}

#[test]
fn pursuit_slow_player_speed_is_limited_by_stars() {
    for (level, limit) in [(1, 25.5), (3, 30.5), (5, 35.5)] {
        // Arrange
        let mut stand = ChaseStand::with_car(on_street(level, 0.0), at(2.0, -220.0));
        let mut fastest = 0.0;

        // Act
        stand.run(8.0, |stand, _| fastest = if stand.away() > 60.0 { f64::max(fastest, stand.speed()) } else { fastest });

        // Assert
        assert!((fastest - limit).abs() < 0.2, "{fastest}");
    }
}

#[test]
fn ram_car_behind_player_hits_him_faster_than_he_drives() {
    // Arrange
    let mut stand = ChaseStand::with_car(on_street(1, 15.0), Driven { vy: 15.0, ..at(0.0, -10.0) });
    stand.stand.player.car.y = 15.0;

    // Act
    stand.run_until(10.0, |stand| stand.away() < TOUCHING);

    // Assert
    assert!(stand.speed() > 18.0);
}

/// Свой игрок стоит, одна полицейская машина рядом с ним, а другой игрок едет в `away` метрах от неё.
fn meet(away: f64, speed: f64, mode: Mode) -> ChaseStand {
    let mut stand = ChaseStand::with_car(on_street(2, 0.0), at(2.0, 60.0));
    let rival = Rival { id: 5, mode, x: 0.0, y: 60.0 + away, eyes: 1.35, yaw: 0.0, vx: 0.0, vy: speed, speed };
    stand.stand.rivals.push(rival);
    stand
}

fn ride(stand: &mut ChaseStand, seconds: f64) -> f64 {
    let mut nearest = f64::INFINITY;
    stand.run(seconds, |stand, _| {
        let Some(rival) = stand.stand.rivals.first_mut() else { return };
        rival.y += rival.vy / FPS;
        let (x, y) = (rival.x, rival.y);
        nearest = stand.bodies().iter().map(|car| hypot(&[car.motion.x - x, car.motion.y - y])).fold(nearest, f64::min);
    });
    nearest
}

#[test]
fn chase_wanted_driver_nearby_car_catches_him_even_when_suspect_is_forgiven() {
    // Arrange
    let mut stand = meet(20.0, 10.0, Mode::Car);

    // Act
    let nearest = ride(&mut stand, 12.0);
    stand.wanted.level = 0;
    stand.sirens.clear();
    ride(&mut stand, 4.0);

    // Assert
    assert!(nearest < 5.5, "{nearest}");
    assert!(stand.unit().rival == Some(5) && !stand.sirens.is_empty());
}

#[test]
fn chase_wanted_player_on_foot_far_or_hidden_car_stays_with_suspect() {
    // Arrange
    let mut hidden = meet(20.0, 10.0, Mode::Car);
    hidden.stand.town.eyes = Eyes::Given { player_seen: true, rivals_seen: false };
    let mut stands = [meet(20.0, 0.0, Mode::Walk), meet(200.0, 10.0, Mode::Car), hidden];

    // Act
    stands.iter_mut().for_each(|stand| {
        ride(stand, 2.0);
    });

    // Assert
    assert!(stands.iter_mut().all(|stand| stand.unit().rival.is_none()));
}

#[test]
fn chase_driver_hides_behind_houses_car_soon_gives_up() {
    // Arrange
    let mut stand = meet(20.0, 10.0, Mode::Car);
    ride(&mut stand, 1.0);
    stand.stand.town.eyes = Eyes::Given { player_seen: true, rivals_seen: false };

    // Act
    ride(&mut stand, 2.0);
    let soon = stand.unit().rival;
    ride(&mut stand, 4.0);

    // Assert
    assert_eq!((soon, stand.unit().rival), (Some(5), None));
}

#[test]
fn hold_then_step_gives_speed_back() {
    // Arrange
    let mut stand = ChaseStand::with_car(on_street(1, 15.0), Driven { vy: 12.0, ..at(0.0, -40.0) });

    // Act
    stand.chase.hold(&mut stand.stand.beat());
    stand.chase.hold(&mut stand.stand.beat());
    let held = stand.speed();
    stand.frame();

    // Assert
    assert!(held == 0.0 && stand.speed() > 11.9);
}

#[test]
fn wrecked_car_stays_on_street_and_dismissed_goes_away() {
    // Arrange
    let mut stand = ChaseStand::with_car(on_street(1, 15.0), at(0.0, -40.0));
    stand.body().damage = 18.0;

    // Act
    stand.frame();
    let (left, wreck) = (stand.chase.units().len(), stand.stand.town.cars[0]);
    stand.run_until(20.0, |stand| {
        stand.wanted.unseen = 0.0;
        stand.chase.is_active()
    });
    stand.chase.dismiss(&mut stand.stand.beat());

    // Assert
    assert!(left == 0 && !wreck.is_lit && wreck.is_braked);
    assert_eq!(stand.stand.town.cars.len(), 1);
}
