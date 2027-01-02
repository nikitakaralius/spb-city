//! Машина игрока из `client/tests/car/index.test.ts`: предел скорости, люди под колёсами, следы, камера, приборы.

use std::f64::consts::PI;

use play::car::{CameraMode, Car, CarStep, Dash, People};
use render::particles::Puff;
use serde_json::{Value, json};
use shared::driving::drive::DriveInput;
use shared::js::{cos, hypot, sin};
use shared::math::Vec3;
use shared::random::{Random, SeededRandom};
use world::physics::driving::CarState;

use crate::golden::matches_golden;
use crate::street::{Crowd, emitted};

const FRAME: f64 = 1.0 / 60.0;
const CAP: f64 = 50.0;
type Wall = fn(f64, f64) -> bool;

const MARK: usize = 12;
/// Случайные числа, которые старая игра тратила на имена двух геометрий, когда первый раз рисовала машину.
const GEOMETRY_DRAWS: usize = 2 * 4;

struct Ride {
    api: Car,
    car: CarState,
    people: Option<Crowd>,
    random: SeededRandom,
    wet: f64,
    smoke: Vec<Puff>,
}

fn new_car() -> CarState {
    CarState { ground: 0.0, ..CarState::new() }
}

fn gas(throttle: f64) -> DriveInput {
    DriveInput { throttle, ..DriveInput::default() }
}

fn handbrake_turn() -> DriveInput {
    DriveInput { steering: 1.0, handbrake: true, ..DriveInput::default() }
}

/// Двигает машину так, как это делает город.
fn roll(car: &mut CarState) {
    let (s, c) = (sin(car.heading), cos(car.heading));
    car.x += (car.speed * s + car.side_speed * c) * FRAME;
    car.y += (car.speed * c - car.side_speed * s) * FRAME;
}

fn slide(car: &mut CarState) {
    car.y += 0.5;
    (car.speed, car.side_speed) = (10.0, 6.0);
}

impl Ride {
    fn new() -> Self {
        Self {
            api: Car::default(),
            car: new_car(),
            people: Some(Crowd::default()),
            random: SeededRandom::new(1),
            wet: 0.0,
            smoke: Vec::new(),
        }
    }

    fn with_people(people: &[bool]) -> Self {
        Self { people: Some(Crowd::of(people)), ..Self::new() }
    }

    fn step(&mut self, input: DriveInput, cap: f64) -> CarStep {
        let people = self.people.as_mut().map(|people| people as &mut dyn People);
        let step = self.api.step(&mut self.car, input, cap, people, self.wet, 100.0, FRAME, &mut self.random);
        self.smoke.extend(&step.smoke);
        step
    }

    fn ride(&mut self, seconds: f64, input: DriveInput, mut visit: impl FnMut(&mut CarState)) {
        for _ in 0..(seconds / FRAME).round() as usize {
            self.step(input, CAP);
            visit(&mut self.car);
        }
    }

    fn drift(&mut self) {
        self.ride(4.0, gas(1.0), roll);
        self.ride(1.0, handbrake_turn(), roll);
    }

    fn marks_drawn(&self) -> usize {
        self.api.traces.marks.corners.chunks(MARK).filter(|mark| mark.iter().any(|&value| value != 0.0)).count()
    }

    fn darkest(&self) -> f32 {
        self.api.traces.marks.marks.iter().step_by(2).copied().fold(0.0, f32::max)
    }

    fn look(&mut self, yaw: f64, pitch: f64) -> Vec3 {
        self.api.camera.next_view();
        self.settle(yaw, pitch, |_, _| false)
    }

    fn settle(&mut self, yaw: f64, pitch: f64, is_wall: Wall) -> Vec3 {
        let mut place = Vec3::ZERO;
        for _ in 0..200 {
            place = self.api.camera.put(&self.car, yaw, pitch, FRAME, is_wall);
        }
        place
    }
}

fn is_close(actual: Vec3, [x, y, z]: [f64; 3]) -> bool {
    (actual.x - x).abs() < 1e-6 && (actual.y - y).abs() < 1e-6 && (actual.z - z).abs() < 1e-6
}

#[test]
fn step_turning_returns_heading_change() {
    // Arrange
    let mut ride = Ride::new();
    ride.ride(3.0, gas(1.0), |_| {});
    ride.ride(0.5, DriveInput { steering: 1.0, ..gas(1.0) }, |_| {});
    let before = ride.car.heading;

    // Act
    let step = ride.step(DriveInput { steering: 1.0, ..gas(0.0) }, CAP);

    // Assert
    assert!(step.turned > 0.0 && step.turned == ride.car.heading - before);
}

