//! Вес оружия: при разгоне оно отстаёт от рук, при остановке уходит вперёд.

use shared::math::{Inertia, Spring};

use super::projection::Placing;

const SPRING: Spring = Spring { frequency: 11.0, damping: 0.5 };
/// Метры и радианы на каждый м/с² ускорения.
const ASIDE: f64 = 0.0007;
const BACK: f64 = 0.0009;
const DIP: f64 = 0.0004;
const ROLL: f64 = 0.0022;
const YAW: f64 = 0.0011;
const AIMED: f64 = 0.9;

#[derive(Clone, Debug)]
pub struct Heft(Inertia);

impl Default for Heft {
    fn default() -> Self {
        Self(Inertia::new(SPRING))
    }
}

impl Heft {
    /// `velocity` пустая, если скорость игрока неизвестна.
    pub fn step(&mut self, dt: f64, velocity: Option<[f64; 2]>, yaw: f64) {
        self.0.step(dt, velocity, yaw);
    }

    pub fn place(&self, mut held: Placing, aim: f64) -> Placing {
        let loose = 1.0 - AIMED * aim;
        let (ahead, aside) = (self.0.ahead() * loose, self.0.aside() * loose);
        held.shift.x -= aside * ASIDE;
        held.shift.y -= ahead.abs() * DIP;
        held.shift.z += ahead * BACK;
        held.turn.y += aside * YAW;
        held.turn.z += aside * ROLL;
        held
    }
}
