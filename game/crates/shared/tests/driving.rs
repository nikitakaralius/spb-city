//! Сверка езды и высот со старой игрой бит в бит. Отпечатки снимает `node game/tools/driving-reference.ts`.
#![cfg(target_arch = "aarch64")]

mod map_kit;

use map_kit::{decoded_city, flag};
use shared::city::Road;
use shared::digest::{Dice, Digest};
use shared::driving::drive::{Drive, DriveInput, DrivenCar, PedalKeys, pedals};
use shared::driving::surface::{CarPlace, RaisedBridge, RoadSurface, follow_road};
use shared::driving::vehicles::{VehicleProfile, vehicles};
use shared::js;

fn assert_print(name: &str, run: impl FnOnce(&mut Digest)) {
    map_kit::assert_print(include_str!("driving.json"), name, run);
}

fn record_trips(digest: &mut Digest, vehicle: Option<&'static VehicleProfile>) {
    let mut dice = Dice::new(71);
    for _ in 0..12 {
        let mut drive = Drive::new();
        let mut car = DrivenCar { gear: 1, rpm: 900.0, vehicle, ..DrivenCar::default() };
        for leg in 0..40 {
            let mut pick = |values: [f64; 6]| values[dice.below(6) as usize];
            let axis = pick([1.0, 1.0, 1.0, 0.5, 0.0, -1.0]);
            let steering = pick([0.0, 0.0, 1.0, -1.0, 0.4, -0.7]);
            let handbrake = dice.below(7) == 0;
            let clutch = dice.below(7) == 0;
            let is_partial = dice.below(4) == 0;
            let grip = [1.0, 1.0, 0.78, 0.58][dice.below(4) as usize];
            let slope = [0.0, 0.0, 0.1, -0.15][dice.below(4) as usize];
            for _ in 0..5 + dice.below(120) {
                let keys = PedalKeys { is_back: axis <= 0.0 && is_partial, is_partial };
                let pressed = pedals(&mut car, axis, keys, leg % 5 != 0);
                let input = DriveInput {
                    throttle: pressed.throttle * vehicle.map_or(1.0, |car| car.power),
                    brake: pressed.brake,
                    is_reverse: pressed.is_reverse,
                    steering,
                    handbrake,
                    clutch,
                    grip,
                    slope,
                };
                drive.step(&mut car, [1.0 / 60.0, 0.004, 0.03, 0.011][dice.below(4) as usize], &input);
                digest.numbers(&[
                    car.heading,
                    car.speed,
                    car.side_speed,
                    car.yaw_rate,
                    car.steer_angle,
                    car.rpm,
                    f64::from(car.gear),
                    car.shift_time,
                    car.throttle,
                    flag(car.is_braking),
                    flag(car.is_handbrake_on),
                    car.forward_acceleration,
                    car.side_acceleration,
                ]);
                let state = &drive.state;
                digest.numbers(&[state.slip_rear, state.slip_front, state.spin, state.angle, state.pitch, state.roll, state.kick]);
            }
            for event in drive.state.events.drain(..) {
                digest.numbers(&[flag(event.is_up), f64::from(event.from), f64::from(event.to), event.rpm, event.throttle]);
            }
        }
    }
}

#[test]
fn step_random_trips_of_every_car_matches_old_game() {
    assert_print("drive.stock", |digest| record_trips(digest, None));
    for vehicle in vehicles() {
        assert_print(&format!("drive.{}", vehicle.id), |digest| record_trips(digest, Some(vehicle)));
    }
}

#[test]
fn ground_on_every_kind_of_bridge_matches_old_game() {
    // Arrange
    let city = decoded_city();
    let surface = RoadSurface::new(&city);
    let is_water = |x: f64, y: f64| (x.floor() + y.floor()) % 3.0 == 0.0;
    let lifted: Vec<&Road> = city.roads.iter().filter(|road| road.is_bridge || road.heights.is_some()).collect();
    let palace_name = city.name_index("Дворцовый мост");
    let palace = city.roads.iter().filter(|road| road.name_index == palace_name).rev().max_by_key(|road| road.point_count()).unwrap();
    let (start_bank, end_bank) = (palace.first_point(), palace.last_point());
    let length = js::hypot(&[end_bank[0] - start_bank[0], end_bank[1] - start_bank[1]]);
    let raised = RaisedBridge { start_bank, end_bank, length, leaf_start: length * 0.4, leaf_end: length * 0.6 };

    // Act + Assert
    assert_print("surface", |digest| {
        let mut dice = Dice::new(5);
        for i in 0..300_000 {
            let road = if i % 20 != 0 { lifted[dice.below(lifted.len() as u32) as usize] } else { palace };
            let at = dice.below(road.point_count() as u32) as usize;
            let x = road.point(at)[0] + dice.between(-12.0, 12.0);
            let y = road.point(at)[1] + dice.between(-12.0, 12.0);
            let level = road.height(at) + dice.between(-0.6, 0.9);
            let bridge = (i % 2 != 0).then_some(&raised);
            digest.number(surface.ground(&city.roads, [x, y], level, is_water, bridge).unwrap_or(-1000.0));
        }
    });
    assert_print("follow", |digest| {
        let mut dice = Dice::new(6);
        for i in 0..40_000 {
            let road = lifted[dice.below(lifted.len() as u32) as usize];
            let at = dice.below(road.point_count() as u32) as usize;
            let car = CarPlace {
                x: road.point(at)[0] + dice.between(-3.0, 3.0),
                y: road.point(at)[1] + dice.between(-3.0, 3.0),
                heading: dice.between(-4.0, 4.0),
                ground: road.height(at) + dice.between(0.0, 0.3),
            };
            let profile = &vehicles()[i % vehicles().len()];
            let rest = follow_road(car, profile, |x, y, level| surface.ground(&city.roads, [x, y], level, is_water, None));
            digest.numbers(&rest.map_or([car.ground, 9.0, 9.0], |rest| [rest.ground, rest.pitch, rest.roll]));
        }
    });
}
