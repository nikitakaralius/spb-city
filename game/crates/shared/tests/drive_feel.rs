//! Как машина едет: разгон, торможение, повороты, заносы. Пороги те же, что в `client/tests/city/drive.test.ts` и `weight.test.ts`.

use std::sync::LazyLock;

use shared::driving::drive::{Drive, DriveInput, DrivenCar};
use shared::driving::vehicles::{Drivetrain, FULL_HELP, VehicleProfile, vehicles};
use shared::js;

const PARTIAL: f64 = 0.68;
const STEADY: &[f64] = &[0.01];
const SCHEDULES: [&[f64]; 4] = [&[0.05], &[1.0 / 60.0], &[1.0 / 144.0], &[0.004, 0.021, 0.013, 0.062]];

/// Машины без своих размеров: «Классика» с разным приводом.
static PLAIN: LazyLock<[VehicleProfile; 2]> = LazyLock::new(|| {
    [Drivetrain::Rear, Drivetrain::Front].map(|drivetrain| VehicleProfile {
        drivetrain,
        pull: 0.0,
        help: FULL_HELP,
        ..vehicles()[0].clone()
    })
});

fn rear_driven() -> Option<&'static VehicleProfile> {
    Some(&PLAIN[0])
}

fn front_driven() -> Option<&'static VehicleProfile> {
    Some(&PLAIN[1])
}

#[derive(Clone, Copy, Debug)]
struct Row {
    t: f64,
    x: f64,
    y: f64,
    speed: f64,
    yaw_rate: f64,
    /// Градусы.
    yaw: f64,
    angle: f64,
    steer: f64,
    throttle: f64,
    kick: f64,
    slip_rear: f64,
    slip_front: f64,
    spin: f64,
}

struct Ride {
    drive: Drive,
    car: DrivenCar,
    frames: &'static [f64],
    x: f64,
    y: f64,
}

impl Ride {
    fn new(kph: f64, vehicle: Option<&'static VehicleProfile>, frames: &'static [f64]) -> Self {
        let gear = if kph < 51.0 {
            1
        } else if kph < 70.0 {
            2
        } else if kph < 88.0 {
            3
        } else {
            4
        };
        let speed = kph / 3.6;
        let rpm = f64::max(900.0, speed * (100.0 / 0.66) * [0.0, 2.6, 1.9, 1.5, 1.22][gear as usize]);
        Self { drive: Drive::new(), car: DrivenCar { speed, gear, rpm, vehicle, ..DrivenCar::default() }, frames, x: 0.0, y: 0.0 }
    }

    fn at(kph: f64) -> Self {
        Self::new(kph, None, STEADY)
    }

    fn run(&mut self, seconds: f64, input: DriveInput) -> Vec<Row> {
        let mut rows = vec![];
        let mut t = 0.0;
        while t < seconds - 1e-9 {
            let dt = f64::min(self.frames[rows.len() % self.frames.len()], seconds - t);
            self.drive.step(&mut self.car, dt, &input);
            t += dt;
            let (car, state) = (&self.car, &self.drive.state);
            let (s, c) = (js::sin(car.heading), js::cos(car.heading));
            self.x += (s * car.speed + c * car.side_speed) * dt;
            self.y += (c * car.speed - s * car.side_speed) * dt;
            rows.push(Row {
                t,
                x: self.x,
                y: self.y,
                speed: js::hypot(&[car.speed, car.side_speed]),
                yaw_rate: car.yaw_rate,
                yaw: car.heading.to_degrees(),
                angle: state.angle.to_degrees(),
                steer: car.steer_angle,
                throttle: car.throttle,
                kick: state.kick,
                slip_rear: state.slip_rear,
                slip_front: state.slip_front,
                spin: state.spin,
            });
        }
        rows
    }

    fn accelerate_to(&mut self, kph: f64) {
        while self.car.speed * 3.6 < kph {
            self.run(0.01, gas(1.0, 0.0));
        }
        (self.x, self.y) = (0.0, 0.0);
    }
}

