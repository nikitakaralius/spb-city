//! Как едет сам кортеж: держит строй и разгоняет заторы.

use shared::js::{cos, max, sin};
use shared::math::length2;

use super::SPEED;
use crate::traffic::cars::{CarTraffic, SirenYield, TrafficCar, Viewer};

pub(super) fn is_behind(viewer: &Viewer, car: &TrafficCar) -> bool {
    (car.x - viewer.x) * sin(viewer.yaw) + (car.y - viewer.y) * cos(viewer.yaw) < 0.0
}

/// Скорости машин с головы: передняя притормаживает, если отстали задние, отставшая прибавляет.
pub fn keep_spacing(places: &[[f64; 2]]) -> Vec<f64> {
    let mut speeds = vec![0.0; places.len()];
    let mut recent_gap = 0.0;
    for i in (0..places.len()).rev() {
        let gap = if i > 0 { length2(places[i][0] - places[i - 1][0], places[i][1] - places[i - 1][1]) } else { 0.0 };
        speeds[i] = SPEED
            * if recent_gap > 27.0 {
                max(0.15, 1.0 - (recent_gap - 27.0) / 38.0)
            } else if gap > 24.0 {
                1.25
            } else {
                1.0
            };
        recent_gap = max(gap, recent_gap * 0.8);
    }
    speeds
}

impl CarTraffic {
    pub(super) fn space_convoy(&mut self, convoy: &[u32]) {
        let places: Vec<[f64; 2]> = convoy.iter().filter_map(|id| self.car(*id)).map(|car| [car.x, car.y]).collect();
        for (id, speed) in convoy.iter().zip(keep_spacing(&places)) {
            if let Some(role) = self.car_mut(*id).and_then(|car| car.convoy.as_mut()) {
                role.speed = speed;
            }
        }
    }

    /// Вся цепочка стоящих друг за другом машин обязана ехать.
    fn push_jam_forward(&mut self, blocker: u32) {
        let mut current = Some(blocker);
        for _ in 0..14 {
            let Some(id) = current else { break };
            let Some(car) = self.car_or_departed(id).filter(|car| !car.is_in_motorcade()) else { break };
            let ahead = car.blocker.and_then(|body| body.car_id()).filter(|_| car.speed < 1.0);
            let is_head_on = ahead
                .and_then(|id| self.car_or_departed(id))
                .is_some_and(|ahead| !ahead.is_in_motorcade() && cos(ahead.yaw - car.yaw) < -0.5);
            if let Some(car) = self.car_mut(id) {
                car.is_jammed = true;
                car.siren_yield = Some(SirenYield { elapsed: 0.0, drives_on: true });
                if is_head_on {
                    car.target_shift = max(car.target_shift, 0.6);
                }
            }
            current = ahead;
        }
    }

    /// Освобождает застрявшие машины кортежа, а безнадёжные помехи убирает, пока игрок не видит.
    pub(super) fn clear_jams(&mut self, convoy: &[u32], dt: f64, viewer: &Viewer) {
        for &id in convoy {
            let Some(car) = self.car_mut(id) else { continue };
            let is_stuck = car.speed < 0.8;
            let blocker = car.blocker.and_then(|body| body.car_id());
            let Some(role) = &mut car.convoy else { continue };
            role.stuck_time = if is_stuck { role.stuck_time + dt } else { 0.0 };
            let stuck_time = role.stuck_time;
            let Some(blocker) = blocker.and_then(|id| self.car_or_departed(id)).filter(|car| !car.is_in_motorcade()) else { continue };
            let blocker_id = blocker.id;
            let sight = if is_behind(viewer, blocker) { 40.0 } else { 170.0 };
            let is_out_of_sight = length2(blocker.x - viewer.x, blocker.y - viewer.y) > sight;
            if stuck_time > 1.0 {
                self.push_jam_forward(blocker_id);
                if stuck_time > 5.0 && is_out_of_sight {
                    self.remove_by_id(blocker_id);
                }
            }
        }
    }
}
