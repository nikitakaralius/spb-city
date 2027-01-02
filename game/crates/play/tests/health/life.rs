use std::f64::consts::FRAC_PI_2;

use play::health::car_contact::PassingCar;
use play::health::screen::HealthView;
use play::health::stride::cadence;
use play::health::{Health, HealthEvent, HealthTown, PlayerBody, Scene};
use serde_json::json;
use shared::motion::PlayerMode;

use crate::golden::matches_golden;

struct Town {
    cars: Vec<PassingCar>,
    is_wall: fn(f64, f64) -> bool,
    has_ground: fn(f64, f64) -> bool,
    free: fn(f64, f64) -> Option<[f64; 2]>,
}

impl HealthTown for Town {
    fn cars(&self) -> Vec<PassingCar> {
        self.cars.clone()
    }

    fn is_inside_building(&self, x: f64, y: f64) -> bool {
        (self.is_wall)(x, y)
    }

    fn has_ground(&self, x: f64, y: f64) -> bool {
        (self.has_ground)(x, y)
    }

    fn free_near(&self, x: f64, y: f64) -> Option<[f64; 2]> {
        (self.free)(x, y)
    }
}

struct Patient {
    body: PlayerBody,
    scene: Scene,
    town: Town,
    health: Health,
    events: Vec<HealthEvent>,
}

impl Patient {
    fn new(is_mortal: bool) -> Self {
        let town = Town { cars: Vec::new(), is_wall: |_, _| false, has_ground: |_, _| true, free: |x, y| Some([x, y]) };
        Self { body: PlayerBody::default(), scene: Scene::default(), town, health: Health::new(is_mortal), events: Vec::new() }
    }

    fn in_mode(mode: PlayerMode) -> Self {
        Self { body: PlayerBody { mode, ..PlayerBody::default() }, ..Self::new(false) }
    }

    fn met_by(car: PassingCar) -> Self {
        let mut patient = Self::new(false);
        patient.town.cars.push(car);
        patient
    }

    fn frame(&mut self, passed: f64) {
        self.health.step(&mut self.body, &self.scene, &self.town, passed);
        self.events.extend(self.health.take_events());
    }

    fn advance(&mut self, seconds: f64) {
        for _ in 0..(seconds * 60.0).round() as usize {
            self.frame(1.0 / 60.0);
        }
    }

    fn hurt(&mut self, amount: f64) -> bool {
        let is_hurt = self.health.hurt(&mut self.body, &self.scene, amount, "Тест");
        self.events.extend(self.health.take_events());
        is_hurt
    }

    fn land(&mut self, speed: f64) -> f64 {
        self.health.land(&mut self.body, &self.scene, speed);
        self.left()
    }

    fn crash(&mut self, speed: f64) -> f64 {
        self.health.crash(&mut self.body, &self.scene, speed);
        self.left()
    }

    fn struck(&mut self, left: f64, is_soft: bool) {
        self.health.struck(&mut self.body, left, "Тест", is_soft);
        self.events.extend(self.health.take_events());
    }

    fn left(&self) -> f64 {
        self.health.life.value
    }
}

fn car(x: f64, y: f64, velocity: [f64; 2]) -> PassingCar {
    PassingCar { id: 1, x, y, height: 0.0, yaw: 0.0, velocity, is_bus: false }
}

fn is_near(actual: f64, expected: f64) -> bool {
    (actual - expected).abs() < 1e-6
}

#[test]
fn land_and_crash_faster_hurts_more() {
    for (speed, left) in [(0.0, 100.0), (10.5, 100.0), (11.45, 90.0), (15.25, 50.0), (20.0, 0.0), (40.0, 0.0)] {
        assert!(is_near(Patient::new(false).land(speed), left));
    }
    for (speed, left) in [(9.0, 100.0), (11.3, 90.0), (20.5, 50.0), (32.0, 0.0)] {
        assert!(is_near(Patient::in_mode(PlayerMode::Car).crash(speed), left));
    }
    for mode in [PlayerMode::Plane, PlayerMode::Glide] {
        assert!(is_near(Patient::in_mode(mode).land(40.0), 100.0));
    }
}

#[test]
fn crash_again_soon_is_forgiven() {
    for (seconds, left) in [(0.4, 75.0), (0.6, 50.0)] {
        // Arrange
        let mut patient = Patient::in_mode(PlayerMode::Car);
        patient.crash(5.0);
        patient.crash(14.75);
        patient.advance(seconds);

        // Act
        let now = patient.crash(14.75);

        // Assert
        assert!(is_near(now, left), "{now}");
    }
}

