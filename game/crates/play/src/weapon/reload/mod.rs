//! Перезарядка: как движутся оружие и рука и что происходит по секундам.

mod curve;
mod kalashnikov;
mod magazine;
mod pistol;
mod shotgun;

use shared::js::clamp;
use shared::math::Vec3;
use shared::motion::smooth;

use super::catalog::v;
use super::names::GunStep;
use super::recoil::{LookNudge, Nudge};
use curve::{Curve, Key};

pub use shotgun::PUMP_TIME;

/// Магазин стоит на месте, его держит рука или его не видно.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MagazinePlace {
    Fitted,
    Held,
    Gone,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Placing {
    pub shift: Vec3,
    pub turn: Vec3,
}

/// Как держат оружие и левую руку в этот миг.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReloadPose {
    pub gun: Placing,
    pub hand: Placing,
    pub magazine: MagazinePlace,
    /// Насколько рука отвела затвор, от 0 до 1.
    pub slide: Option<f64>,
}

/// С какой скоростью и вращением падает старый магазин.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fling {
    pub velocity: Vec3,
    pub spin: Vec3,
}

/// Что происходит на секунде `at`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReloadStep {
    pub at: f64,
    pub sound: Option<GunStep>,
    pub nudge: Option<Nudge>,
    pub drop: Option<Fling>,
    /// Патроны в магазине.
    pub load: bool,
    pub unlock: bool,
    pub pump: bool,
}

/// Чем отличаются перезарядки.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ReloadKind {
    Pistol,
    Shotgun,
    /// Приставной магазин. `grab` и `bolt`: куда от цевья тянется рука, `by_hand`: после пустого магазина затвор передёргивает правая рука.
    Swapped {
        grab: Vec3,
        bolt: Option<Vec3>,
        by_hand: bool,
    },
    /// Калашников: магазин снимают и ставят с поворотом, после пустого затвор взводят рукой.
    Rocked {
        grab: Vec3,
        handle: Vec3,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reload {
    kind: ReloadKind,
    /// Во сколько раз медленнее у этого оружия и с этими модулями.
    tempo: f64,
    fitted: f64,
}

impl Reload {
    pub const fn new(kind: ReloadKind, tempo: f64) -> Self {
        Self { kind, tempo, fitted: 1.0 }
    }

    /// Модули меняют темп.
    #[must_use]
    pub const fn slowed(self, fitted: f64) -> Self {
        Self { fitted, ..self }
    }

    /// `dry`: магазин пуст, `count`: сколько патронов войдёт.
    pub fn plan(&self, dry: bool, count: u32) -> Plan {
        let plan = match self.kind {
            ReloadKind::Pistol => pistol::plan(dry),
            ReloadKind::Shotgun => shotgun::plan(dry, count),
            ReloadKind::Swapped { grab, bolt, by_hand } => magazine::plan(dry, grab, bolt, by_hand),
            ReloadKind::Rocked { grab, handle } => kalashnikov::plan(dry, grab, handle),
        };
        plan.at_tempo(self.tempo).at_tempo(self.fitted)
    }
}

/// Где магазин в каждый миг.
#[derive(Clone, Debug)]
enum MagazineTrack {
    Swapped {
        removed: f64,
        taken: f64,
        fitted: f64,
    },
    Rocked {
        freed: f64,
    },
    /// Патроны по одному: когда рука берёт каждый.
    Shells(Vec<f64>),
}

impl MagazineTrack {
    fn at(&self, now: f64) -> MagazinePlace {
        match self {
            Self::Swapped { removed, .. } if now < *removed => MagazinePlace::Fitted,
            Self::Swapped { taken, .. } if now < *taken => MagazinePlace::Gone,
            Self::Swapped { fitted, .. } => {
                if now < *fitted {
                    MagazinePlace::Held
                } else {
                    MagazinePlace::Fitted
                }
            }
            Self::Rocked { freed } => kalashnikov::magazine_at(*freed, now),
            Self::Shells(starts) if starts.iter().any(|&start| shotgun::holds_shell(start, now)) => MagazinePlace::Held,
            Self::Shells(_) => MagazinePlace::Gone,
        }
    }
}

/// Перезарядка от начала до конца.
#[derive(Clone, Debug)]
pub struct Plan {
    pub duration: f64,
    pub steps: Vec<ReloadStep>,
    gun: Curve,
    hand: Curve,
    magazine: MagazineTrack,
    racks: bool,
    tempos: Vec<f64>,
}

impl Plan {
    fn new(duration: f64, steps: Vec<ReloadStep>, gun: &[Key], hand: &[Key], magazine: MagazineTrack) -> Self {
        Self { duration, steps, gun: Curve::new(gun), hand: Curve::new(hand), magazine, racks: false, tempos: Vec::new() }
    }

    fn at_tempo(mut self, tempo: f64) -> Self {
        self.duration *= tempo;
        self.steps.iter_mut().for_each(|step| step.at *= tempo);
        self.tempos.push(tempo);
        self
    }

    pub fn pose(&self, now: f64) -> ReloadPose {
        let now = self.tempos.iter().rev().fold(now, |now, tempo| now / tempo);
        ReloadPose {
            gun: self.gun.at(now),
            hand: self.hand.at(now),
            magazine: self.magazine.at(now),
            slide: self.racks.then(|| kalashnikov::slide_at(now)),
        }
    }
}

const ZERO: Placing = Placing { shift: Vec3::ZERO, turn: Vec3::ZERO };
const FREE_FALL: Fling = Fling { velocity: v(-0.05, -0.55, 0.05), spin: v(0.8, 0.3, 0.6) };
const FLUNG: Fling = Fling { velocity: v(-1.15, -0.15, -0.1), spin: v(1.5, 1.0, 7.0) };
const SEAT: Nudge =
    Nudge { lift: 0.012, pitch: 0.045, roll: 0.03, view: LookNudge { pitch: 0.004, roll: 0.003, yaw: 0.0, zoom: 0.0 }, ..Nudge::NONE };
const RELEASE: Nudge = Nudge { lift: -0.004, pitch: 0.012, roll: -0.03, ..Nudge::NONE };

const fn place(shift: Vec3, turn: Vec3) -> Placing {
    Placing { shift, turn }
}

const fn look(pitch: f64, yaw: f64, roll: f64) -> LookNudge {
    LookNudge { pitch, yaw, roll, zoom: 0.0 }
}

fn ramp(now: f64, from: f64, to: f64) -> f64 {
    smooth(clamp((now - from) / (to - from), 0.0, 1.0))
}
