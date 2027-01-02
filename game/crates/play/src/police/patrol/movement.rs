use shared::js::{atan2, cos, hypot, max, min, sin};
use shared::math::wrap_angle;

use super::Cop;
use crate::police::field::is_standable;
use crate::police::world::PoliceWorld;

const TURNS: [f64; 6] = [0.0, 0.6, 1.2, -0.6, -1.2, 1.9];
const ELBOW: f64 = 0.35;
const APART: f64 = 1.6;

impl Cop {
    /// Шагает к цели, обходя преграду поворотами. Возвращает направление шага.
    pub(super) fn walk(&mut self, world: &dyn PoliceWorld, target: [f64; 2], pace: f64, dt: f64) -> f64 {
        let (dx, dy) = (target[0] - self.x, target[1] - self.y);
        let heading = atan2(dx, dy);
        let step = min(pace * dt, hypot(&[dx, dy]));
        let reach = step + ELBOW;
        for turn in TURNS {
            let way = heading + turn * self.side;
            let (s, c) = (sin(way), cos(way));
            if !is_standable(world, self.x + s * reach, self.y + c * reach, self.height) {
                continue;
            }
            let [x, y] = world.walk_past_cars(self.place(), [self.x + s * step, self.y + c * step]);
            let Some(height) = world.ground(x, y, Some(self.height + 1.0)) else { continue };
            if !is_standable(world, x, y, self.height) {
                continue;
            }
            let moved = hypot(&[x - self.x, y - self.y]);
            self.stuck = if moved < step * 0.4 { self.stuck + dt } else { max(0.0, self.stuck - dt) };
            (self.x, self.y) = (x, y);
            self.height += (height - self.height) * min(1.0, dt * 12.0);
            return way;
        }
        self.stuck += dt;
        heading
    }

    /// Идёт и поворачивается по ходу. Без цели стоит.
    pub(super) fn stride(&mut self, world: &dyn PoliceWorld, target: Option<[f64; 2]>, pace: f64, dt: f64) {
        if let Some(target) = target {
            self.yaw += wrap_angle(self.walk(world, target, pace, dt) - self.yaw) * min(1.0, dt * 8.0);
        }
        self.is_aiming = false;
        self.pace = if target.is_some() { pace } else { 0.0 };
    }

    pub(super) fn keep_apart<'a>(&mut self, world: &dyn PoliceWorld, others: impl Iterator<Item = &'a Self>, dt: f64) {
        for other in others.filter(|other| other.slot != self.slot).copied().collect::<Vec<_>>() {
            let (dx, dy) = (self.x - other.x, self.y - other.y);
            let gap = hypot(&[dx, dy]);
            if !(0.01..=APART).contains(&gap) {
                continue;
            }
            let (x, y) = (self.x + (dx / gap) * dt, self.y + (dy / gap) * dt);
            if is_standable(world, x, y, self.height) {
                (self.x, self.y) = (x, y);
            }
        }
    }
}
