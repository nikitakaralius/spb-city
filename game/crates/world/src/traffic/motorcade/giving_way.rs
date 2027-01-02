//! Как обычные машины уступают кортежу: прижимаются, а если некуда, уезжают вперёд.

use shared::js::{cos, max, min};
use shared::math::length2;
use shared::traffic::{ParkingSides, parking_sides};

use crate::traffic::cars::{CarTraffic, SirenYield, TrafficCar, Viewer, route_point};
use crate::traffic::lanes::lane_offset;
use crate::traffic::streets::{PathPoint, Streets};

/// Куда прижаться, чтобы пропустить.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PullOver {
    /// Смещение от полосы вправо.
    pub shift: f64,
    /// Хватит ли у обочины места.
    pub has_room: bool,
}

/// Насколько прижаться к обочине.
pub fn pull_over(streets: &Streets, car: &TrafficCar) -> PullOver {
    let path = streets.path(car.path);
    if path.is_connector() || path.lane < 0 {
        return PullOver { shift: 0.0, has_room: true };
    }
    let (road, arc) = (streets.graph.road(path.road), streets.graph.arc(path.arc));
    let direction = f64::from(arc.direction);
    let lane = f64::from(path.lane);
    let own_offset = lane_offset(road, arc.direction, lane) * direction;
    let side = if road.is_one_way && own_offset > 1.0 { -1.0 } else { 1.0 };
    let parking = parking_sides(road);
    let curb = if side * if road.is_one_way { -1.0 } else { -direction } > 0.0 { ParkingSides::Left } else { ParkingSides::Right };
    let edge_gap = if parking == ParkingSides::Both || parking == curb {
        2.1
    } else if side < 0.0 {
        0.5
    } else {
        0.12
    };
    let max_offset = road.width / 2.0 - edge_gap - car.half_width;
    let from_curb = if road.is_one_way && side < 0.0 { f64::from(arc.lane_count) - 1.0 - lane } else { lane };
    let target = max(own_offset.abs(), max_offset - from_curb * 2.28);
    PullOver { shift: (target - own_offset.abs()) * side, has_room: target - car.half_width > 1.15 }
}

pub(super) fn stop_giving_way(car: &mut TrafficCar) {
    car.siren_yield = None;
    car.target_shift = 0.0;
    car.is_jammed = false;
}

/// Голова кортежа, какой её видят остальные.
struct Leader {
    x: f64,
    y: f64,
    yaw: f64,
    blocker: Option<u32>,
}

fn give_way(streets: &Streets, car: &mut TrafficCar, leader: &Leader, stuck: f64, viewer: &Viewer) {
    let turns = streets.path(car.path).is_connector();
    let pull_over = pull_over(streets, car);
    if let Some(factor) = car.saved_speed_factor.take() {
        car.speed_factor = factor;
    }
    let is_by_player = length2(car.x - viewer.x, car.y - viewer.y) < if car.is_bus { 26.0 } else { 13.0 };
    let has_nowhere = !pull_over.has_room && cos(car.yaw - leader.yaw) > 0.5;
    let drives_on = turns || car.is_jammed || has_nowhere || is_by_player;
    car.siren_yield = Some(SirenYield { elapsed: 0.0, drives_on });
    if turns {
        return;
    }
    if drives_on && car.speed < 1.0 {
        car.is_jammed = true;
    }
    if !drives_on {
        let extra = if stuck > 5.0 && leader.blocker == Some(car.id) { 0.4 } else { 0.0 };
        car.target_shift = pull_over.shift + extra;
    }
}

impl CarTraffic {
    /// Точки пути вокруг кортежа и впереди него.
    fn convoy_corridor(&self, convoy: &[u32]) -> Vec<PathPoint> {
        let cars: Vec<&TrafficCar> = convoy.iter().filter_map(|id| self.car(*id)).collect();
        let mut corridor = vec![];
        for (place, car) in cars.iter().enumerate() {
            let max_reach = place.checked_sub(1).map_or(130.0, |previous| {
                let ahead = cars[previous];
                max(22.0, min(130.0, length2(ahead.x - car.x, ahead.y - car.y)))
            });
            let mut reach = if place + 1 == cars.len() { -10.0 } else { 0.0 };
            while reach < max_reach {
                corridor.push(route_point(&self.streets, &car.route, max(0.0, car.route_distance + reach)));
                reach += 3.0;
            }
        }
        corridor
    }

    pub(super) fn give_way_to_convoy(&mut self, convoy: &[u32], stuck: f64, dt: f64, viewer: &Viewer) {
        let Some(leader) = self.car(convoy[0]) else { return };
        let blocker = leader.blocker.and_then(|body| body.car_id());
        let leader = Leader { x: leader.x, y: leader.y, yaw: leader.yaw, blocker };
        let corridor = self.convoy_corridor(convoy);
        let (streets, cars) = self.streets_and_cars();
        for car in cars.iter_mut().filter(|car| !car.is_in_motorcade()) {
            let margin = streets.graph.road(car.road).width / 2.0 + 3.0;
            let is_near = (car.x - leader.x).abs() < 190.0 && (car.y - leader.y).abs() < 190.0;
            let touches = |point: &PathPoint| {
                let (dx, dy) = (point.x - car.x, point.y - car.y);
                dx.abs() < margin && dy.abs() < margin && (point.height - car.z).abs() < 2.5 && length2(dx, dy) < margin
            };
            if is_near && corridor.iter().any(touches) {
                give_way(streets, car, &leader, stuck, viewer);
            } else if let Some(siren) = &mut car.siren_yield {
                siren.elapsed += dt;
                if siren.elapsed > 1.2 + car.color_seed * 2.0 {
                    stop_giving_way(car);
                }
            }
        }
    }
}