#[test]
fn step_full_throttle_does_not_go_faster_than_cap() {
    for cap in [9.0, 14.0, 30.0] {
        // Arrange
        let mut ride = Ride::new();
        let mut fastest: f64 = 0.0;

        // Act
        for _ in 0..1200 {
            ride.step(gas(1.0), cap);
            fastest = fastest.max(ride.car.speed);
        }

        // Assert
        assert!(fastest <= cap * 1.02 && fastest > cap - 1.5, "{fastest}");
    }
}

#[test]
fn step_much_faster_than_cap_brakes_by_itself() {
    // Arrange
    let mut ride = Ride::new();
    ride.car.speed = 20.0;

    // Act
    ride.step(gas(0.0), 14.0);
    let is_braking = ride.car.is_braking;
    for _ in 0..59 {
        ride.step(gas(0.0), 14.0);
    }

    // Assert
    assert!(is_braking && ride.car.speed < 16.0);
}

#[test]
fn step_slightly_faster_than_cap_only_coasts() {
    // Arrange
    let mut ride = Ride::new();
    ride.car.speed = 14.4;

    // Act
    ride.step(gas(1.0), 14.0);

    // Assert
    assert_eq!((ride.car.is_braking, ride.car.throttle), (false, 0.0));
}

#[test]
fn step_car_placed_anew_forgets_previous_ride() {
    // Arrange
    let mut ride = Ride::new();
    ride.ride(5.0, gas(1.0), |_| {});
    ride.ride(1.0, handbrake_turn(), |_| {});
    ride.car = CarState { placement: 1, ..new_car() };

    // Act
    ride.step(gas(0.0), CAP);

    // Assert
    let state = &ride.api.drive.state;
    assert_eq!((state.slip_rear, state.slip_front, state.spin, state.events.len()), (0.0, 0.0, 0.0, 0));
}

#[test]
fn step_person_ahead_is_thrown_and_slows_car() {
    // Arrange
    let mut ride = Ride::with_people(&[false]);
    (ride.car.speed, ride.car.heading) = (10.0, PI / 2.0);

    // Act
    let step = ride.step(gas(0.0), CAP);

    // Assert
    let (_, direction, force) = ride.people.expect("прохожие").hits[0];
    assert!((direction.x - 1.0).abs() < 1e-6 && direction.y == 0.25 && direction.z.abs() < 1e-6);
    assert!(force > 1.9 && force <= 2.0);
    assert!(step.people_hit == 3 && ride.car.speed < 10.0 * 0.96_f64.powi(3) && ride.car.speed > 8.5);
}

#[test]
fn step_fast_looks_for_people_across_whole_bumper() {
    // Arrange
    let mut ride = Ride::new();
    (ride.car.x, ride.car.y, ride.car.ground, ride.car.speed) = (5.0, 7.0, 2.0, 10.0);

    // Act
    ride.step(gas(0.0), CAP);

    // Assert
    let people = ride.people.expect("прохожие");
    let asked = people.asked.borrow();
    let reach = 2.1 + ride.car.speed * FRAME;
    assert!(asked.iter().zip([4.3, 5.0, 5.7]).all(|((from, ..), x)| (from.x - x).abs() < 1e-6));
    assert!(asked.iter().all(|(from, heading, limit)| {
        from.y == 2.7 && (from.z + 7.0).abs() < 1e-9 && heading.z == -1.0 && (limit - reach).abs() < 1e-9
    }));
}

#[test]
fn step_drifting_car_looks_along_its_movement() {
    // Arrange
    let mut ride = Ride::new();
    (ride.car.speed, ride.car.side_speed) = (6.0, 6.0);

    // Act
    ride.step(gas(0.0), CAP);

    // Assert
    let heading = ride.people.expect("прохожие").asked.borrow()[0].1;
    assert!(heading.x > 0.6 && heading.z < -0.6);
}

#[test]
fn step_slow_or_lying_person_hits_nobody() {
    for (speed, people) in [(3.9, [false]), (10.0, [true])] {
        // Arrange
        let mut ride = Ride::with_people(&people);
        ride.car.speed = speed;

        // Act
        let step = ride.step(gas(0.0), CAP);

        // Assert
        assert_eq!(step.people_hit, 0);
    }
}