fn gas(throttle: f64, steering: f64) -> DriveInput {
    DriveInput { throttle, steering, ..DriveInput::default() }
}

fn handbrake(throttle: f64, steering: f64) -> DriveInput {
    DriveInput { handbrake: true, ..gas(throttle, steering) }
}

fn clutch(throttle: f64, steering: f64) -> DriveInput {
    DriveInput { clutch: true, ..gas(throttle, steering) }
}

fn braking() -> DriveInput {
    DriveInput { brake: 1.0, ..DriveInput::default() }
}

fn is_near(value: f64, expected: f64, gap: f64) -> bool {
    (value - expected).abs() < gap
}

#[test]
fn launch_turn_brake_reverse_behaves_like_car() {
    // Arrange
    let mut ride = Ride::at(0.0);

    // Act
    let straight = ride.run(6.0, gas(1.0, 0.0));
    let (speed, gear) = (ride.car.speed, ride.car.gear);
    let turn = ride.run(3.0, gas(PARTIAL, 0.45));
    let stop = *ride.run(6.0, braking()).last().unwrap();
    ride.run(1.0, DriveInput { is_reverse: true, ..gas(1.0, 0.0) });

    // Assert
    assert!(straight.iter().all(|row| row.yaw == 0.0 && row.slip_rear == 0.0));
    assert!(speed > 15.0 && gear > 1);
    assert!(turn.iter().all(|row| row.angle.abs() < 10.0 && row.kick == 0.0));
    assert_eq!(stop.speed, 0.0);
    assert!(ride.car.gear == -1 && ride.car.speed < -1.0);
}

#[test]
fn brake_from_each_speed_stops_in_known_distance() {
    // Arrange
    let mut ride = Ride::at(0.0);

    // Act
    let launch = ride.run(18.0, gas(1.0, 0.0));

    // Assert
    for (kph, time, distance) in [(30.0, 3.1, 3.45), (50.0, 5.0, 9.2), (80.0, 10.3, 22.6), (100.0, 15.4, 34.5)] {
        let reached = launch.iter().find(|row| row.speed * 3.6 >= kph).unwrap().t;
        let end = *Ride::at(kph).run(5.0, braking()).last().unwrap();
        assert!(is_near(reached, time, time * 0.1), "{kph}: {reached}");
        assert!(is_near(end.y, distance, distance * 0.1) && end.speed == 0.0 && end.x == 0.0, "{kph}: {end:?}");
    }
    let release = ride.run(1.0, gas(0.0, 0.0));
    let rise = launch.iter().find(|row| row.throttle >= 0.9).unwrap().t;
    let fall = release.iter().find(|row| row.throttle <= 0.1).unwrap().t;
    assert!((0.35..=0.5).contains(&rise) && (0.2..=0.3).contains(&fall));
}

#[test]
fn steer_short_tap_stays_in_lane() {
    for kph in [30.0, 50.0, 70.0, 80.0, 90.0, 100.0] {
        // Arrange
        let mut tap = Ride::at(kph);
        let mut correct = Ride::at(kph);

        // Act
        let lock = tap.run(0.1, gas(0.0, 1.0)).last().unwrap().steer.to_degrees();
        let offset = tap.run(0.9, gas(0.0, 0.0)).last().unwrap().x;
        correct.run(0.1, gas(0.0, 1.0));
        correct.run(0.3, gas(0.0, 0.0));
        correct.run(0.1, gas(0.0, -1.0));
        let lane = correct.run(3.0, gas(0.0, 0.0));

        // Assert
        assert!(offset > 0.2 && offset < 0.35 && lock > 1.5 && lock < 5.5, "{kph}: {offset} {lock}");
        assert!(lane.iter().all(|row| row.x.abs() + 0.825 + 2.09 * row.yaw.to_radians().sin().abs() < 1.4));
        let end = lane.last().unwrap();
        assert!(end.yaw.abs() < 0.1 && end.x.abs() < 0.2);
    }
}

