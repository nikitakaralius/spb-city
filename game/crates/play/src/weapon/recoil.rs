//! Отдача: пружины оружия и взгляда.

use shared::js;
use shared::math::Vec3;
use shared::motion::FixedStep;
use shared::random::Random;

use super::catalog::v;
use super::names::WeaponName;

/// Пружина одной оси: размах, частота, затухание.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Swing(f64, f64, f64);

struct RecoilProfile {
    pivot: Vec3,
    /// Сила первого выстрела и следующих.
    first: f64,
    burst: f64,
    /// Назад, вверх, вбок, тангаж, поворот, крен.
    gun: [Swing; 6],
    /// Тангаж, поворот, крен, приближение.
    view: [Swing; 4],
}

const fn profile(name: WeaponName) -> RecoilProfile {
    match name {
        WeaponName::Pistol => RecoilProfile {
            pivot: v(0.0, -0.1, 0.13),
            first: 1.0,
            burst: 0.85,
            gun: [
                Swing(0.03, 38.0, 0.6),
                Swing(0.008, 26.0, 0.5),
                Swing(0.003, 30.0, 0.5),
                Swing(0.2, 27.0, 0.5),
                Swing(0.03, 24.0, 0.45),
                Swing(0.05, 22.0, 0.4),
            ],
            view: [Swing(0.007, 34.0, 0.4), Swing(0.0025, 30.0, 0.4), Swing(0.006, 28.0, 0.35), Swing(0.008, 30.0, 0.6)],
        },
        WeaponName::Rifle => RecoilProfile {
            pivot: v(0.0, -0.02, 0.27),
            first: 1.35,
            burst: 0.8,
            gun: [
                Swing(0.034, 42.0, 0.55),
                Swing(0.004, 30.0, 0.5),
                Swing(0.004, 34.0, 0.45),
                Swing(0.034, 32.0, 0.45),
                Swing(0.016, 30.0, 0.4),
                Swing(0.045, 26.0, 0.38),
            ],
            view: [Swing(0.0045, 40.0, 0.35), Swing(0.0025, 36.0, 0.35), Swing(0.006, 32.0, 0.32), Swing(0.008, 32.0, 0.6)],
        },
        WeaponName::Shotgun => RecoilProfile {
            pivot: v(0.0, -0.05, 0.3),
            first: 1.0,
            burst: 1.0,
            gun: [
                Swing(0.085, 26.0, 0.55),
                Swing(0.012, 18.0, 0.5),
                Swing(0.007, 20.0, 0.45),
                Swing(0.15, 18.0, 0.5),
                Swing(0.03, 18.0, 0.42),
                Swing(0.09, 16.0, 0.4),
            ],
            view: [Swing(0.024, 24.0, 0.4), Swing(0.007, 22.0, 0.4), Swing(0.02, 20.0, 0.35), Swing(0.03, 22.0, 0.6)],
        },
        WeaponName::Beretta => RecoilProfile {
            pivot: v(0.0, -0.1, 0.13),
            first: 1.0,
            burst: 0.9,
            gun: [
                Swing(0.036, 34.0, 0.58),
                Swing(0.01, 24.0, 0.5),
                Swing(0.004, 28.0, 0.5),
                Swing(0.27, 24.0, 0.5),
                Swing(0.035, 22.0, 0.45),
                Swing(0.06, 20.0, 0.4),
            ],
            view: [Swing(0.01, 32.0, 0.4), Swing(0.003, 28.0, 0.4), Swing(0.008, 26.0, 0.35), Swing(0.011, 28.0, 0.6)],
        },
        WeaponName::Mp9 => RecoilProfile {
            pivot: v(0.0, -0.05, 0.12),
            first: 1.2,
            burst: 0.8,
            gun: [
                Swing(0.022, 48.0, 0.55),
                Swing(0.003, 34.0, 0.5),
                Swing(0.004, 38.0, 0.42),
                Swing(0.026, 36.0, 0.45),
                Swing(0.017, 34.0, 0.38),
                Swing(0.035, 30.0, 0.38),
            ],
            view: [Swing(0.0032, 44.0, 0.35), Swing(0.0022, 40.0, 0.35), Swing(0.0045, 36.0, 0.32), Swing(0.005, 34.0, 0.6)],
        },
        WeaponName::Apc9 => RecoilProfile {
            pivot: v(0.0, -0.02, 0.26),
            first: 1.25,
            burst: 0.8,
            gun: [
                Swing(0.026, 45.0, 0.55),
                Swing(0.003, 32.0, 0.5),
                Swing(0.004, 36.0, 0.45),
                Swing(0.028, 34.0, 0.45),
                Swing(0.014, 32.0, 0.4),
                Swing(0.038, 28.0, 0.38),
            ],
            view: [Swing(0.0036, 42.0, 0.35), Swing(0.0022, 38.0, 0.35), Swing(0.005, 34.0, 0.32), Swing(0.006, 33.0, 0.6)],
        },
        WeaponName::Scar => RecoilProfile {
            pivot: v(0.0, -0.02, 0.3),
            first: 1.3,
            burst: 0.9,
            gun: [
                Swing(0.05, 34.0, 0.55),
                Swing(0.006, 26.0, 0.5),
                Swing(0.005, 28.0, 0.45),
                Swing(0.055, 27.0, 0.45),
                Swing(0.022, 26.0, 0.4),
                Swing(0.06, 22.0, 0.38),
            ],
            view: [Swing(0.0085, 34.0, 0.36), Swing(0.004, 30.0, 0.36), Swing(0.01, 27.0, 0.33), Swing(0.014, 28.0, 0.6)],
        },
        WeaponName::Aa12 => RecoilProfile {
            pivot: v(0.0, -0.04, 0.32),
            first: 1.1,
            burst: 0.9,
            gun: [
                Swing(0.06, 29.0, 0.55),
                Swing(0.008, 22.0, 0.5),
                Swing(0.006, 24.0, 0.45),
                Swing(0.075, 22.0, 0.5),
                Swing(0.022, 21.0, 0.42),
                Swing(0.065, 19.0, 0.4),
            ],
            view: [Swing(0.013, 28.0, 0.4), Swing(0.005, 25.0, 0.4), Swing(0.013, 23.0, 0.35), Swing(0.018, 25.0, 0.6)],
        },
        WeaponName::Mrad => RecoilProfile {
            pivot: v(0.0, -0.03, 0.36),
            first: 1.0,
            burst: 1.0,
            gun: [
                Swing(0.1, 22.0, 0.58),
                Swing(0.014, 17.0, 0.52),
                Swing(0.006, 18.0, 0.45),
                Swing(0.13, 17.0, 0.52),
                Swing(0.026, 17.0, 0.42),
                Swing(0.08, 15.0, 0.4),
            ],
            view: [Swing(0.028, 21.0, 0.42), Swing(0.007, 20.0, 0.4), Swing(0.022, 18.0, 0.35), Swing(0.035, 20.0, 0.6)],
        },
        WeaponName::Barrett => RecoilProfile {
            pivot: v(0.0, -0.03, 0.46),
            first: 1.0,
            burst: 1.0,
            gun: [
                Swing(0.14, 18.0, 0.58),
                Swing(0.02, 15.0, 0.52),
                Swing(0.01, 16.0, 0.45),
                Swing(0.17, 14.0, 0.52),
                Swing(0.035, 14.0, 0.42),
                Swing(0.12, 13.0, 0.4),
            ],
            view: [Swing(0.045, 18.0, 0.42), Swing(0.012, 17.0, 0.4), Swing(0.035, 15.0, 0.35), Swing(0.055, 17.0, 0.6)],
        },
        WeaponName::Ak12 => RecoilProfile {
            pivot: v(0.0, -0.02, 0.28),
            first: 1.35,
            burst: 0.9,
            gun: [
                Swing(0.046, 48.0, 0.52),
                Swing(0.005, 36.0, 0.5),
                Swing(0.005, 40.0, 0.45),
                Swing(0.038, 42.0, 0.45),
                Swing(0.018, 38.0, 0.4),
                Swing(0.058, 34.0, 0.38),
            ],
            view: [Swing(0.0066, 37.0, 0.36), Swing(0.003, 42.0, 0.35), Swing(0.0085, 38.0, 0.32), Swing(0.011, 38.0, 0.58)],
        },
        WeaponName::Akm => RecoilProfile {
            pivot: v(0.0, -0.02, 0.3),
            first: 1.25,
            burst: 1.0,
            gun: [
                Swing(0.072, 42.0, 0.5),
                Swing(0.009, 32.0, 0.48),
                Swing(0.009, 36.0, 0.42),
                Swing(0.07, 36.0, 0.42),
                Swing(0.034, 32.0, 0.36),
                Swing(0.1, 28.0, 0.35),
            ],
            view: [Swing(0.0125, 42.0, 0.36), Swing(0.006, 38.0, 0.34), Swing(0.016, 34.0, 0.32), Swing(0.022, 36.0, 0.55)],
        },
        WeaponName::Vityaz => RecoilProfile {
            pivot: v(0.0, -0.02, 0.25),
            first: 1.2,
            burst: 0.9,
            gun: [
                Swing(0.036, 54.0, 0.5),
                Swing(0.003, 42.0, 0.5),
                Swing(0.003, 44.0, 0.45),
                Swing(0.019, 44.0, 0.45),
                Swing(0.01, 42.0, 0.4),
                Swing(0.03, 40.0, 0.38),
            ],
            view: [Swing(0.0038, 38.0, 0.36), Swing(0.0018, 44.0, 0.35), Swing(0.0048, 42.0, 0.32), Swing(0.0085, 42.0, 0.56)],
        },
        WeaponName::Pp2000 => RecoilProfile {
            pivot: v(0.0, -0.05, 0.13),
            first: 1.25,
            burst: 0.95,
            gun: [
                Swing(0.036, 48.0, 0.52),
                Swing(0.007, 38.0, 0.48),
                Swing(0.007, 40.0, 0.42),
                Swing(0.085, 40.0, 0.44),
                Swing(0.034, 37.0, 0.38),
                Swing(0.075, 34.0, 0.37),
            ],
            view: [Swing(0.0085, 46.0, 0.36), Swing(0.0046, 42.0, 0.35), Swing(0.0105, 38.0, 0.32), Swing(0.012, 38.0, 0.58)],
        },
        WeaponName::Saiga => RecoilProfile {
            pivot: v(0.0, -0.04, 0.32),
            first: 1.0,
            burst: 1.0,
            gun: [
                Swing(0.115, 32.0, 0.52),
                Swing(0.016, 24.0, 0.48),
                Swing(0.01, 26.0, 0.44),
                Swing(0.17, 25.0, 0.48),
                Swing(0.042, 24.0, 0.4),
                Swing(0.125, 21.0, 0.38),
            ],
            view: [Swing(0.031, 29.0, 0.38), Swing(0.01, 26.0, 0.38), Swing(0.027, 24.0, 0.34), Swing(0.04, 27.0, 0.56)],
        },
        WeaponName::Svch => RecoilProfile {
            pivot: v(0.0, -0.03, 0.36),
            first: 1.0,
            burst: 1.0,
            gun: [
                Swing(0.11, 29.0, 0.54),
                Swing(0.014, 23.0, 0.5),
                Swing(0.008, 24.0, 0.44),
                Swing(0.125, 23.0, 0.5),
                Swing(0.032, 22.0, 0.42),
                Swing(0.1, 20.0, 0.39),
            ],
            view: [Swing(0.029, 27.0, 0.4), Swing(0.008, 25.0, 0.4), Swing(0.024, 22.0, 0.35), Swing(0.038, 25.0, 0.58)],
        },
    }
}

