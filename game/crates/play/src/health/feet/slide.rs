use shared::js::{cos, hypot, max, min, sin};

use super::Running;

const BOOST: f64 = 2.6;
const FASTEST: f64 = 15.5;
const CITY_FRICTION: f64 = 9.0;
const BATTLE_FRICTION: f64 = 6.0;
const ICE_FRICTION: f64 = 2.5;
const SLOWEST: f64 = 4.6;
const STEER: f64 = 0.9;
/// Сразу после подката второй толчка не даёт, иначе подкатами было бы быстрее, чем бегом.
const TIRED: f64 = 1.1;

pub const FAST_ENOUGH: f64 = 6.0;

fn turned(x: f64, y: f64, angle: f64) -> [f64; 2] {
    [x * cos(angle) + y * sin(angle), y * cos(angle) - x * sin(angle)]
}

/// Подкат: толчок вперёд, дальше трение.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Slide {
    friction: f64,
    rested: f64,
}

impl Slide {
    pub fn new(is_battle: bool) -> Self {
        Self { friction: if is_battle { BATTLE_FRICTION } else { CITY_FRICTION }, rested: TIRED }
    }

    pub fn rest(&mut self, dt: f64) {
        self.rested += dt;
    }

    /// Скорость в начале подката.
    pub fn start(&mut self, [vx, vy]: [f64; 2]) -> [f64; 2] {
        let speed = hypot(&[vx, vy]);
        let push = if self.rested >= TIRED { BOOST } else { 0.0 };
        let wanted = max(speed, min(FASTEST, speed + push));
        self.rested = 0.0;
        [vx / speed * wanted, vy / speed * wanted]
    }

    /// Скорость через `dt` или ничего, если подкат выдохся.
    pub fn glide(&mut self, body: &Running, dt: f64) -> Option<[f64; 2]> {
        self.rested = 0.0;
        let [vx, vy] = body.velocity;
        let speed = hypot(&[vx, vy]);
        let friction = if body.is_on_ice { ICE_FRICTION } else { self.friction };
        let slowed = if body.is_in_air { speed } else { speed - friction * dt };
        let turn = if body.is_in_air { 0.0 } else { body.side * STEER * dt };
        (slowed >= SLOWEST).then(|| turned(vx / speed * slowed, vy / speed * slowed, turn))
    }
}
