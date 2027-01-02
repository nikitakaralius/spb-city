use super::scalar::clamp;
use crate::js;

/// Сильнее люди не разгоняются: остальное это удары о стену и переносы.
const STRONGEST: f64 = 32.0;
/// Длиннее этого шага пружина на редких кадрах раскачивалась бы.
const TICK: f64 = 1.0 / 120.0;

#[derive(Clone, Copy, Debug)]
pub struct Spring {
    pub frequency: f64,
    pub damping: f64,
}

#[derive(Clone, Copy, Debug, Default)]
struct Axis {
    value: f64,
    speed: f64,
}

/// Что чувствует груз на пружине, пока тело разгоняется: ускорение вперёд и вправо от взгляда, м/с².
#[derive(Clone, Debug)]
pub struct Inertia {
    spring: Spring,
    axes: [Axis; 2],
    previous: Option<[f64; 2]>,
}

impl Inertia {
    pub fn new(spring: Spring) -> Self {
        Self { spring, axes: Default::default(), previous: None }
    }

    /// Без скорости пружина успокаивается: пешком игрок сейчас не идёт.
    pub fn step(&mut self, dt: f64, velocity: Option<[f64; 2]>, yaw: f64) {
        if dt <= 0.0 {
            return;
        }
        let [ax, ay] = match (self.previous, velocity) {
            (Some(previous), Some(velocity)) => [(velocity[0] - previous[0]) / dt, (velocity[1] - previous[1]) / dt],
            _ => [0.0, 0.0],
        };
        self.previous = velocity;
        let (s, c) = (js::sin(yaw), js::cos(yaw));
        let felt = [ax * s + ay * c, ax * c - ay * s].map(|value| clamp(value, -STRONGEST, STRONGEST));
        let ticks = (dt / TICK).ceil();
        let tick = dt / ticks;
        let Spring { frequency, damping } = self.spring;
        for (axis, felt) in self.axes.iter_mut().zip(felt) {
            for _ in 0..ticks as u32 {
                axis.speed += (js::pow(frequency, 2.0) * (felt - axis.value) - 2.0 * damping * frequency * axis.speed) * tick;
                axis.value += axis.speed * tick;
            }
        }
    }

    pub fn ahead(&self) -> f64 {
        self.axes[0].value
    }

    pub fn aside(&self) -> f64 {
        self.axes[1].value
    }
}
