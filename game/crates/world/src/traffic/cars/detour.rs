//! Объезд стоящей впереди помехи внутри своей полосы, без выезда на встречную.

use shared::js::{cos, max, min, sin};

use super::bodies::{Body, BodyOwner};
use super::driver::Scene;
use super::{Others, TrafficCar};
use crate::traffic::lanes::lane_offset;
use crate::traffic::streets::PathPoint;

/// Стоит ли помеха надолго: это припаркованная машина или автобус на остановке.
fn is_parked(body: &Body, others: &Others<'_>) -> bool {
    match body.owner {
        BodyOwner::Standing => true,
        BodyOwner::Car(id) => others.get(id).is_some_and(|car| car.dwell_time > 0.0),
        _ => false,
    }
}

/// Следит за начатым объездом и возвращает машину в полосу, когда помеха позади.
fn continue_detour(scene: &Scene<'_>, car: &mut TrafficCar, others: &Others<'_>, obstacle: &Body) {
    let (dx, dy) = (obstacle.x - car.x, obstacle.y - car.y);
    let ahead = dx * sin(car.yaw) + dy * cos(car.yaw);
    let speed = obstacle.car_id().and_then(|id| others.get(id)).map_or(obstacle.speed, |other| other.speed);
    let is_still = is_parked(obstacle, others) || speed < 0.4;
    let reach = obstacle.half_length + car.half_length;
    let mut is_over = car.siren_yield.is_some()
        || scene.streets.path(car.path).is_connector()
        || ahead < -(reach + 0.6)
        || (!is_still && ahead > reach + 1.0);
    if !is_over {
        car.detour_time += 0.07;
        is_over = car.detour_time > 25.0 && car.speed < 0.3;
    }
    if is_over {
        car.detour = None;
        if car.siren_yield.is_none_or(|siren| siren.drives_on) {
            car.target_shift = 0.0;
        }
    }
}

/// Свободно ли место, куда машина сместится: нет ни попутных, ни трамвая.
fn is_clear(scene: &Scene<'_>, car: &TrafficCar, others: &Others<'_>, obstacle: &Body, sample: PathPoint, ahead: f64, shift: f64) -> bool {
    let relative = |x: f64, y: f64| {
        let (dx, dy) = (x - car.x, y - car.y);
        (dx * sample.dx + dy * sample.dy, dx * sample.dy - dy * sample.dx)
    };
    let blocks = |other: &TrafficCar| {
        let (along, side) = relative(other.x, other.y);
        let is_oncoming = sin(other.yaw) * sample.dx + cos(other.yaw) * sample.dy < -0.3;
        !obstacle.is_car(other.id)
            && !is_oncoming
            && side < -0.9
            && side > shift - other.half_width - car.half_width - 0.3
            && along > -12.0 - max(0.0, other.speed - car.speed) * 3.0
            && along < ahead + obstacle.half_length + car.half_length + 4.0
    };
    let sections = || scene.trams.iter().filter_map(|tram| tram.place).flat_map(|place| place.sections);
    !others.iter().any(blocks)
        && !sections().any(|section| {
            let (along, side) = relative(section.x, section.y);
            along > -30.0 && along < ahead + 45.0 && side < 0.0 && side > shift - 2.4
        })
}

/// Начинает объезд, если помеха впереди стоит надолго и места хватает.
pub(super) fn plan_detour(scene: &Scene<'_>, car: &mut TrafficCar, others: &Others<'_>) {
    if let Some(obstacle) = car.detour {
        let obstacle = others.current(&obstacle);
        continue_detour(scene, car, others, &obstacle);
        return;
    }
    let Some(obstacle) = car.blocker else { return };
    let path = scene.streets.path(car.path);
    if car.siren_yield.is_some()
        || car.bus_stop.is_some()
        || path.is_connector()
        || path.lane < 0
        || obstacle.speed > 0.15
        || !is_parked(&obstacle, others)
    {
        return;
    }
    let (dx, dy) = (obstacle.x - car.x, obstacle.y - car.y);
    let ahead = dx * sin(car.yaw) + dy * cos(car.yaw);
    let past_obstacle = ahead + obstacle.half_length + car.half_length;
    if ahead < 0.0
        || ahead > 45.0
        || path.length - car.at < past_obstacle + 5.0
        || car.next_junction.as_ref().is_some_and(|junction| junction.line < past_obstacle + 3.0)
    {
        return;
    }
    let sample = car.point_ahead(scene.streets, ahead);
    let side = (obstacle.x - sample.x) * sample.dy - (obstacle.y - sample.y) * sample.dx;
    let shift = side - obstacle.radius - car.half_width - 0.35;
    let road = scene.streets.graph.road(car.road);
    let room = min(2.0, road.width / if road.lane_count == 0 { 1.0 } else { f64::from(road.lane_count) } / 2.0);
    if shift > -0.25 || -shift + car.half_width + 0.15 > room {
        return;
    }
    let direction = scene.streets.graph.arc(path.arc).direction;
    let own_offset = -lane_offset(road, direction, f64::from(path.lane)) * f64::from(direction);
    let left_edge = if road.is_one_way { -road.width / 2.0 + 0.4 } else { 0.0 };
    let crosses_center = own_offset + shift - car.half_width < left_edge;
    if !crosses_center && is_clear(scene, car, others, &obstacle, sample, ahead, shift) {
        car.detour = Some(obstacle);
        car.detour_time = 0.0;
        car.target_shift = shift;
    }
}