#[test]
fn step_person_hit_force_stays_within_limits() {
    for (speed, force) in [(4.5, 1.5), (40.0, 4.0)] {
        // Arrange
        let mut ride = Ride::with_people(&[false, true, true]);
        ride.car.speed = speed;

        // Act
        ride.step(gas(0.0), CAP);

        // Assert
        assert_eq!(ride.people.expect("прохожие").hits[0].2, force);
    }
}

#[test]
fn step_drift_traces_match_golden() {
    // Arrange
    let mut ride = Ride::new();
    for _ in 0..GEOMETRY_DRAWS {
        ride.random.unit();
    }

    // Act
    ride.drift();

    // Assert
    let marks = &ride.api.traces.marks;
    let puffs: Vec<Value> = ride.smoke.iter().step_by(10).map(emitted).collect();
    let written = json!([&marks.corners[..MARK * 40], &marks.marks[..8 * 40]]);
    matches_golden("car/traces", &json!({ "written": written, "count": ride.marks_drawn(), "puffs": puffs }));
}

#[test]
fn step_cruising_straight_leaves_no_traces() {
    // Arrange
    let mut ride = Ride::new();
    ride.car.speed = 15.0;

    // Act
    ride.ride(1.0, gas(0.2), |_| {});

    // Assert
    assert_eq!((ride.marks_drawn(), ride.smoke.len()), (0, 0));
}

#[test]
fn step_wet_road_smokes_less_and_leaves_paler_marks() {
    // Arrange
    let drift = |wet: f64| {
        let mut ride = Ride { wet, ..Ride::new() };
        ride.drift();
        ride.smoke.len() as f64
    };
    let darkest = |wet: f64| {
        let mut ride = Ride { wet, ..Ride::new() };
        ride.ride(1.5, gas(0.0), slide);
        ride.darkest()
    };

    // Act
    let (smoke, marks) = ([drift(0.0), drift(1.0)], [darkest(0.0), darkest(1.0)]);

    // Assert
    assert!(smoke[1] > 0.0 && smoke[1] < smoke[0] * 0.6);
    assert!(marks[1] > 0.0 && marks[1] < marks[0] * 0.5);
}

#[test]
fn step_slide_without_moving_does_not_stretch_mark() {
    // Arrange
    let mut ride = Ride::new();
    ride.ride(4.0, gas(1.0), |_| {});
    let before = ride.marks_drawn();
    let place = ride.car.clone();

    // Act
    ride.ride(0.3, handbrake_turn(), |car| (car.x, car.y, car.heading) = (place.x, place.y, place.heading));

    // Assert
    assert_eq!(ride.marks_drawn(), before);
}

#[test]
fn step_car_moved_far_while_sliding_does_not_draw_mark_across_city() {
    // Arrange
    let mut ride = Ride::new();
    ride.drift();

    // Act
    ride.car.y += 300.0;
    ride.ride(0.5, handbrake_turn(), roll);

    // Assert
    let length = |mark: &[f32]| hypot(&[f64::from(mark[0] - mark[9]), f64::from(mark[2] - mark[11])]);
    assert!(ride.marks_drawn() > 5 && ride.api.traces.marks.corners.chunks(MARK).all(|mark| length(mark) < 5.0));
}

#[test]
fn step_long_drift_reuses_oldest_marks() {
    // Arrange
    let mut ride = Ride::new();
    ride.ride(1.0, gas(0.0), slide);
    let first = ride.api.traces.marks.corners[..MARK].to_vec();

    // Act
    ride.ride(10.0, gas(0.0), slide);

    // Assert
    assert_eq!(ride.marks_drawn(), ride.api.traces.marks.corners.len() / MARK);
    assert_ne!(ride.api.traces.marks.corners[..MARK], first);
}

#[test]
fn dash_shows_speed_and_gear() {
    // Arrange
    let mut car = new_car();
    (car.speed, car.side_speed, car.gear, car.rpm) = (30.0, 4.0, 4, 3400.0);
    let mut reverse = new_car();
    (reverse.speed, reverse.gear, reverse.rpm) = (-10.0, -1, 9000.0);
    let mut limit = new_car();
    limit.rpm = 5400.0;

    // Act
    let dashes = [Dash::new(&car, true), Dash::new(&reverse, false)];

    // Assert
    let expected = [
        Dash { gear: "4".into(), speed: 109, revs: 0.5, is_hot: false, is_inside: true },
        Dash { gear: "R".into(), speed: 36, revs: 1.0, is_hot: true, is_inside: false },
    ];
    assert_eq!(dashes, expected);
    assert!(!Dash::new(&limit, false).is_hot);
}

