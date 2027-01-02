//! Разброс от бедра, углы в радианах.

use shared::js;
use shared::motion::approach;
use shared::random::Random;

use super::names::WeaponName;
use super::unsteady::{Movement, Unsteady};

struct Cone {
    stand: f64,
    move_: f64,
    air: f64,
    shot: f64,
    limit: f64,
    calm: f64,
}

const fn cone(name: WeaponName) -> Cone {
    match name {
        WeaponName::Pistol => Cone { stand: 0.034, move_: 0.024, air: 0.075, shot: 0.012, limit: 0.036, calm: 5.0 },
        WeaponName::Rifle => Cone { stand: 0.045, move_: 0.034, air: 0.09, shot: 0.0075, limit: 0.045, calm: 4.5 },
        WeaponName::Shotgun => Cone { stand: 0.07, move_: 0.022, air: 0.053, shot: 0.03, limit: 0.03, calm: 3.0 },
        WeaponName::Beretta => Cone { stand: 0.036, move_: 0.024, air: 0.075, shot: 0.018, limit: 0.045, calm: 4.5 },
        WeaponName::Mp9 => Cone { stand: 0.034, move_: 0.018, air: 0.068, shot: 0.005, limit: 0.04, calm: 5.0 },
        WeaponName::Apc9 => Cone { stand: 0.038, move_: 0.024, air: 0.075, shot: 0.006, limit: 0.042, calm: 5.0 },
        WeaponName::Scar => Cone { stand: 0.055, move_: 0.042, air: 0.105, shot: 0.013, limit: 0.055, calm: 4.0 },
        WeaponName::Aa12 => Cone { stand: 0.068, move_: 0.026, air: 0.06, shot: 0.01, limit: 0.035, calm: 4.0 },
        WeaponName::Mrad => Cone { stand: 0.1, move_: 0.06, air: 0.135, shot: 0.04, limit: 0.04, calm: 3.0 },
        WeaponName::Barrett => Cone { stand: 0.12, move_: 0.08, air: 0.15, shot: 0.06, limit: 0.06, calm: 2.5 },
        WeaponName::Ak12 => Cone { stand: 0.047, move_: 0.036, air: 0.093, shot: 0.0085, limit: 0.047, calm: 4.4 },
        WeaponName::Akm => Cone { stand: 0.055, move_: 0.044, air: 0.105, shot: 0.016, limit: 0.055, calm: 4.0 },
        WeaponName::Vityaz => Cone { stand: 0.036, move_: 0.022, air: 0.072, shot: 0.005, limit: 0.038, calm: 5.2 },
        WeaponName::Pp2000 => Cone { stand: 0.033, move_: 0.014, air: 0.063, shot: 0.007, limit: 0.04, calm: 5.0 },
        WeaponName::Saiga => Cone { stand: 0.066, move_: 0.024, air: 0.057, shot: 0.016, limit: 0.035, calm: 3.6 },
        WeaponName::Svch => Cone { stand: 0.08, move_: 0.05, air: 0.12, shot: 0.03, limit: 0.05, calm: 3.4 },
    }
}

#[derive(Clone, Debug, Default)]
pub struct Hipfire {
    unsteady: Unsteady,
    bloom: f64,
}

impl Hipfire {
    pub fn cone(&self, name: WeaponName) -> f64 {
        let Cone { stand, move_, air, .. } = cone(name);
        stand + move_ * self.unsteady.moving + air * self.unsteady.flying + self.bloom
    }

    pub fn step(&mut self, name: WeaponName, dt: f64, motion: Movement) {
        self.unsteady.step(dt, motion);
        self.bloom += (0.0 - self.bloom) * approach(dt, cone(name).calm);
    }

    pub fn shot(&mut self, name: WeaponName) {
        let Cone { shot, limit, .. } = cone(name);
        self.bloom = js::min(limit, self.bloom + shot);
    }

    pub fn reset(&mut self) {
        self.bloom = 0.0;
    }
}

/// Случайная точка в круге: отклонение пули от середины прицела.
pub fn scatter(cone: f64, random: &mut dyn Random) -> [f64; 2] {
    let reach = cone * random.unit().sqrt();
    let angle = random.unit() * std::f64::consts::PI * 2.0;
    [js::cos(angle) * reach, js::sin(angle) * reach]
}
