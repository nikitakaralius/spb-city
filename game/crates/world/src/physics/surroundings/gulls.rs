use std::f64::consts::PI;

use shared::js::{cos, max, sin};
use shared::random::Random;

const COUNT: usize = 12;
#[allow(clippy::approx_constant, reason = "полный оборот округлён так же, как в старой игре")]
const TURN: f64 = 6.283;
const ENOUGH_WATER: f64 = 0.12;
const FARTHEST: f64 = 200.0;

/// Чайка кружит вокруг своей точки.
#[derive(Clone, Copy, Debug)]
pub struct Gull {
    radius: f64,
    angle: f64,
    height: f64,
    turn_speed: f64,
    flap_phase: f64,
    /// Вокруг чего летает, пусто: её ещё нет в небе.
    center: Option<[f64; 2]>,
}

/// Двенадцать чаек у воды.
#[derive(Clone, Debug)]
pub struct Gulls([Gull; COUNT]);

impl Default for Gulls {
    fn default() -> Self {
        Self(std::array::from_fn(|i| Gull {
            radius: (14 + (i * 4) % 30) as f64,
            angle: i as f64 * 2.4,
            height: (11 + (i * 5) % 17) as f64,
            turn_speed: (0.25 + (i % 4) as f64 * 0.06) * if i % 2 == 1 { 1.0 } else { -1.0 },
            flap_phase: i as f64 / COUNT as f64,
            center: None,
        }))
    }
}

impl Gull {
    /// `iA` и `iB` модели: место от `origin`, курс, взмах. `now` в миллисекундах.
    fn instance(&self, [x, y]: [f64; 2], origin: [f64; 2], now: f64) -> [f32; 8] {
        let flap = 1.0 + 1.6 * sin(now / 110.0 + self.flap_phase * 30.0) * max(0.0, sin(now / 1700.0 + self.flap_phase * 9.0));
        [
            x + cos(self.angle) * self.radius - origin[0],
            self.height + sin(self.angle * 1.7) * 3.0,
            -(y + sin(self.angle) * self.radius - origin[1]),
            PI + self.angle - if self.turn_speed > 0.0 { 0.0 } else { PI },
            1.0,
            flap,
            1.0,
            self.flap_phase,
        ]
        .map(|value| value as f32)
    }
}

impl Gulls {
    /// Кружит чаек. Новых выпускает рядом с игроком, если вокруг хватает воды и не зима.
    pub fn step(&mut self, dt: f64, player: [f64; 2], water: f64, is_winter: bool, random: &mut dyn Random) {
        for gull in &mut self.0 {
            gull.angle += gull.turn_speed * dt;
            let is_near = |[x, y]: [f64; 2]| {
                let (dx, dy) = (x - player[0], y - player[1]);
                dx * dx + dy * dy <= FARTHEST * FARTHEST
            };
            if gull.center.is_some_and(is_near) {
                continue;
            }
            gull.center = (water >= ENOUGH_WATER && !is_winter).then(|| {
                let angle = random.unit() * TURN;
                let distance = 20.0 + random.unit() * 90.0;
                [player[0] + cos(angle) * distance, player[1] + sin(angle) * distance]
            });
        }
    }

    /// Летящие чайки для сетки: по восемь чисел, `iA` и `iB` подряд.
    pub fn instances(&self, origin: [f64; 2], now: f64) -> Vec<[f32; 8]> {
        self.0.iter().filter_map(|gull| gull.center.map(|center| gull.instance(center, origin, now))).collect()
    }
}
