use shared::js::{cos, min, sin};

use crate::people::crowd::person::{Person, Route};
use crate::people::sidewalks::SidewalkPoint;
use crate::people::street::{StreetCar, StreetWorld};

/// Место относительно машины: вдоль и поперёк.
fn beside(car: &StreetCar, x: f64, y: f64) -> ([f64; 2], [f64; 2]) {
    let (car_sin, car_cos) = (sin(car.yaw), cos(car.yaw));
    let (dx, dy) = (x - car.x, y - car.y);
    ([car_sin, car_cos], [dx * car_sin + dy * car_cos, dx * car_cos - dy * car_sin])
}

fn side_of(value: f64) -> f64 {
    if value < 0.0 { -1.0 } else { 1.0 }
}

/// На сколько сместить цель, чтобы обойти стоящую на пути машину.
pub fn shift_around_cars(route: &mut Route, target: [f64; 2], point: &SidewalkPoint, cars: &[StreetCar]) -> Option<[f64; 2]> {
    for car in cars {
        let (dx, dy) = (target[0] - car.x, target[1] - car.y);
        if car.speed > 1.5 || dx * dx + dy * dy > 90.0 {
            continue;
        }
        let ([car_sin, car_cos], [along, across]) = beside(car, target[0], target[1]);
        let (length, width) = (car.half_length + 0.7, car.half_width + 0.7);
        let is_parallel = (point.direction[0] * car_sin + point.direction[1] * car_cos).abs() > 0.7;
        let (reach_across, reach_along) = if is_parallel { (width, length + 1.0) } else { (3.2, length + 0.0) };
        if across.abs() >= reach_across || along.abs() >= reach_along {
            continue;
        }
        if route.detour_car != Some(car.number) {
            route.detour_car = Some(car.number);
            route.car_detour_side = side_of(if is_parallel { across } else { along });
        }
        return Some(if is_parallel {
            let push = route.car_detour_side * width - across;
            [car_cos * push, -car_sin * push]
        } else {
            let push = route.car_detour_side * length - along;
            [car_sin * push, car_cos * push]
        });
    }
    None
}

/// Сдвигает пешехода с машины и ведёт вдоль её борта.
fn push_off_car(person: &mut Person, route: &mut Route, car: &StreetCar, world: &dyn StreetWorld, is_walking: bool, dt: f64) {
    let ([car_sin, car_cos], [along, across]) = beside(car, person.x, person.y);
    let (half_length, half_width) = (car.half_length + 0.3, car.half_width + 0.3);
    let side_overlap = half_width - across.abs();
    let ahead = if car.speed > 0.3 { car.speed * 1.1 + 0.4 } else { 0.0 };
    if side_overlap <= 0.0 || along < -half_length || along > half_length + ahead {
        return;
    }
    let end_overlap = half_length - along.abs();
    let is_side_push = car.speed > 0.3 || side_overlap <= end_overlap;
    let push = min(if is_side_push { side_overlap } else { end_overlap }, dt * 3.5);
    let slide = if car.speed < 0.5 && is_walking { dt * 1.5 } else { 0.0 };
    if slide != 0.0 && (route.slide_car != Some(car.number) || route.is_side_push != is_side_push) {
        route.slide_car = Some(car.number);
        route.is_side_push = is_side_push;
        let turn = person.heading() - car.yaw;
        let facing = if is_side_push { cos(turn) } else { sin(turn) };
        let place = if is_side_push { along } else { across };
        route.slide_direction = Some(side_of(if facing.abs() > 0.3 { facing } else { place }));
    }
    let slide_direction = *route.slide_direction.get_or_insert(1.0);
    let [move_x, move_y] = if is_side_push {
        let push = push * side_of(across);
        [car_cos * push + car_sin * slide_direction * slide, -car_sin * push + car_cos * slide_direction * slide]
    } else {
        let push = push * side_of(along);
        [car_sin * push + car_cos * slide_direction * slide, car_cos * push - car_sin * slide_direction * slide]
    };
    let (x, y) = (person.x + move_x, person.y + move_y);
    if !world.is_inside_building(x, y) && (!world.is_water(x, y) || route.is_bridge) {
        (person.x, person.y) = (x, y);
    }
}

pub fn push_off_cars(person: &mut Person, route: &mut Route, world: &dyn StreetWorld, is_walking: bool, dt: f64) {
    for car in world.cars() {
        let (dx, dy) = (person.x - car.x, person.y - car.y);
        if dx * dx + dy * dy <= 220.0 {
            push_off_car(person, route, car, world, is_walking, dt);
        }
    }
}

/// Машина едет к месту, куда пешеход собирается выйти.
pub fn is_car_coming(cars: &[StreetCar], x: f64, y: f64) -> bool {
    cars.iter().filter(|car| car.speed >= 0.8).any(|car| {
        let (_, [along, across]) = beside(car, x, y);
        let brake = if car.is_in_convoy { 6.0 } else { 2.2 };
        along > -3.0 && along < 7.0 + car.speed * brake && across.abs() < 5.5
    })
}