#[test]
fn step_car_on_player_hurts_by_speed() {
    for (velocity, left) in
        [([2.0, 0.0], 100.0), ([0.0, 9.0], 50.0), (PassingCar::along(1.0, 9.0), 50.0), ([0.0, 0.0], 100.0), ([16.0, 0.0], 0.0)]
    {
        // Arrange
        let mut patient = Patient::met_by(car(0.0, 0.0, velocity));

        // Act
        patient.advance(1.0 / 60.0);

        // Assert
        assert!(is_near(patient.left(), left), "{velocity:?}");
    }
}

#[test]
fn step_car_near_player_touches_only_within_body() {
    let base = car(0.0, 0.0, [9.0, 0.0]);
    let bus = PassingCar { is_bus: true, ..base };
    for (car, is_hit) in [
        (PassingCar { x: 1.24, ..base }, true),
        (PassingCar { x: 1.26, ..base }, false),
        (PassingCar { y: -2.49, ..base }, true),
        (PassingCar { y: -2.51, ..base }, false),
        (PassingCar { x: -2.49, yaw: FRAC_PI_2, ..base }, true),
        (PassingCar { x: 1.59, ..bus }, true),
        (PassingCar { x: 1.61, ..bus }, false),
        (PassingCar { y: -6.19, ..bus }, true),
        (PassingCar { y: -6.21, ..bus }, false),
        (PassingCar { height: -1.39, ..base }, true),
        (PassingCar { height: -1.41, ..base }, false),
        (PassingCar { height: -2.9, ..bus }, true),
    ] {
        // Arrange
        let mut patient = Patient::met_by(car);

        // Act
        patient.advance(1.0 / 60.0);

        // Assert
        assert_eq!(patient.left() < 100.0, is_hit, "{car:?}");
    }
}

#[test]
fn step_same_car_hurts_again_only_after_second_apart() {
    for (seconds, left) in [(0.0, 80.0), (0.8, 80.0), (1.2, 60.0)] {
        // Arrange
        let mut patient = Patient::met_by(car(0.0, 0.0, [0.0, 4.8]));
        patient.town.is_wall = |_, _| true;
        patient.advance(1.0);
        patient.town.cars[0].x = 50.0;
        patient.advance(seconds);

        // Act
        patient.town.cars[0].x = 0.0;
        patient.advance(1.0 / 60.0);

        // Assert
        assert!(is_near(patient.left(), left), "{seconds}");
    }
}

#[test]
fn step_car_hits_player_throws_him_like_recorded() {
    // Arrange
    let mut patient = Patient::met_by(car(0.0, -2.0, [3.0, 8.0]));

    // Act
    let path: Vec<[f64; 2]> = (0..20)
        .map(|_| {
            patient.advance(0.1);
            [patient.body.x, patient.body.y]
        })
        .collect();

    // Assert
    matches_golden("player/thrown", &json!(path));
}

#[test]
fn step_thrown_into_wall_or_water_stops_before_it() {
    let walls: [fn(&mut Town); 2] = [|town| town.is_wall = |_, y| y > 0.5, |town| town.has_ground = |_, y| y <= 0.5];
    for build in walls {
        // Arrange
        let mut patient = Patient::met_by(car(0.0, -2.0, [0.0, 9.0]));
        build(&mut patient.town);

        // Act
        patient.advance(2.0);

        // Assert
        assert!(patient.body.y > 0.2 && patient.body.y <= 0.5);
    }
}

#[test]
fn hurt_only_in_vulnerable_modes_and_not_on_map_alone() {
    for (mode, is_hurt) in [
        (PlayerMode::Walk, true),
        (PlayerMode::Roof, true),
        (PlayerMode::Car, true),
        (PlayerMode::Fly, false),
        (PlayerMode::Boat, false),
        (PlayerMode::Top, false),
    ] {
        assert_eq!(Patient::in_mode(mode).hurt(30.0), is_hurt);
    }
    for (is_crowded, is_hurt) in [(false, false), (true, true)] {
        let mut patient = Patient { scene: Scene { is_map_open: true, ..Scene::default() }, ..Patient::new(false) };
        patient.health.is_crowded = is_crowded;
        assert_eq!(patient.hurt(30.0), is_hurt);
    }
}

#[test]
fn hurt_shakes_and_sounds_by_strength() {
    for (amount, before, shake, loudness) in [(45.0, 0.0, 0.5, 0.75), (9.0, 0.4, 0.4, 0.3), (500.0, 0.0, 0.6, 1.0)] {
        // Arrange
        let mut patient = Patient::new(false);
        patient.body.shake = before;

        // Act
        patient.hurt(amount);

        // Assert
        assert_eq!((patient.body.shake, patient.events[0]), (shake, HealthEvent::Thud { loudness }));
    }
}

#[test]
fn step_after_rest_heals_to_full() {
    // Arrange
    let mut patient = Patient::new(false);
    patient.hurt(60.0);

    // Act
    let left = [4.95, 1.05, 6.0].map(|seconds| {
        patient.advance(seconds);
        patient.left()
    });

    // Assert
    assert!(left[0] == 40.0 && (left[1] - 62.0).abs() < 0.8 && left[2] == 100.0, "{left:?}");
}

