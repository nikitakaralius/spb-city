//! Прицелы: где деталь относительно планки, где у неё глаз и что она меняет в прицеливании.

use shared::math::Vec3;

use super::catalog::ViewChange;
use crate::weapon::aim::{Lens, Reticle};
use crate::weapon::catalog::v;
use crate::weapon::names::{OptionName, Part};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SightKind {
    Holographic,
    Collimator,
    Reflex,
    Magnifier,
    Scope,
    HeavyScope,
}

impl SightKind {
    pub const ALL: [Self; 6] = [Self::Holographic, Self::Collimator, Self::Reflex, Self::Magnifier, Self::Scope, Self::HeavyScope];

    pub const fn part(self) -> Part {
        match self {
            Self::Holographic => Part::Holographic,
            Self::Collimator => Part::Collimator,
            Self::Reflex => Part::Reflex,
            Self::Magnifier => Part::Magnifier,
            Self::Scope => Part::Scope,
            Self::HeavyScope => Part::HeavyScope,
        }
    }

    pub const fn option(self) -> OptionName {
        match self {
            Self::Holographic => OptionName::Holographic,
            Self::Collimator => OptionName::Collimator,
            Self::Reflex => OptionName::Reflex,
            Self::Magnifier => OptionName::Magnifier,
            Self::Scope => OptionName::Scope,
            Self::HeavyScope => OptionName::HeavyScope,
        }
    }
}

pub struct Sight {
    pub title: &'static str,
    pub back: f64,
    pub eye: Vec3,
    /// Во сколько раз дольше целиться, чем с голографическим.
    pub pace: f64,
    pub window: [f64; 2],
    pub distance: f64,
    pub zoom: f64,
    pub kick: Option<f64>,
    pub reticle: Option<Reticle>,
    pub lens: Option<Lens>,
    pub good: &'static [&'static str],
    pub bad: &'static [&'static str],
}

pub const IRONS_PACE: f64 = 1.1;
const DOT: Option<Reticle> = Some(Reticle { size: 0.0022, dot: 0.3, ring: 0.0 });

pub const fn sight(kind: SightKind) -> Sight {
    match kind {
        SightKind::Holographic => Sight {
            title: "Голографический",
            back: 0.0,
            eye: v(0.0, 0.038, 0.009),
            pace: 1.0,
            window: [0.0105, 0.0095],
            distance: 0.15,
            zoom: 0.32,
            kick: None,
            reticle: Some(Reticle { size: 0.0044, dot: 0.12, ring: 1.0 }),
            lens: None,
            good: &["приближает", "широкий обзор"],
            bad: &[],
        },
        SightKind::Collimator => Sight {
            title: "Коллиматор",
            back: 0.0,
            eye: v(0.0, 0.0279, 0.009),
            pace: 0.8,
            window: [0.0068, 0.0068],
            distance: 0.13,
            zoom: 0.24,
            kick: None,
            reticle: DOT,
            lens: None,
            good: &["быстрее вскидывается"],
            bad: &["слабее приближает"],
        },
        SightKind::Reflex => Sight {
            title: "Коллиматор",
            back: 0.0,
            eye: v(0.0, 0.0115, 0.002),
            pace: 0.9,
            window: [0.0062, 0.0042],
            distance: 0.14,
            zoom: 0.18,
            kick: None,
            reticle: DOT,
            lens: None,
            good: &["яркая точка", "не закрывает обзор"],
            bad: &[],
        },
        SightKind::Magnifier => Sight {
            title: "Оптика ×3",
            back: 0.009,
            eye: v(0.0, 0.0446, 0.0687),
            pace: 1.35,
            window: [0.0095, 0.0095],
            distance: 0.055,
            zoom: 0.6,
            kick: Some(0.3),
            reticle: None,
            lens: Some(Lens { radius: 0.0147, etched: false }),
            good: &["приближает втрое"],
            bad: &["дольше целиться"],
        },
        SightKind::Scope => Sight {
            title: "Снайперский",
            back: 0.0,
            eye: v(0.0, 0.0451, 0.1615),
            pace: 1.8,
            window: [0.011, 0.011],
            distance: 0.055,
            zoom: 0.82,
            kick: Some(0.3),
            reticle: None,
            lens: Some(Lens { radius: 0.0185, etched: true }),
            good: &["приближает впятеро"],
            bad: &["дольше целиться"],
        },
        SightKind::HeavyScope => Sight {
            title: "Снайперский",
            back: 0.0,
            eye: v(0.0, 0.0439, 0.1445),
            pace: 1.8,
            window: [0.012, 0.012],
            distance: 0.065,
            zoom: 0.8,
            kick: Some(0.3),
            reticle: None,
            lens: Some(Lens { radius: 0.0225, etched: true }),
            good: &["приближает впятеро"],
            bad: &["дольше целиться"],
        },
    }
}

impl Sight {
    /// Как целятся, если прицел стоит на планке `rail`.
    pub fn view(&self, rail: Vec3) -> ViewChange {
        ViewChange {
            sight: Some(rail + (self.eye + v(0.0, 0.0, self.back))),
            window: Some(self.window),
            distance: Some(self.distance),
            zoom: Some(self.zoom),
            kick: self.kick,
            reticle: Some(self.reticle),
            lens: Some(self.lens),
        }
    }
}
