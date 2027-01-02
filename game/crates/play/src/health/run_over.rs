use indexmap::IndexMap;
use shared::js::{exp, hypot};
use shared::motion::PlayerMode;

use super::car_contact::PassingCar;
use super::life::{RUN_OVER, damage};
use super::{HealthTown, PlayerBody};

const CAR_FORGET: f64 = 1.0;
const CARRY: f64 = 0.8;
const BRAKING: f64 = 4.0;
const SLOWEST: f64 = 0.3;

/// Наезд: каждая машина ранит один раз за касание и отбрасывает пешехода.
#[derive(Clone, Debug, Default)]
pub(super) struct RunOver {
    /// Машины, которые уже задели, и сколько секунд их ещё помнить.
    met: IndexMap<u64, f64>,
    pushed: [f64; 2],
}

impl RunOver {
    pub fn forget(&mut self, dt: f64) {
        self.met.retain(|_, left| {
            let is_kept = *left > dt;
            *left -= dt;
            is_kept
        });
    }

    /// Насколько ранит новая машина. Уже задевшая больше не ранит.
    pub fn strength(&self, car: &PassingCar) -> Option<f64> {
        (!self.met.contains_key(&car.id)).then(|| damage(hypot(&car.velocity), RUN_OVER))
    }

    pub fn meet(&mut self, car: &PassingCar) {
        if self.met.insert(car.id, CAR_FORGET).is_none() {
            self.pushed = car.velocity.map(|speed| speed * CARRY);
        }
    }

    pub fn slide(&mut self, player: &mut PlayerBody, town: &dyn HealthTown, dt: f64) {
        if hypot(&self.pushed) < SLOWEST {
            return;
        }
        let [x, y] = [player.x + self.pushed[0] * dt, player.y + self.pushed[1] * dt];
        if player.mode == PlayerMode::Walk && !town.is_inside_building(x, y) && town.has_ground(x, y) {
            (player.x, player.y) = (x, y);
        } else {
            self.pushed = [0.0, 0.0];
        }
        self.pushed = self.pushed.map(|speed| speed * exp(-dt * BRAKING));
    }
}
