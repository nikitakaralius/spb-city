//! Обзор водителя: что мешает на маршруте и как из-за этого тормозить.

use shared::js::{atan2, clamp, cos, max, min, sin};

use super::bodies::Body;
use super::driver::{NO_LIMIT, Pace, Scene};
use super::flow::{follow_acceleration, merge_acceleration};
use super::walkers::{Walker, WalkerKind};
use super::{Others, TrafficCar, Waiting};
use crate::traffic::streets::{CarPath, PathId};

/// Ускорение, при котором машина держит дистанцию до едущего впереди.
fn keep_distance(car: &TrafficCar, pace: &Pace, gap: f64, leader_speed: f64, min_gap: f64, headway: f64) -> f64 {
    let desired = min_gap + max(0.0, car.speed * headway + (car.speed * (car.speed - leader_speed)) / 5.2);
    let closeness = desired / max(0.35, gap);
    min(pace.free, pace.strongest * (1.0 - closeness * closeness))
}

/// Ускорение для остановки через `distance` метров.
pub(super) fn stop_acceleration(car: &TrafficCar, pace: &Pace, distance: f64, min_gap: f64) -> f64 {
    if distance >= 48.0 {
        NO_LIMIT
    } else if distance < 0.25 {
        -5.0
    } else {
        keep_distance(car, pace, distance, 0.0, min_gap, 0.35)
    }
}

/// Машина на своём маршруте вместе с поворотом, который ей предстоит.
struct View<'a> {
    scene: &'a Scene<'a>,
    others: &'a Others<'a>,
    pace: &'a Pace,
    current: &'a CarPath,
    /// Поворот, на котором машина уже едет или который следующий.
    connector: Option<(PathId, &'a CarPath)>,
}

impl View<'_> {
    /// Обе машины сворачивают на одну полосу, и другая уже ближе к ней.
    fn is_merging_ahead(&self, car: &TrafficCar, body: &Body) -> bool {
        let Some(other) = body.car_id().and_then(|id| self.others.get(id)) else { return false };
        let Some((own_id, own)) = self.connector else { return false };
        let other_path = self.scene.streets.path(other.path);
        let is_turning = other_path.is_connector();
        let Some(id) = (if is_turning { Some(other.path) } else { other.following_path() }) else { return false };
        let connector = self.scene.streets.path(id);
        let to_end = connector.length - if is_turning { other.at } else { other.at - other_path.length };
        let own_to_end = own.length - if own_id == car.path { car.at } else { car.at - self.current.length };
        (is_turning || (body.speed > 2.0 && own.cluster.is_none()))
            && connector.is_connector()
            && id != own_id
            && connector.arc == own.arc
            && connector.lane == own.lane
            && to_end < own_to_end + if other.id < car.id { 2.0 } else { -2.0 }
            && cos(body.yaw - car.yaw) > 0.5
    }

    /// Двое стоят и ждут друг друга: кого-то из них надо перестать замечать.
    fn is_mutual_wait(&self, car: &TrafficCar, body: &Body, [dx, dy]: [f64; 2], [hx, hy]: [f64; 2]) -> bool {
        let Some(other) = body.car_id().and_then(|id| self.others.get(id)) else { return false };
        if car.stopped_time <= 2.0 || !other.blocker.is_some_and(|blocker| blocker.is_car(car.id)) || other.stopped_time <= 2.0 {
            return false;
        }
        if cos(body.yaw - car.yaw) < -0.5 {
            car.stopped_time > 5.0 && car.id < other.id && (dx * hy - dy * hx).abs() > 1.5
        } else {
            car.waiting != Waiting::Red && dx * hx + dy * hy < 0.0
        }
    }

    /// Тела рядом с машиной, которые могут помешать.
    fn bodies_near(&self, car: &TrafficCar) -> Vec<&Body> {
        let range = self.pace.range;
        let range_squared = (range + 9.0) * (range + 9.0);
        let heading = [sin(car.yaw), cos(car.yaw)];
        let turns_sharply = self.current.turn().abs() > 1.0 || self.connector.is_some_and(|(_, path)| path.turn().abs() > 1.0);
        let min_ahead = if turns_sharply { -99.0 } else { -car.half_length - 1.5 };
        let blocks = |body: &&Body| {
            let (dx, dy) = (body.x - car.x, body.y - car.y);
            !body.is_car(car.id)
                && (body.z - car.z).abs() <= 2.4
                && dx * dx + dy * dy < range_squared + if body.half_length > 3.0 { 60.0 } else { 0.0 }
                && dx * heading[0] + dy * heading[1] > min_ahead - body.half_length
                && !self.is_mutual_wait(car, body, [dx, dy], heading)
        };
        self.scene.index.near(car.x, car.y, range + 12.0).filter(blocks).collect()
    }

    fn walkers_near(&self, car: &TrafficCar) -> Vec<&Walker> {
        let range = self.pace.range;
        let range_squared = (range + 9.0) * (range + 9.0);
        let is_near = |walker: &&Walker, limit: f64| {
            let (dx, dy) = (walker.x - car.x, walker.y - car.y);
            dx * dx + dy * dy < limit && (walker.z - car.z).abs() < 2.0
        };
        let crowd = self.scene.crowd;
        let mut walkers: Vec<_> = crowd.walkers.iter().filter(|walker| is_near(walker, range_squared)).collect();
        if self.current.is_connector() || self.current.length - car.at < range {
            walkers.extend(crowd.bystanders.iter().filter(|walker| is_near(walker, 190.0)));
        }
        walkers
    }

    /// Расстояние до пешехода, если он сейчас или вот-вот окажется на пути.
    fn walker_gap(&self, car: &mut TrafficCar, walker: &Walker, reach: f64, [x, y]: [f64; 2]) -> Option<f64> {
        let times: &[f64] = if walker.kind == WalkerKind::Crossing { &[1.5, 0.8, 0.0] } else { &[0.0] };
        let radius = car.half_width + if walker.kind == WalkerKind::Bystander { 0.25 } else { 0.85 };
        let is_in_the_way = times.iter().any(|time| {
            let (dx, dy) = (walker.x + walker.velocity[0] * time - x, walker.y + walker.velocity[1] * time - y);
            dx * dx + dy * dy < radius * radius
        });
        if !is_in_the_way {
            return None;
        }
        if walker.kind == WalkerKind::Waiting {
            let is_too_late = car.speed * car.speed > 6.4 * (reach - car.half_length - 1.6) + 1.0;
            if self.pace.is_motorcade || is_too_late {
                return None;
            }
            car.yielded_walker_at = self.scene.sim_time;
        }
        Some(reach - car.half_length - 0.6)
    }
}