#[test]
fn full_throttle_turn_at_road_speed_does_not_slide() {
    for kph in [30.0, 50.0, 80.0] {
        // Act
        let dry = Ride::at(kph).run(2.0, gas(1.0, 1.0));
        let wet = [0.78, 0.58].map(|grip| Ride::at(kph).run(3.0, DriveInput { grip, ..gas(1.0, -1.0) }));

        // Assert
        assert!(dry.iter().all(|row| row.angle.abs() < 6.0 && row.spin == 0.0));
        assert!(wet.iter().flatten().all(|row| row.angle.abs() < 10.0 && row.spin == 0.0));
    }
}

#[test]
fn handbrake_brief_press_rotates_and_recovers() {
    for kph in [30.0, 50.0, 70.0] {
        // Arrange
        let mut ride = Ride::at(kph);

        // Act
        let lock = ride.run(0.1, handbrake(0.0, 1.0));
        let entry = *ride.run(0.5, gas(0.0, 1.0)).last().unwrap();
        let exit = ride.run(2.0, gas(0.0, 0.0));

        // Assert
        assert!(lock.iter().all(|row| row.slip_rear > 0.9));
        assert!(entry.yaw > 20.0 && entry.yaw < 45.0 && entry.angle < -10.0 && entry.angle > -25.0);
        assert!(entry.speed * 3.6 > kph - 7.0 && entry.speed * 3.6 < kph);
        assert!(exit[90..].iter().all(|row| row.angle.abs() < 3.0 && row.yaw_rate.abs() < 0.1 && row.speed > 3.0));
    }
}

#[test]
fn handbrake_tap_shorter_than_step_matches_every_frame_schedule() {
    let replay = |frames, sign: f64, duration: f64| {
        let mut ride = Ride::new(50.0, None, frames);
        ride.run(duration, handbrake(0.0, sign));
        let end = *ride.run(0.6 - duration, gas(0.0, sign)).last().unwrap();
        assert!(!ride.car.is_handbrake_on);
        [sign * end.yaw, sign * end.angle, end.speed]
    };

    // Arrange
    let reference = replay(STEADY, 1.0, 0.1);

    for frames in SCHEDULES {
        // Act
        let tap = replay(frames, -1.0, 0.004);

        // Assert
        assert!(tap.iter().zip(reference).all(|(&value, expected)| is_near(value, expected, 1e-6)));
    }
}

#[test]
fn reset_after_handbrake_forgets_slide() {
    // Arrange
    let mut ride = Ride::at(50.0);
    ride.run(0.004, handbrake(0.0, 1.0));

    // Act
    ride.drive.reset();
    let rows = ride.run(0.1, gas(0.0, 0.0));

    // Assert
    assert!(rows.iter().all(|row| row.slip_rear == 0.0 && row.yaw == 0.0));
}

#[test]
fn drift_on_power_lasts_only_with_rear_drive() {
    for (vehicle, power) in [(rear_driven(), 1.0), (front_driven(), 0.68)] {
        // Arrange
        let mut ride = Ride::new(50.0, vehicle, STEADY);

        // Act
        ride.run(0.1, handbrake(power, 1.0));
        let arc = ride.run(3.0, gas(power * PARTIAL, 1.0));

        // Assert
        let end = arc.last().unwrap().angle;
        assert!(arc[49].angle < -12.0);
        assert!(if power < 1.0 { end.abs() < 5.0 } else { end < -20.0 }, "{end}");
    }
}

