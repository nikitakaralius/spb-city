//! Бег и рывок: когда оружие опущено, как оно качается и чем бегущий платит.

mod pose;
mod shift_taps;

use shared::math::Vec3;
use shared::motion::{Follower, Run};

use super::names::WeaponName;
use super::projection::Placing;
use pose::Follow;

pub use pose::free_hand;
pub use shift_taps::{ShiftKey, ShiftTaps};

/// Просьбу бежать помнят столько миллисекунд.
const FRESH: f64 = 150.0;
const HOLD_OFF: f64 = 0.35;
const MOVING: f64 = 5.0;
const READY: f64 = 0.3;

#[derive(Clone, Debug)]
pub struct Sprint {
    speeds: Run,
    carry: Follower,
    raise: Follower,
    asked_at: f64,
    is_tactical: bool,
    pause: f64,
}

impl Sprint {
    pub fn new(speeds: Run) -> Self {
        Self { speeds, carry: Follower::default(), raise: Follower::default(), asked_at: f64::NEG_INFINITY, is_tactical: false, pause: 0.0 }
    }

    /// Бежать нельзя: выстрел, прицел, перезарядка.
    pub fn interrupt(&mut self, taps: &mut ShiftTaps) {
        taps.forget();
        self.pause = HOLD_OFF;
    }

    /// Игрок просит бежать в миг `now` (мс). Отвечает, бежит ли он.
    pub fn ask(&mut self, now: f64, wanted: bool, forward: f64, busy: bool, taps: &mut ShiftTaps) -> bool {
        if busy {
            self.interrupt(taps);
        }
        let running = wanted && self.pause <= 0.0;
        self.is_tactical = running && taps.doubled() && forward > 0.0;
        if running {
            self.asked_at = now;
        }
        running
    }

    pub fn step(&mut self, now: f64, dt: f64, speed: f64, is_reloading: bool) {
        self.pause = (self.pause - dt).max(0.0);
        let running = now - self.asked_at < FRESH && self.pause <= 0.0 && speed > MOVING && !is_reloading;
        self.carry.step(if running { 1.0 } else { 0.0 }, dt);
        self.raise.step(if running && self.is_tactical { 1.0 } else { 0.0 }, dt);
    }

    const fn follow(&self, carry: f64, raise: f64) -> Follow {
        Follow { carry, raise }
    }

    pub fn place(&self, name: WeaponName, hip: Placing, phase: f64) -> Placing {
        pose::place_gun(name, hip, phase, self.follow(self.carry(), self.raise()))
    }

    /// Качание взгляда.
    pub fn look(&self, phase: f64) -> Vec3 {
        pose::look_sway(phase, self.follow(self.carry(), self.raise()))
    }

    /// Доля от бега движка.
    pub const fn boost(&self) -> f64 {
        if self.is_tactical { self.speeds.dash } else { self.speeds.run }
    }

    /// Насколько оружие опущено для бега.
    pub fn carry(&self) -> f64 {
        self.carry.value()
    }

    /// Насколько оно поднято для рывка.
    pub fn raise(&self) -> f64 {
        self.raise.value()
    }

    /// Можно стрелять.
    pub fn is_ready(&self) -> bool {
        self.carry().max(self.raise()) < READY
    }
}