/// Толчок взгляда.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LookNudge {
    pub pitch: f64,
    pub yaw: f64,
    pub roll: f64,
    pub zoom: f64,
}

/// Толчок оружия по осям и вместе с ним взгляда.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Nudge {
    pub back: f64,
    pub lift: f64,
    pub side: f64,
    pub pitch: f64,
    pub yaw: f64,
    pub roll: f64,
    pub view: LookNudge,
}

impl Nudge {
    pub const NONE: Self = Self {
        back: 0.0,
        lift: 0.0,
        side: 0.0,
        pitch: 0.0,
        yaw: 0.0,
        roll: 0.0,
        view: LookNudge { pitch: 0.0, yaw: 0.0, roll: 0.0, zoom: 0.0 },
    };
}

/// Цевьё назад и вперёд.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PumpStage {
    Pull,
    Push,
}

impl PumpStage {
    const fn nudge(self) -> Nudge {
        match self {
            Self::Pull => Nudge { back: 0.02, pitch: 0.05, roll: -0.1, lift: -0.012, ..Nudge::NONE },
            Self::Push => Nudge { back: -0.022, pitch: -0.035, roll: 0.05, lift: 0.006, ..Nudge::NONE },
        }
    }
}

#[derive(Clone, Debug)]
struct Spring {
    swing: Swing,
    value: f64,
    speed: f64,
}