#[test]
fn step_after_long_pause_heals_by_short_step_only() {
    // Arrange
    let mut patient = Patient::new(false);
    patient.hurt(60.0);
    patient.advance(5.1);
    let left = patient.left();

    // Act
    patient.frame(60.0);

    // Assert
    assert!(is_near(patient.left(), left + 22.0 * 0.05));
}

#[test]
fn death_lasts_three_seconds_then_revives_nearby_with_shield() {
    // Arrange
    let mut patient = Patient::new(false);
    (patient.body.x, patient.body.y, patient.body.yaw) = (10.0, 20.0, FRAC_PI_2);
    patient.town.free = |x, y| Some([x + 3.0, y + 4.0]);
    patient.hurt(100.0);
    patient.events.clear();

    // Act
    patient.advance(2.9);
    let dead = (patient.health.life.is_dead(), patient.hurt(10.0), patient.events.clone());
    patient.advance(0.2);
    let is_shielded = !patient.hurt(10.0);
    patient.advance(3.1);

    // Assert
    assert_eq!(dead, (true, false, vec![HealthEvent::LetGo]));
    assert_eq!(patient.events[1..], [HealthEvent::Revive { x: 13.0, y: 24.0, yaw: FRAC_PI_2 }]);
    assert!(is_shielded && patient.hurt(10.0) && patient.left() == 90.0);
}

#[test]
fn death_in_battle_is_forever_until_reset() {
    // Arrange
    let mut patient = Patient::new(true);
    patient.hurt(100.0);

    // Act
    patient.advance(4.0);
    patient.health.life.heal(50.0);
    patient.struck(30.0, false);
    let out = (patient.health.life.is_out(), patient.health.life.has_control(), patient.left(), patient.health.screen().redness);
    patient.health.life.reset();
    patient.advance(1.0 / 60.0);

    // Assert
    assert_eq!(out, (true, false, 0.0, 0.0));
    assert!(patient.hurt(30.0) && patient.left() == 70.0);
}

#[test]
fn battle_life_does_not_heal_itself_and_protection_survives_reset() {
    // Arrange
    let mut patient = Patient::new(true);
    patient.hurt(60.0);

    // Act
    patient.advance(20.0);
    let left = (patient.left(), patient.health.screen().bar.is_shown);
    patient.health.life.is_safe = true;
    patient.health.life.reset();

    // Assert
    assert_eq!(left, (40.0, true));
    assert!(!patient.hurt(30.0));
}

#[test]
fn struck_server_decides_even_softly() {
    // Arrange
    let mut patient = Patient::new(false);

    // Act
    patient.struck(95.0, true);
    patient.frame(1.0 / 60.0);
    let soft = (patient.left(), patient.body.shake, patient.events.len());
    let redness = patient.health.screen().redness;
    patient.struck(0.0, false);

    // Assert
    assert_eq!(soft, (95.0, 0.0, 0));
    assert!(redness > 0.1 && patient.health.life.is_dead() && patient.events.len() == 1);
}

#[test]
fn camera_while_falling_moves_like_recorded() {
    // Arrange
    let mut patient = Patient::new(false);
    patient.hurt(100.0);

    // Act
    let path: Vec<(f64, f64)> = (0..12)
        .map(|_| {
            patient.advance(0.05);
            patient.health.camera(&patient.body, 6.72, 0.1)
        })
        .collect();
    patient.body.mode = PlayerMode::Car;

    // Assert
    matches_golden("player/falling-camera", &json!(path));
    assert_eq!(patient.health.camera(&patient.body, 6.72, 0.1), (6.72, 0.1));
}

#[test]
fn screen_shows_bar_redness_and_cause() {
    for (amount, is_shown, is_low) in [(0.0, false, false), (64.0, true, false), (65.0, true, true)] {
        let mut patient = Patient::new(false);
        patient.hurt(amount);
        let HealthView { bar, .. } = patient.health.screen();
        assert_eq!((bar.is_shown, bar.is_low), (is_shown, is_low));
    }
    // Arrange
    let mut patient = Patient::new(false);
    patient.hurt(40.0);

    // Act
    patient.advance(1.0 / 60.0);
    let flash = patient.health.screen().redness;
    patient.advance(3.0);
    let calm = patient.health.screen().redness;
    patient.hurt(100.0);

    // Assert
    assert!(flash > 0.9 && (calm - 0.36).abs() < 0.001);
    assert_eq!(patient.health.screen().death, Some("Тест"));
}

#[test]
fn cadence_on_run_grows_slower() {
    assert_eq!([cadence(2.0), cadence(4.2), cadence(6.2)], [3.5, 4.2 * 1.75, 4.2 * 1.75 + 1.0]);
}