#[test]
fn donut_either_side_is_symmetric_and_stops_without_gas() {
    for (sign, vehicle) in [(-1.0, None), (1.0, rear_driven())] {
        // Arrange
        let mut ride = Ride::new(0.0, vehicle, STEADY);

        // Act
        let circle = ride.run(10.0, gas(1.0, sign));
        let coast = ride.run(12.0, gas(0.0, sign));

        // Assert
        assert!(is_near(sign * circle.last().unwrap().yaw, 765.8, 2.0));
        assert!(circle[300..].iter().all(|row| -sign * row.angle > 35.0 && sign * row.yaw_rate > 1.0 && row.speed < 6.0));
        assert!(coast[coast.len() - 100..].iter().all(|row| row.speed == 0.0 && row.yaw_rate == 0.0));
    }
}

#[test]
fn clutch_held_key_kicks_once() {
    // Arrange
    let mut ride = Ride::at(0.0);
    ride.run(4.0, gas(1.0, 0.0));

    // Act
    ride.run(0.004, clutch(PARTIAL, 1.0));
    let tap = ride.run(1.996, gas(PARTIAL, 1.0));
    let held = ride.run(2.0, clutch(PARTIAL, 1.0));

    // Assert
    assert!(tap.iter().any(|row| row.kick > 0.4 && row.slip_rear > 0.8));
    assert!(tap[30..].iter().all(|row| row.kick == 0.0) && tap.last().unwrap().angle < -20.0);
    assert!(held.iter().any(|row| row.kick > 0.0) && held[30..].iter().all(|row| row.kick == 0.0));
}

#[test]
fn clutch_without_forward_power_does_not_kick() {
    // Arrange
    let mut ride = Ride::at(0.0);

    // Act
    let launch = ride.run(1.0, clutch(1.0, 0.0));
    ride.run(3.0, gas(1.0, 0.0));
    let blocked = [
        DriveInput { is_reverse: true, ..clutch(1.0, 0.0) },
        DriveInput { brake: 1.0, ..clutch(1.0, 0.0) },
        DriveInput { handbrake: true, ..clutch(1.0, 0.0) },
    ]
    .map(|input| {
        ride.run(0.5, gas(1.0, 0.0));
        ride.run(0.2, input)
    });

    // Assert
    assert!(launch.iter().chain(blocked.iter().flatten()).all(|row| row.kick == 0.0));
}

#[test]
fn drift_sustained_keeps_speed_and_radius() {
    // Arrange
    let mut ride = Ride::at(0.0);
    ride.accelerate_to(48.0);
    ride.run(0.3, handbrake(1.0, 1.0));

    for (throttle, speed, radius) in [(PARTIAL, 10.8, 14.4), (0.55, 8.6, 9.4), (PARTIAL, 10.8, 14.4)] {
        // Act
        let arc = ride.run(10.0, gas(throttle, 1.0));

        // Assert
        assert!(arc.iter().all(|row| row.yaw_rate > 0.0 && row.angle < -5.0));
        let is_steady = |row: &Row| {
            row.angle < -20.0 && row.steer < 0.0 && is_near(row.speed, speed, 0.5) && is_near(row.speed / row.yaw_rate, radius, 1.0)
        };
        assert!(arc[arc.len() - 400..].iter().all(is_steady));
    }
}

fn linked_turns(sign: f64, frames: &'static [f64]) -> Vec<[f64; 3]> {
    let mut ride = Ride::new(0.0, rear_driven(), frames);
    ride.accelerate_to(58.0);
    ride.run(0.2, clutch(PARTIAL, sign));
    ride.run(8.0, gas(PARTIAL, sign));
    let mut ends: Vec<Row> = [-sign, sign, -sign]
        .map(|side| {
            let rows = ride.run(1.5, gas(PARTIAL, side));
            let reversal = rows.iter().find(|row| side * row.angle < 0.0).unwrap().t;
            assert!(reversal > 0.2 && reversal < 0.9);
            assert!(rows.iter().all(|row| row.speed > 12.0 && row.angle.abs() < 40.0));
            assert!(side * rows.last().unwrap().angle < -20.0);
            *rows.last().unwrap()
        })
        .to_vec();
    ends.push(*ride.run(2.0, gas(0.0, 0.0)).last().unwrap());
    ends.iter().map(|row| [row.speed, sign * row.yaw, sign * row.angle]).collect()
}