/// Проходит маршрут вперёд шагами и отвечает ускорением с учётом помех, запоминая, кто впереди.
pub(super) fn obstacle_acceleration(scene: &Scene<'_>, car: &mut TrafficCar, others: &Others<'_>, mut accel: f64, pace: &Pace) -> f64 {
    let streets = scene.streets;
    let is_motorcade = pace.is_motorcade;
    let current = streets.path(car.path);
    let connector = if current.is_connector() { Some(car.path) } else { car.following_path() };
    let view = View { scene, others, pace, current, connector: connector.map(|id| (id, streets.path(id))) };
    let mut bodies = view.bodies_near(car);
    let walkers = view.walkers_near(car);
    if !is_motorcade && !bodies.is_empty() {
        accel = merge_acceleration(streets, car, others, connector, &bodies, accel);
    }
    car.is_walker_ahead = false;
    if bodies.is_empty() && walkers.is_empty() {
        return accel;
    }
    let mut walker_gap = f64::INFINITY;
    let start = car.half_length * 0.75;
    let mut reach = start;
    while reach < pace.range + car.half_length {
        let along = car.route_distance + reach;
        let sample = car.point_ahead(streets, reach);
        let mut shift = car.lane_change.map_or(car.side_shift, |change| change.shift_at(along));
        if car.detour.is_some() && car.speed > 0.3 {
            shift += clamp(car.target_shift - car.side_shift, -0.17 * (reach - start), 0.17 * (reach - start));
        }
        if let Some(stop) = &car.bus_stop {
            shift += stop.shift_at(along);
        }
        let (x, y) = (sample.x + sample.dy * shift, sample.y - sample.dx * shift);
        for i in (0..bodies.len()).rev() {
            let body = bodies[i];
            let broad = body.half_length + car.half_width + body.radius + 1.1;
            if (body.x - x).abs() > broad || (body.y - y).abs() > broad {
                continue;
            }
            let is_merging = !is_motorcade && view.is_merging_ahead(car, body);
            let margin = if is_motorcade {
                -0.04
            } else if is_merging {
                1.1
            } else {
                0.16 + 0.5 * sin(body.yaw - car.yaw).abs()
            };
            let clearance = car.half_width + body.radius + margin;
            if (body.x - x).abs() > body.half_length + clearance || (body.y - y).abs() > body.half_length + clearance {
                continue;
            }
            let heading_cos = cos(body.yaw - atan2(sample.dx, sample.dy));
            for circle in body.circles() {
                let (dx, dy) = (circle[0] - x, circle[1] - y);
                if dx * dx + dy * dy >= clearance * clearance {
                    continue;
                }
                let ahead = dx * sample.dx + dy * sample.dy;
                let is_beside = reach < car.half_length + 0.5 && ahead < 0.3;
                let is_open_merge = view.connector.is_some_and(|(_, path)| path.cluster.is_none());
                if is_beside && is_merging && body.speed > 2.0 && is_open_merge {
                    accel = min(accel, (body.speed - 1.5 - car.speed) * 1.5);
                }
                let is_harmless_ghost =
                    body.is_ghost && (is_motorcade || heading_cos > 0.75 || reach - car.half_length < (car.speed * car.speed) / 12.0);
                if is_beside || is_harmless_ghost {
                    continue;
                }
                let gap = reach + max(0.0, ahead) - body.radius - car.half_length;
                let leader_speed = body.speed_along(sample.dx, sample.dy);
                let is_convoy_car = body.car_id().and_then(|id| others.get(id)).is_some_and(TrafficCar::is_in_motorcade);
                let is_oncoming =
                    !body.is_player() && !is_convoy_car && heading_cos < -0.3 && body.speed > 0.5 && gap > 12.0 && !is_motorcade;
                if !is_oncoming {
                    let limit = if is_motorcade {
                        keep_distance(car, pace, gap, leader_speed, if is_convoy_car { 4.5 } else { 1.9 }, 0.32)
                    } else {
                        follow_acceleration(car, pace.free, pace.strongest, gap, leader_speed, is_merging)
                    };
                    if limit < accel {
                        accel = limit;
                        car.blocker = Some(*body);
                    }
                }
                bodies.remove(i);
                break;
            }
        }
        for walker in &walkers {
            walker_gap = min(walker_gap, view.walker_gap(car, walker, reach, [x, y]).unwrap_or(f64::INFINITY));
        }
        if bodies.is_empty() && walkers.is_empty() {
            break;
        }
        reach += 1.2;
    }
    if walker_gap < f64::INFINITY {
        accel = min(accel, stop_acceleration(car, pace, walker_gap, 1.4));
        car.is_walker_ahead = true;
    }
    accel
}
