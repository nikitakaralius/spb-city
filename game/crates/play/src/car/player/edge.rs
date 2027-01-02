use std::f64::consts::PI;

use shared::js::{cos, max, sign, sin};
use shared::math::{clamp, length2};
use world::physics::contacts::Hit;

use super::contact::Motion;
use super::fit::{CarSpot, is_drop_or_step, is_wheel_over_edge};
use super::{PlayerCar, SafeSpot};
use crate::car::obstacles::CarStreet;

const PROBES: usize = 12;
const PROBE_REACH: f64 = 2.3;
/// На сколько машину пробуют отодвинуть от обрыва.
const NUDGES: [f64; 4] = [0.05, 0.12, 0.25, 0.45];

impl PlayerCar {
    pub(super) fn spot(&self) -> CarSpot {
        let car = &self.state;
        CarSpot { x: car.x, y: car.y, heading: car.heading, ground: car.ground }
    }

    /// Куда от машины ровная земля. Пусто, если явной стороны нет.
    fn way_from_edge(&self, street: &CarStreet<'_>) -> Option<[f64; 2]> {
        let car = &self.state;
        let mut way = [0.0; 2];
        for probe in 0..PROBES {
            let angle = (probe as f64 * PI) / 6.0;
            let (s, c) = (sin(angle), cos(angle));
            let is_drop = is_drop_or_step(street, car.x + s * PROBE_REACH, car.y + c * PROBE_REACH, car.ground);
            let side = if is_drop { -1.0 } else { 1.0 };
            way[0] += s * side;
            way[1] += c * side;
        }
        let length = length2(way[0], way[1]);
        (length > 0.5).then(|| way.map(|part| part / length))
    }

    /// Сдвигает машину от обрыва туда, где земля ровная.
    fn slide_off_edge(&mut self, street: &CarStreet<'_>, motion: &mut Motion) -> bool {
        let Some([way_x, way_y]) = self.way_from_edge(street) else { return false };
        let (spot, profile) = (self.spot(), self.car.garage.profile);
        let moved = |nudge: f64| CarSpot { x: spot.x + way_x * nudge, y: spot.y + way_y * nudge, ..spot };
        let Some(free) = NUDGES.into_iter().map(moved).find(|&spot| !is_wheel_over_edge(street, profile, spot)) else {
            return false;
        };
        let car = &mut self.state;
        (car.x, car.y) = (free.x, free.y);
        motion.read_speed(car);
        let normal_speed = motion.velocity[0] * way_x + motion.velocity[1] * way_y;
        if normal_speed < 0.0 {
            motion.lose_normal_speed([way_x, way_y], normal_speed, 1.05);
            let cross = motion.sin * way_y - motion.cos * way_x;
            let dot = motion.sin * way_x + motion.cos * way_y;
            if dot.abs() < 0.97 {
                let way = if car.speed == 0.0 { 1.0 } else { sign(car.speed) };
                car.heading += clamp(-cross * way * 0.02, -0.03, 0.03);
            }
        }
        let (s, c) = (sin(car.heading), cos(car.heading));
        car.speed = motion.velocity[0] * s + motion.velocity[1] * c;
        car.side_speed = motion.velocity[0] * c - motion.velocity[1] * s;
        true
    }

    fn return_to_safe_spot(&mut self, motion: &mut Motion) {
        let SafeSpot { x, y, heading, ground } = self.memory.safe;
        let car = &mut self.state;
        (car.x, car.y, car.heading, car.ground) = (x, y, heading, ground);
        motion.impact = max(motion.impact, car.speed.abs());
        car.speed *= -0.15;
        car.side_speed = 0.0;
    }

    /// Не даёт колёсам сойти с обрыва.
    pub(super) fn keep_off_edges(&mut self, street: &CarStreet<'_>, motion: &mut Motion) {
        if is_wheel_over_edge(street, self.car.garage.profile, self.spot()) {
            if motion.hit == Hit::Nothing {
                motion.hit = Hit::Solid;
            }
            if !self.slide_off_edge(street, motion) {
                self.return_to_safe_spot(motion);
            }
        } else if motion.hit == Hit::Nothing {
            self.remember_safe_spot();
        }
    }

    pub(super) fn remember_safe_spot(&mut self) {
        let CarSpot { x, y, heading, ground } = self.spot();
        self.memory.safe = SafeSpot { x, y, heading, ground };
    }
}
