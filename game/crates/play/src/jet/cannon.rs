use shared::js::{hypot, max};
use shared::math::Vec3;

use crate::shots::{Hit, Trace};

pub const RANGE: f64 = 450.0;
/// Дальше этого от взрыва не больно.
pub const RADIUS: f64 = 10.0;
/// До поверхности цели луч не доводим, иначе её заслонит она сама.
pub const SKIN: f64 = 0.2;
/// Сидящих в машине не заслоняет её собственный кузов: от середины до угла 2,4 м.
pub const CAR_SHELL: f64 = 2.6;

const BURST: u32 = 24;
const PACE: f64 = 0.08;
const COOLING: f64 = 2.4;
const REST: f64 = 0.5;

pub fn damage_at(distance: f64) -> f64 {
    max(0.0, 115.0 * (1.0 - distance / RADIUS))
}

/// Пушка истребителя. Часы в секундах. Короткие очереди можно разделять паузой для охлаждения.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cannon {
    next: f64,
    count: u32,
    hot_until: f64,
}

impl Cannon {
    /// Насколько нагрелась, от 0 до 1.
    pub fn heat(&self, now: f64) -> f64 {
        if self.is_locked(now) {
            (self.hot_until - now) / COOLING
        } else if now > self.next + REST {
            0.0
        } else {
            f64::from(self.count) / f64::from(BURST)
        }
    }

    /// Перегрелась и не стреляет.
    pub fn is_locked(&self, now: f64) -> bool {
        now < self.hot_until
    }

    pub fn fire(&mut self, now: f64) -> bool {
        if now < self.next {
            return false;
        }
        if now > self.next + REST {
            self.count = 0;
        }
        self.next = max(now - 0.02, self.next) + PACE;
        self.count += 1;
        if self.count == BURST {
            self.next = now + COOLING;
            (self.hot_until, self.count) = (self.next, 0);
        }
        true
    }
}

/// Сколько здоровья взрыв в `center` отнимет у цели в `target`. Стена между ними защищает. `shell`: сколько у самой цели не считать стеной.
pub fn exposure(trace: impl FnOnce(Vec3, Vec3, Trace) -> Hit, center: Vec3, target: Vec3, shell: f64) -> f64 {
    let way = target - center;
    let distance = hypot(&way.to_array());
    if distance >= RADIUS {
        return 0.0;
    }
    let options = Trace { range: distance - shell, sees_people: false, ..Trace::default() };
    if distance > shell && trace(center, way.map(|value| value / distance), options).surface.is_some() {
        return 0.0;
    }
    damage_at(distance)
}
