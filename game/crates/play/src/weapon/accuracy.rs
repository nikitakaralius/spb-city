//! Точность в прицеле, углы в радианах: 0.01 это метр в стороны на сотне метров.

use std::f64::consts::PI;

use shared::js;
use shared::motion::approach;

use super::names::WeaponName;
use super::unsteady::{Movement, Unsteady};

struct Aimed {
    /// Разброс спокойного одиночного выстрела.
    cone: f64,
    /// Сколько добавляет каждый следующий.
    shot: f64,
    limit: f64,
    calm: f64,
    /// Добавка на ходу.
    move_: f64,
    /// Насколько прицел гуляет в руках.
    sway: f64,
}

const fn aimed(name: WeaponName) -> Aimed {
    match name {
        WeaponName::Pistol => Aimed { cone: 0.006, shot: 0.0055, limit: 0.02, calm: 4.5, move_: 0.016, sway: 0.0038 },
        WeaponName::Beretta => Aimed { cone: 0.0052, shot: 0.0075, limit: 0.022, calm: 4.0, move_: 0.016, sway: 0.0038 },
        WeaponName::Mp9 => Aimed { cone: 0.0065, shot: 0.0014, limit: 0.014, calm: 5.0, move_: 0.011, sway: 0.003 },
        WeaponName::Apc9 => Aimed { cone: 0.0045, shot: 0.0013, limit: 0.012, calm: 5.0, move_: 0.012, sway: 0.0026 },
        WeaponName::Rifle => Aimed { cone: 0.0016, shot: 0.0011, limit: 0.01, calm: 5.0, move_: 0.016, sway: 0.0021 },
        WeaponName::Scar => Aimed { cone: 0.0011, shot: 0.0019, limit: 0.012, calm: 4.5, move_: 0.02, sway: 0.0023 },
        WeaponName::Shotgun => Aimed { cone: 0.045, shot: 0.0, limit: 0.0, calm: 1.0, move_: 0.014, sway: 0.0024 },
        WeaponName::Aa12 => Aimed { cone: 0.05, shot: 0.0, limit: 0.0, calm: 1.0, move_: 0.014, sway: 0.0026 },
        WeaponName::Mrad => Aimed { cone: 0.0002, shot: 0.004, limit: 0.004, calm: 3.0, move_: 0.03, sway: 0.0032 },
        WeaponName::Barrett => Aimed { cone: 0.0003, shot: 0.012, limit: 0.016, calm: 2.2, move_: 0.04, sway: 0.0042 },
        WeaponName::Ak12 => Aimed { cone: 0.0017, shot: 0.0014, limit: 0.011, calm: 4.8, move_: 0.017, sway: 0.0022 },
        WeaponName::Akm => Aimed { cone: 0.0026, shot: 0.0022, limit: 0.016, calm: 4.2, move_: 0.02, sway: 0.0025 },
        WeaponName::Vityaz => Aimed { cone: 0.004, shot: 0.0011, limit: 0.01, calm: 5.5, move_: 0.011, sway: 0.0024 },
        WeaponName::Pp2000 => Aimed { cone: 0.007, shot: 0.0022, limit: 0.018, calm: 5.0, move_: 0.01, sway: 0.0032 },
        WeaponName::Saiga => Aimed { cone: 0.043, shot: 0.0, limit: 0.0, calm: 1.0, move_: 0.014, sway: 0.0025 },
        WeaponName::Svch => Aimed { cone: 0.0005, shot: 0.0045, limit: 0.011, calm: 3.6, move_: 0.026, sway: 0.0028 },
    }
}

const IN_AIR: f64 = 0.07;
const CROUCHED_CONE: f64 = 0.75;
const CROUCHED_SWAY: f64 = 0.4;

/// Разброс в прицеле: растёт от выстрелов и движения, в приседе меньше.
#[derive(Clone, Debug, Default)]
pub struct Accuracy {
    unsteady: Unsteady,
    heat: f64,
}

impl Accuracy {
    pub fn cone(&self, name: WeaponName, crouched: f64) -> f64 {
        let Aimed { cone, move_, .. } = aimed(name);
        (cone + self.heat + move_ * self.unsteady.moving) * (1.0 - (1.0 - CROUCHED_CONE) * crouched) + IN_AIR * self.unsteady.flying
    }

    pub fn step(&mut self, name: WeaponName, dt: f64, motion: Movement) {
        self.heat -= self.heat * approach(dt, aimed(name).calm);
        self.unsteady.step(dt, motion);
    }

    pub fn shot(&mut self, name: WeaponName) {
        let Aimed { shot, limit, .. } = aimed(name);
        self.heat = js::min(limit, self.heat + shot);
    }

    pub fn moving(&self) -> f64 {
        self.unsteady.moving
    }

    pub fn reset(&mut self) {
        self.heat = 0.0;
    }
}

const BREATH: f64 = 4.0;
const GASP: f64 = 2.5;
const HELD: f64 = 0.12;
const PANTING: f64 = 1.7;

fn wave(time: f64, [slow, fast]: [f64; 2]) -> f64 {
    (js::sin(time * slow * 2.0 * PI) + 0.45 * js::sin(time * fast * 2.0 * PI + 1.3)) / 1.45
}

/// Прицел гуляет в руках вместе со взглядом. Дыхание можно ненадолго задержать, потом нужно отдышаться.
#[derive(Clone, Debug)]
pub struct Sway {
    time: f64,
    air: f64,
    rest: f64,
    share: f64,
}

impl Default for Sway {
    fn default() -> Self {
        Self { time: 0.0, air: BREATH, rest: 0.0, share: 1.0 }
    }
}

impl Sway {
    /// `wanted`: игрок держит дыхание.
    pub fn step(&mut self, dt: f64, wanted: bool) {
        self.time += dt;
        self.rest = js::max(0.0, self.rest - dt);
        let held = wanted && self.air > 0.0 && self.rest == 0.0;
        self.air = if held { self.air - dt } else { js::min(BREATH, self.air + dt * (BREATH / GASP)) };
        if held && self.air <= 0.0 {
            self.rest = GASP;
        }
        let target = match (held, self.rest > 0.0) {
            (true, _) => HELD,
            (false, true) => PANTING,
            (false, false) => 1.0,
        };
        self.share += (target - self.share) * approach(dt, if held { 9.0 } else { 4.0 });
    }

    /// Сдвиг взгляда: вверх и вбок.
    pub fn turn(&self, name: WeaponName, crouched: f64, moving: f64) -> [f64; 2] {
        let reach = aimed(name).sway * self.share * (1.0 - (1.0 - CROUCHED_SWAY) * crouched) * (1.0 + moving);
        [wave(self.time, [0.23, 0.61]) * reach, wave(self.time + 7.0, [0.15, 0.43]) * reach]
    }
}