#[test]
fn linked_drift_turns_repeat_on_every_frame_schedule() {
    // Arrange
    let reference = linked_turns(1.0, STEADY);

    for frames in SCHEDULES {
        // Act
        let replay = linked_turns(-1.0, frames);

        // Assert
        assert!(replay.iter().flatten().zip(reference.iter().flatten()).all(|(&a, &b)| is_near(a, b, 1e-6)));
    }
}

#[test]
fn front_drive_spins_front_tyres_and_regains_grip() {
    // Arrange
    let mut ride = Ride::new(0.0, front_driven(), STEADY);
    ride.run(4.0, gas(1.0, 0.0));

    // Act
    let pulse = ride.run(0.2, clutch(PARTIAL, 0.0));
    let turn = ride.run(4.0, gas(PARTIAL, 1.0));
    let slide = ride.run(0.35, handbrake(PARTIAL, 1.0));
    let exit = ride.run(3.0, gas(PARTIAL, 0.0));

    // Assert
    assert!(pulse.iter().any(|row| row.slip_front > 0.8 && row.slip_rear < 0.05));
    assert!(turn.iter().all(|row| row.angle.abs() < 15.0));
    assert!(slide.iter().any(|row| row.slip_rear > 0.9));
    assert!(exit.last().unwrap().angle.abs() < 2.0);
}

const FRAME: f64 = 1.0 / 60.0;

/// Машина из гаража, разогнанная до `speed` метров в секунду.
fn cruise(vehicle: &'static VehicleProfile, speed: f64) -> Ride {
    let mut ride = Ride::new(0.0, Some(vehicle), &[FRAME]);
    while ride.car.speed < speed {
        ride.run(FRAME, own_gas(vehicle, 1.0, 0.0));
    }
    ride
}

fn own_gas(vehicle: &VehicleProfile, throttle: f64, steering: f64) -> DriveInput {
    gas(throttle * vehicle.power, steering * vehicle.steering_scale)
}

#[test]
fn held_turn_every_vehicle_pulls_and_keeps_inertia() {
    for vehicle in vehicles() {
        // Arrange
        let mut ride = cruise(vehicle, 14.0);

        // Act
        ride.run(2.5, own_gas(vehicle, 0.4, 1.0));
        let (before, pull) = (ride.car.yaw_rate, ride.car.yaw_rate * ride.car.speed / 9.81);
        ride.run(0.25, gas(0.0, 0.0));
        let soon = ride.car.yaw_rate;
        ride.run(1.5, gas(0.0, 0.0));

        // Assert
        assert!(pull > 0.6 && pull < 1.15, "{}: {pull}", vehicle.id);
        assert!(soon > before * 0.3 && ride.car.yaw_rate.abs() < before * 0.05, "{}", vehicle.id);
    }
}

#[test]
fn weave_and_slide_every_vehicle_feels_heavy() {
    let widest = |rows: Vec<Row>| rows.iter().fold(0.0, |widest, row| f64::max(widest, row.angle.abs()));
    for vehicle in vehicles() {
        // Arrange
        let mut weaving = cruise(vehicle, 28.0);

        // Act
        let fastest = (0..12)
            .flat_map(|i| weaving.run(0.25, own_gas(vehicle, 0.5, if i % 2 == 0 { 1.0 } else { -1.0 })))
            .fold(0.0, |fastest, row| f64::max(fastest, row.yaw_rate.abs()));
        let turn = widest(cruise(vehicle, 14.0).run(4.0, own_gas(vehicle, 1.0, 1.0)));
        let slide = widest(cruise(vehicle, 18.0).run(1.0, handbrake(0.0, vehicle.steering_scale)));

        // Assert
        assert!(fastest.to_degrees() < 32.0, "{}: {fastest}", vehicle.id);
        assert!(turn < 12.0 && slide > 20.0, "{}: {turn} {slide}", vehicle.id);
    }
}
