//! Оружие на пружине за взглядом: в повороте кренится, при остановке чуть проскакивает и возвращается.

use shared::js;
use shared::math::wrap_angle;

use super::projection::Placing;

const FREQUENCY: f64 = 9.5;
const DAMPING: f64 = 0.5;
const TICK: f64 = 1.0 / 120.0;
/// Быстрее взгляд не тянет оружие за собой, рад/с.
const FASTEST: f64 = 5.0;
/// Радианы на каждый рад/с поворота.
const ROLL_LAG: f64 = 0.036;
const YAW_LAG: f64 = 0.008;
/// Вправо повернул, вправо и завалил, как мотоцикл в повороте.
const INTO_TURN: f64 = -1.0;

#[derive(Clone, Debug, Default)]
pub struct Swing {
    value: f64,
    speed: f64,
    previous: Option<f64>,
}

impl Swing {
    pub fn step(&mut self, dt: f64, yaw: f64, weight: f64) {
        if dt <= 0.0 {
            return;
        }
        let rate = js::clamp(wrap_angle(yaw - self.previous.unwrap_or(yaw)) / dt, -FASTEST, FASTEST);
        self.previous = Some(yaw);
        let frequency = FREQUENCY / weight.sqrt();
        let ticks = (dt / TICK).ceil();
        let tick = dt / ticks;
        for _ in 0..ticks as u32 {
            self.speed += (js::pow(frequency, 2.0) * (rate - self.value) - 2.0 * DAMPING * frequency * self.speed) * tick;
            self.value += self.speed * tick;
        }
    }

    /// У глаза оружие не кренится, иначе сбился бы прицел.
    pub fn place(&self, mut held: Placing, aim: f64) -> Placing {
        let lean = self.value * (1.0 - aim);
        held.turn.y += lean * YAW_LAG;
        held.turn.z += INTO_TURN * lean * ROLL_LAG;
        held
    }
}
