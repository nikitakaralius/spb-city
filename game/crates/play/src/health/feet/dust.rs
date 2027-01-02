use render::particles::Puff;
use shared::js::{hypot, or};
use shared::math::Vec3;

use crate::health::PlayerBody;

const RATE: f64 = 60.0;

/// Пыль или снег из-под ног во время подката.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Dust {
    owed: f64,
}

impl Dust {
    pub fn raise(&mut self, player: &PlayerBody, [vx, vy]: [f64; 2], is_winter: bool, dt: f64) -> Option<Puff> {
        self.owed += dt * RATE;
        let count = self.owed.floor();
        if count == 0.0 {
            return None;
        }
        self.owed -= count;
        let speed = or(hypot(&[vx, vy]), 1.0);
        let place = Vec3::new(player.x + vx / speed * 0.7, player.ground + 0.06, -(player.y + vy / speed * 0.7));
        let velocity = Vec3::new(vx * 0.3, 0.7, -vy * 0.3);
        let (size, life, gravity, color, alpha) =
            if is_winter { (0.1, 0.6, 3.0, [0.86, 0.89, 0.95], 0.5) } else { (0.16, 0.7, 0.2, [0.42, 0.39, 0.34], 0.16) };
        Some(Puff { count: count as usize, place, velocity, spread: 0.9, size, life, gravity, color, alpha })
    }
}
