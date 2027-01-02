//! Кто толкает предметы: игрок, прохожие и машины рядом. Собираются заново каждый кадр.

use std::f64::consts::PI;

use shared::js;
use shared::motion::PlayerMode;

use super::street::{StreetCar, StreetFrame};
use crate::physics::ground::TramSection;
use crate::physics::rigid::{KinematicPerson, KinematicVehicle, PhysicsWorld, RigidBody};

const BUS_HALF_LENGTH: f64 = 5.9;
const TRAM_HALF_LENGTH: f64 = 6.9;
const MAX_PEOPLE: usize = 40;
const MAX_VEHICLES: usize = 90;

/// `big_half_length` есть у автобуса и вагона.
fn vehicle(car: &StreetCar, big_half_length: Option<f64>) -> KinematicVehicle {
    let (sin, cos) = (js::sin(car.yaw), js::cos(car.yaw));
    let half_length = big_half_length.unwrap_or(2.2);
    let is_big = big_half_length.is_some();
    KinematicVehicle {
        x: car.x,
        y: car.height,
        z: -car.y,
        sin,
        cos,
        half_length,
        half_width: if is_big { 1.28 } else { 0.92 },
        body_height: if is_big { 3.0 } else { 0.86 },
        cabin_height: if is_big { 3.0 } else { 1.44 },
        cabin_rear: -1.6,
        cabin_front: 0.7,
        reach_sq: (half_length + 1.2) * (half_length + 1.2) + 2.0,
        velocity: [sin * car.speed, -cos * car.speed],
        is_big,
        has_alarm: car.has_alarm,
    }
}

fn add_people(physics: &mut PhysicsWorld, frame: &StreetFrame) {
    let player = &frame.player;
    if frame.mode == PlayerMode::Walk && !player.is_swimming {
        physics.people.push(KinematicPerson {
            x: player.x,
            y: player.eyes - 1.72,
            z: -player.y,
            height: 1.75,
            radius: 0.34,
            velocity: [player.velocity[0], -player.velocity[1]],
            is_player: true,
        });
    }
    for walker in frame.passersby.iter().filter(|walker| frame.is_near(walker.x, walker.y, 34.0)) {
        if physics.people.len() >= MAX_PEOPLE {
            break;
        }
        physics.people.push(KinematicPerson {
            x: walker.x,
            y: walker.height + 0.1,
            z: -walker.y,
            height: 1.7,
            radius: 0.22,
            velocity: [js::sin(walker.yaw) * walker.speed, -js::cos(walker.yaw) * walker.speed],
            is_player: false,
        });
    }
}

fn add_vehicles(physics: &mut PhysicsWorld, frame: &StreetFrame) {
    let vehicles = &mut physics.vehicles;
    let moving = frame.cars.iter().filter(|car| frame.is_near(car.x, car.y, 75.0));
    vehicles.extend(moving.map(|car| vehicle(car, car.is_bus.then_some(BUS_HALF_LENGTH))));
    let standing = frame.standing_cars.iter().filter(|car| frame.is_near(car.x, car.y, 40.0));
    vehicles.extend(standing.map(|car| vehicle(&StreetCar { speed: 0.0, ..*car }, None)));
    vehicles.extend(frame.driven.map(|car| vehicle(&StreetCar { has_alarm: true, ..car }, None)));
    for tram in frame.trams.iter().filter(|tram| tram.distance < 70.0) {
        vehicles.extend(tram.sections.iter().map(|section| {
            let TramSection { x, y, heading } = *section;
            let car = StreetCar { x, y, yaw: heading, speed: tram.speed, height: tram.height, is_bus: false, has_alarm: false };
            vehicle(&car, Some(TRAM_HALF_LENGTH))
        }));
    }
}

fn add_parked(physics: &mut PhysicsWorld, frame: &StreetFrame) {
    for tile in frame.tiles.iter().filter(|tile| tile.is_near([frame.player.x, frame.player.y], 290.0)) {
        let [origin_x, origin_y] = tile.parked.origin;
        for car in &tile.parked.cars {
            let (x, y) = (origin_x + car.x, origin_y - car.z);
            if !frame.is_near(x, y, 24.0) || physics.vehicles.len() >= MAX_VEHICLES {
                continue;
            }
            let car = StreetCar { x, y, yaw: PI - car.yaw, speed: 0.0, height: 0.0, is_bus: false, has_alarm: true };
            physics.vehicles.push(vehicle(&car, None));
        }
    }
}

pub(super) fn collect(physics: &mut PhysicsWorld, frame: &StreetFrame, is_anything_moving: bool) {
    physics.vehicles.clear();
    physics.people.clear();
    add_people(physics, frame);
    add_vehicles(physics, frame);
    if physics.awake_count() > 0 || is_anything_moving {
        add_parked(physics, frame);
    }
}

fn is_touched_by(person: &KinematicPerson, body: &RigidBody) -> bool {
    let radius = body.kind.bounding_radius;
    let (dx, dz) = (person.x - body.place.x, person.z - body.place.z);
    let reach = radius * 0.8 + person.radius;
    let [vx, vz] = person.velocity;
    dx * dx + dz * dz < reach * reach
        && vx * vx + vz * vz > 0.04
        && person.y < body.place.y + radius
        && (person.is_player || body.kind.mass < 7.0)
}

fn is_run_over_by(vehicle: &KinematicVehicle, body: &RigidBody) -> bool {
    let radius = body.kind.bounding_radius;
    let [vx, vz] = vehicle.velocity;
    let (dx, dz) = (body.place.x - vehicle.x, body.place.z - vehicle.z);
    let along = dx * vehicle.sin - dz * vehicle.cos;
    let across = dx * vehicle.cos + dz * vehicle.sin;
    vx * vx + vz * vz >= 0.2 && along.abs() < vehicle.half_length + radius + 0.1 && across.abs() < vehicle.half_width + radius * 0.7
}

/// Спящие предметы просыпаются, когда их задевает идущий человек или едущая машина.
pub(super) fn wake_touched(physics: &mut PhysicsWorld) {
    for body in physics.bodies.iter_mut().filter(|body| body.is_present && !body.is_awake) {
        if physics.people.iter().any(|person| is_touched_by(person, body))
            || physics.vehicles.iter().any(|vehicle| is_run_over_by(vehicle, body))
        {
            body.wake();
        }
    }
}

/// Тяжёлые предметы не пускают игрока сквозь себя: возвращает поправленное место.
pub(super) fn push_out(bodies: &[RigidBody], [mut x, mut y]: [f64; 2], feet: f64) -> [f64; 2] {
    for body in bodies {
        let (mass, radius) = (body.kind.mass, body.kind.bounding_radius);
        if !body.is_present || mass < 8.0 || body.place.y - radius > feet + 1.2 || body.place.y + radius < feet {
            continue;
        }
        let (dx, dy) = (x - body.place.x, y + body.place.z);
        let reach = 0.3 + js::min(0.36, radius * 0.55);
        let distance_sq = dx * dx + dy * dy;
        if distance_sq < reach * reach && distance_sq > 0.000001 {
            let distance = distance_sq.sqrt();
            let push = ((reach - distance) * if mass > 15.0 { 0.55 } else { 0.3 }) / distance;
            x += dx * push;
            y += dy * push;
        }
    }
    [x, y]
}
