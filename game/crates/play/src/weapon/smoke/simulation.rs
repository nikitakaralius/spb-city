use shared::js::{self, cos, sin};
use shared::math::Vec3;
use shared::random::Random;

use crate::weapon::catalog::{self, v};

pub const WISP_LIFE: f64 = 2.0;
const WISP_STEP: f64 = 1.0 / 50.0;
const COOLING: f64 = 0.4;
const COLD: f64 = 0.03;
const MAX_PUFFS: usize = 60;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drifting {
    pub at: Vec3,
    pub speed: Vec3,
    pub age: f64,
}

/// Клуб дыма.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Puff {
    pub drifting: Drifting,
    pub life: f64,
    pub size: f64,
    pub seed: f64,
}

/// Звено струйки из ствола.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wisp {
    pub drifting: Drifting,
    pub strength: f64,
    /// Номер струйки.
    pub trail: u32,
    /// Когда родилось.
    pub mark: f64,
}

struct Air {
    drag: f64,
    rise: f64,
    sway: f64,
}

fn swirl(Vec3 { x, y, z }: Vec3, time: f64) -> Vec3 {
    v(
        sin(y * 9.0 + time * 1.7) + 0.6 * sin(y * 21.0 - time * 2.3 + z * 5.0),
        0.0,
        cos(y * 8.0 - time * 1.3) + 0.6 * sin(y * 19.0 + time * 1.9 + x * 5.0),
    )
}

impl Drifting {
    fn drift(&mut self, time: f64, dt: f64, Air { drag, rise, sway }: Air) {
        let turn = swirl(self.at, time);
        let keep = js::exp(-dt * drag);
        self.speed = self.speed * keep + (v(0.0, rise, 0.0) + turn * sway) * (1.0 - keep);
        self.at += self.speed * dt;
        self.age += dt;
    }
}

fn create_puff(muzzle: Vec3, forward: Vec3, random: &mut dyn Random) -> Puff {
    let push = 0.6 + random.unit() * 2.2;
    let life = 0.45 + random.unit() * 0.5;
    let size = 0.03 + random.unit() * 0.03;
    let seed = random.unit() * 40.0;
    let mut speed = |forward: f64| forward * push + (random.unit() - 0.5) * 0.7;
    let speed = v(speed(forward.x), speed(forward.y), speed(forward.z));
    Puff { drifting: Drifting { at: muzzle, speed, age: 0.0 }, life, size, seed }
}

#[derive(Clone, Debug, Default)]
pub struct Smoke {
    pub heat: f64,
    pub wisps: Vec<Wisp>,
    pub puffs: Vec<Puff>,
    time: f64,
    wait: f64,
    trail: u32,
}

impl Smoke {
    /// Выстрел: ствол греется и выпускает клубы.
    pub fn shot(&mut self, muzzle: Vec3, forward: Vec3, smoke: catalog::Smoke, random: &mut dyn Random) {
        self.heat = (self.heat + smoke.heat).min(1.0);
        self.puffs.extend((0..smoke.puffs).map(|_| create_puff(muzzle, forward, random)));
        self.puffs.drain(..self.puffs.len().saturating_sub(MAX_PUFFS));
    }

    pub fn step(&mut self, dt: f64, muzzle: Vec3, forward: Vec3) {
        self.time += dt;
        self.heat = (self.heat - dt * COOLING).max(0.0);
        for wisp in &mut self.wisps {
            let sway = 0.05 + wisp.drifting.age * 0.05;
            wisp.drifting.drift(self.time, dt, Air { drag: 3.5, rise: 0.24, sway });
        }
        for puff in &mut self.puffs {
            puff.drifting.drift(self.time, dt, Air { drag: 6.0, rise: 0.2, sway: 0.08 });
        }
        self.wisps.retain(|wisp| wisp.drifting.age < WISP_LIFE);
        self.puffs.retain(|puff| puff.drifting.age < puff.life);
        self.emit(dt, muzzle, forward);
    }

    fn emit(&mut self, dt: f64, muzzle: Vec3, forward: Vec3) {
        self.wait += dt;
        if self.wait < WISP_STEP {
            return;
        }
        self.wait = 0.0;
        if self.heat < COLD {
            self.trail += 1;
        } else {
            self.wisps.push(Wisp {
                drifting: Drifting { at: muzzle, speed: forward * 0.25, age: 0.0 },
                strength: (self.heat * 1.6).min(1.0),
                trail: self.trail,
                mark: self.time,
            });
        }
    }

    /// Ствол остыл, старая струйка тает сама.
    pub fn cool(&mut self) {
        self.heat = 0.0;
        self.trail += 1;
    }

    pub fn clear(&mut self) {
        self.cool();
        self.wisps.clear();
        self.puffs.clear();
    }
}