#[test]
fn next_view_three_times_returns_inside() {
    // Arrange
    let mut ride = Ride::new();
    let mut seen = Vec::new();

    // Act
    for _ in 0..4 {
        let camera = &ride.api.camera;
        seen.push((camera.mode, camera.follow(), camera.pitch()));
        ride.api.camera.next_view();
    }

    // Assert
    let inside = (CameraMode::Inside, 1.0, -0.09);
    assert_eq!(seen, [inside, (CameraMode::Behind, 0.5, -0.13), (CameraMode::FarBehind, 0.5, -0.13), inside]);
}

#[test]
fn heading_follows_drift_within_limit() {
    // Arrange
    let mut ride = Ride::new();
    (ride.car.speed, ride.car.side_speed) = (10.0, 4.0);
    ride.step(gas(0.0), CAP);
    let angle = ride.api.drive.state.angle;

    // Act
    let inside = ride.api.heading(&ride.car);
    ride.api.camera.next_view();
    let outside = ride.api.heading(&ride.car);
    ride.car.speed = 2.9;
    let slow = ride.api.heading(&ride.car);
    (ride.car.speed, ride.car.side_speed) = (5.0, -20.0);
    ride.step(gas(0.0), CAP);
    let huge = ride.api.heading(&ride.car);

    // Assert
    assert!((inside - angle * 0.45).abs() < 1e-12 && (outside - angle * 0.72).abs() < 1e-12 && inside > 0.0);
    assert_eq!((slow, huge), (0.0, -0.6));
}

#[test]
fn camera_open_street_stands_behind_and_above_car() {
    // Arrange
    let mut ride = Ride::new();
    (ride.car.x, ride.car.y, ride.car.ground) = (10.0, 20.0, 3.0);

    // Act
    let near = ride.look(0.0, 0.0);
    let far = ride.look(0.0, 0.0);

    // Assert
    assert!(is_close(near, [10.0, 4.2, -14.4]) && is_close(far, [10.0, 4.5, -11.6]), "{near:?} {far:?}");
}

#[test]
fn camera_high_speed_moves_away_no_more_than_limit() {
    for (speed, stretch) in [(10.0, 1.04), (100.0, 1.16)] {
        // Arrange
        let mut ride = Ride::new();
        ride.car.speed = speed;

        // Act
        let place = ride.look(0.0, 0.0);

        // Assert
        assert!((place.z - 5.6 * stretch).abs() < 1e-6);
    }
}

#[test]
fn camera_view_changed_moves_smoothly() {
    // Arrange
    let mut ride = Ride::new();
    let before = ride.look(0.0, 0.0);
    ride.api.camera.next_view();

    // Act
    let after = ride.api.camera.put(&ride.car, 0.0, 0.0, FRAME, |_, _| false);

    // Assert
    assert!(after.z > before.z && after.z < before.z + 0.5);
}

#[test]
fn camera_player_looks_down_and_up_stays_above_ground() {
    // Arrange
    let mut ride = Ride::new();

    // Act
    let down = ride.look(PI / 2.0, -0.5);
    ride.car.ground = 2.0;
    let up = ride.settle(0.0, 1.0, |_, _| false);

    // Assert
    assert!(is_close(down, [-5.6 * cos(0.5), 1.2 + 5.6 * sin(0.5), 0.0]));
    assert_eq!(up.y, 2.35);
}

#[test]
fn camera_wall_behind_stops_before_it() {
    let walls: [(Wall, f64); 2] = [(|_, y| y <= -4.0, 3.1), (|_, y| y <= -1.0, 1.2)];
    for (is_wall, expected) in walls {
        // Arrange
        let mut ride = Ride::new();
        ride.api.camera.next_view();

        // Act
        let place = ride.settle(0.0, 0.0, is_wall);

        // Assert
        assert!((place.z - expected).abs() < 1e-6);
    }
}

#[test]
fn camera_body_swaying_follows_partly() {
    // Arrange
    let mut ride = Ride::new();
    let still = ride.look(0.0, 0.0);
    ride.car.heave = 0.5;

    // Act
    let raised = ride.settle(0.0, 0.0, |_, _| false);

    // Assert
    assert!((raised.y - still.y - 0.2).abs() < 1e-6);
}