impl Spring {
    const fn new(swing: Swing) -> Self {
        Self { swing, value: 0.0, speed: 0.0 }
    }

    /// Толкает так, чтобы пружина дошла до `reach`.
    fn push(&mut self, reach: f64) {
        let Swing(_, frequency, damping) = self.swing;
        self.speed += reach * frequency * js::exp((damping / (1.0 - js::pow(damping, 2.0)).sqrt()) * js::acos(damping));
    }

    fn step(&mut self, dt: f64) {
        let Swing(_, frequency, damping) = self.swing;
        self.speed -= (js::pow(frequency, 2.0) * self.value + 2.0 * damping * frequency * self.speed) * dt;
        self.value += self.speed * dt;
    }
}

const REST_TIME: f64 = 0.28;
const BACK: usize = 0;
const LIFT: usize = 1;
const SIDE: usize = 2;
const PITCH: usize = 3;
const YAW: usize = 4;
const ROLL: usize = 5;
const LOOK_PITCH: usize = 0;
const LOOK_YAW: usize = 1;
const LOOK_ROLL: usize = 2;
const LOOK_ZOOM: usize = 3;

fn kick<const AXES: usize>(springs: &mut [Spring], axes: [usize; AXES], force: f64, direction: f64, spread: f64, random: &mut dyn Random) {
    for axis in axes {
        let varied = 1.0 - spread + random.unit() * spread * 2.0;
        let spring = &mut springs[axis];
        spring.push(spring.swing.0 * force * direction * varied);
    }
}

/// Куда отдача увела взгляд.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shake {
    pub turn: Vec3,
    pub zoom: f64,
}

#[derive(Clone, Debug)]
pub struct Recoil {
    name: WeaponName,
    gun: [Spring; 6],
    view: [Spring; 4],
    clock: FixedStep,
    idle: f64,
    side: f64,
}

impl Recoil {
    pub fn new(name: WeaponName) -> Self {
        let RecoilProfile { gun, view, .. } = profile(name);
        Self {
            name,
            gun: gun.map(Spring::new),
            view: view.map(Spring::new),
            clock: FixedStep::new(1.0 / 240.0),
            idle: REST_TIME,
            side: 1.0,
        }
    }

    /// Вокруг чего отдача крутит оружие от бедра.
    pub fn pivot(&self) -> Vec3 {
        profile(self.name).pivot
    }

    /// `force`: во сколько раз толчок сильнее обычного.
    pub fn shot(&mut self, force: f64, random: &mut dyn Random) {
        let RecoilProfile { first, burst, .. } = profile(self.name);
        let strength = (if self.idle >= REST_TIME { first } else { burst }) * force;
        self.idle = 0.0;
        if random.unit() < 0.7 {
            self.side = -self.side;
        }
        kick(&mut self.gun, [BACK, LIFT, PITCH], strength, 1.0, 0.12, random);
        kick(&mut self.gun, [SIDE, YAW, ROLL], strength, self.side, 0.45, random);
        kick(&mut self.view, [LOOK_PITCH, LOOK_ZOOM], strength, 1.0, 0.15, random);
        kick(&mut self.view, [LOOK_YAW, LOOK_ROLL], strength, -self.side, 0.4, random);
    }

    pub fn nudge(&mut self, Nudge { back, lift, side, pitch, yaw, roll, view }: Nudge) {
        let gun = self.gun.iter_mut().zip([back, lift, side, pitch, yaw, roll]);
        let look = self.view.iter_mut().zip([view.pitch, view.yaw, view.roll, view.zoom]);
        for (spring, reach) in gun.chain(look) {
            spring.push(reach);
        }
    }

    pub fn pump(&mut self, stage: PumpStage) {
        self.nudge(stage.nudge());
    }

    pub fn step(&mut self, dt: f64) {
        self.idle += dt;
        let Self { clock, gun, view, .. } = self;
        clock.advance(dt, |tick| gun.iter_mut().chain(view.iter_mut()).for_each(|spring| spring.step(tick)));
    }

    pub fn shift(&self) -> Vec3 {
        v(self.gun[SIDE].value, self.gun[LIFT].value, self.gun[BACK].value)
    }

    pub fn turn(&self) -> Vec3 {
        v(self.gun[PITCH].value, self.gun[YAW].value, self.gun[ROLL].value)
    }

    pub fn view(&self) -> Shake {
        let [pitch, yaw, roll, zoom] = [LOOK_PITCH, LOOK_YAW, LOOK_ROLL, LOOK_ZOOM].map(|axis| self.view[axis].value);
        Shake { turn: v(pitch, yaw, roll), zoom }
    }
}
