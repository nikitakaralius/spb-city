//! Куда на оружии встают модули, в его осях, метры.

use shared::math::Vec3;

use crate::weapon::catalog::v;
use crate::weapon::names::WeaponName;

/// Магазин растягивают или сжимают: `from`, ниже этой высоты, `by`, куда уходит дно.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stretch {
    pub from: f64,
    pub by: Vec3,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mount {
    /// Планка под прицел.
    pub rail: Vec3,
    /// Где на ствол надевают насадку и во сколько раз она толще обычной.
    pub bore: Vec3,
    pub girth: f64,
    /// Планка под рукоять или сошки.
    pub grip: Option<Vec3>,
    pub laser: Option<Vec3>,
    /// Место угловой рукояти, если цевьё для неё коротко.
    pub angled: Option<Vec3>,
    /// Два цвета модулей: яркий для мелких деталей прицела и тёмный для глушителя и рукояти.
    pub paint: [[f64; 3]; 2],
    /// Насколько дальше обычного держать оружие при осмотре, чтобы оно влезло между плитками.
    pub away: f64,
    /// Где кончается трубка с патронами под стволом.
    pub tube: Option<f64>,
    pub long: Option<Stretch>,
    pub short: Option<Stretch>,
}

const COYOTE: [f64; 3] = [0.5, 0.27, 0.095];
const COYOTE_DARK: [f64; 3] = [0.25, 0.135, 0.05];
const GRAPHITE: [f64; 3] = [0.06, 0.063, 0.07];
const SAND_DARK: [f64; 3] = [0.22, 0.155, 0.08];
const ORANGE: [f64; 3] = [0.62, 0.17, 0.035];

const PLAIN: Mount = Mount {
    rail: Vec3::ZERO,
    bore: Vec3::ZERO,
    girth: 1.0,
    grip: None,
    laser: None,
    angled: None,
    paint: [COYOTE, COYOTE_DARK],
    away: 0.0,
    tube: None,
    long: None,
    short: None,
};

pub const fn mount(name: WeaponName) -> Mount {
    match name {
        WeaponName::Rifle => Mount {
            rail: v(0.0, 0.03, 0.05),
            bore: v(0.0, 0.0, -0.365),
            girth: 1.0,
            away: 0.27,
            grip: Some(v(0.0, -0.028, -0.17)),
            laser: Some(v(0.0, -0.028, -0.225)),
            paint: [COYOTE, COYOTE_DARK],
            ..PLAIN
        },
        WeaponName::Pistol => Mount {
            rail: v(0.0, 0.035, 0.026),
            bore: v(0.0, 0.0248, -0.117),
            girth: 0.8,
            away: -0.1,
            laser: Some(v(0.0, -0.002, -0.08)),
            paint: [COYOTE, GRAPHITE],
            long: Some(Stretch { from: -0.09, by: v(0.0, -0.045, 0.006) }),
            ..PLAIN
        },
        WeaponName::Beretta => Mount {
            rail: v(0.0, 0.035, 0.02),
            bore: v(0.0, 0.0258, -0.128),
            girth: 0.8,
            away: -0.08,
            laser: Some(v(0.0, -0.005, -0.082)),
            paint: [COYOTE, GRAPHITE],
            long: Some(Stretch { from: -0.09, by: v(0.0, -0.045, 0.006) }),
            ..PLAIN
        },
        WeaponName::Shotgun => Mount {
            rail: v(0.0, 0.045, 0.08),
            bore: v(0.0, 0.03, -0.453),
            girth: 1.2,
            away: 0.27,
            tube: Some(-0.303),
            paint: [ORANGE, GRAPHITE],
            ..PLAIN
        },
        WeaponName::Mp9 => Mount {
            rail: v(0.0, 0.037, 0.0),
            bore: v(0.0, 0.0127, -0.16),
            girth: 1.0,
            away: 0.1,
            grip: Some(v(0.0, -0.005, -0.1)),
            laser: Some(v(0.0, -0.005, -0.1)),
            angled: Some(v(0.0, -0.005, -0.09)),
            paint: [COYOTE, COYOTE_DARK],
            long: Some(Stretch { from: -0.085, by: v(0.0, -0.05, 0.0) }),
            short: Some(Stretch { from: -0.085, by: v(0.0, 0.03, 0.0) }),
            ..PLAIN
        },
        WeaponName::Apc9 => Mount {
            rail: v(0.0, 0.062, 0.03),
            bore: v(0.0, 0.0175, -0.22),
            girth: 0.95,
            away: 0.16,
            grip: Some(v(0.0, -0.007, -0.12)),
            laser: Some(v(0.0, -0.007, -0.15)),
            paint: [COYOTE, GRAPHITE],
            long: Some(Stretch { from: -0.06, by: v(0.0, -0.055, -0.005) }),
            short: Some(Stretch { from: -0.06, by: v(0.0, 0.05, 0.005) }),
            ..PLAIN
        },
        WeaponName::Scar => Mount {
            rail: v(0.0, 0.06, 0.021),
            bore: v(0.0, 0.0122, -0.459),
            girth: 1.05,
            away: 0.3,
            grip: Some(v(0.0, -0.016, -0.17)),
            laser: Some(v(0.0, -0.016, -0.22)),
            paint: [COYOTE, COYOTE_DARK],
            long: Some(Stretch { from: -0.075, by: v(0.0, -0.05, -0.002) }),
            short: Some(Stretch { from: -0.075, by: v(0.0, 0.04, 0.002) }),
            ..PLAIN
        },
        WeaponName::Aa12 => Mount {
            rail: v(0.0, 0.068, 0.05),
            bore: v(0.0, 0.0115, -0.438),
            girth: 1.25,
            away: 0.36,
            grip: Some(v(0.0, -0.02, -0.17)),
            laser: Some(v(0.0, -0.018, -0.21)),
            paint: [GRAPHITE, GRAPHITE],
            long: Some(Stretch { from: -0.05, by: v(0.0, -0.045, 0.003) }),
            ..PLAIN
        },
        WeaponName::Mrad => Mount {
            rail: v(0.0, 0.047, 0.05),
            bore: v(0.0, 0.0155, -0.765),
            girth: 1.2,
            away: 0.42,
            grip: Some(v(0.0, -0.012, -0.335)),
            paint: [COYOTE, COYOTE_DARK],
            long: Some(Stretch { from: -0.05, by: v(0.0, -0.04, -0.002) }),
            ..PLAIN
        },
        WeaponName::Barrett => Mount {
            rail: v(0.0, 0.059, 0.13),
            bore: v(0.0, 0.0176, -0.737),
            girth: 1.8,
            away: 0.34,
            grip: Some(v(0.0, -0.011, -0.25)),
            paint: [ORANGE, SAND_DARK],
            long: Some(Stretch { from: -0.05, by: v(0.0, -0.06, -0.003) }),
            ..PLAIN
        },
        WeaponName::Ak12 => Mount {
            rail: v(0.0, 0.0441, 0.02),
            bore: v(0.0, 0.0012, -0.45),
            girth: 1.05,
            away: 0.26,
            grip: Some(v(0.0, -0.0265, -0.157)),
            laser: Some(v(0.0, -0.0265, -0.2)),
            paint: [ORANGE, GRAPHITE],
            short: Some(Stretch { from: -0.07, by: v(0.0, 0.055, 0.026) }),
            ..PLAIN
        },
        WeaponName::Akm => Mount {
            rail: v(0.0, 0.0585, 0.03),
            bore: v(0.0, 0.0175, -0.463),
            girth: 1.05,
            away: 0.28,
            grip: Some(v(0.0, -0.009, -0.157)),
            laser: Some(v(0.0, -0.009, -0.2)),
            paint: [ORANGE, GRAPHITE],
            short: Some(Stretch { from: -0.07, by: v(0.0, 0.055, 0.034) }),
            ..PLAIN
        },
        WeaponName::Vityaz => Mount {
            rail: v(0.0, 0.054, 0.02),
            bore: v(0.0, 0.0138, -0.295),
            girth: 0.95,
            away: 0.14,
            grip: Some(v(0.0, -0.016, -0.118)),
            laser: Some(v(0.0, -0.016, -0.15)),
            paint: [ORANGE, GRAPHITE],
            long: Some(Stretch { from: -0.1, by: v(0.0, -0.05, -0.016) }),
            short: Some(Stretch { from: -0.1, by: v(0.0, 0.06, 0.018) }),
            ..PLAIN
        },
        WeaponName::Pp2000 => Mount {
            rail: v(0.0, 0.057, 0.04),
            bore: v(0.0, 0.0225, -0.197),
            girth: 0.95,
            away: 0.1,
            laser: Some(v(0.0, 0.012, -0.16)),
            paint: [ORANGE, GRAPHITE],
            long: Some(Stretch { from: -0.1, by: v(0.0, -0.075, 0.0) }),
            ..PLAIN
        },
        WeaponName::Saiga => Mount {
            rail: v(0.0, 0.073, 0.045),
            bore: v(0.0, 0.0314, -0.497),
            girth: 1.25,
            away: 0.3,
            grip: Some(v(0.0, 0.002, -0.18)),
            laser: Some(v(0.0, 0.002, -0.225)),
            paint: [ORANGE, GRAPHITE],
            long: Some(Stretch { from: -0.05, by: v(0.0, -0.045, -0.022) }),
            short: Some(Stretch { from: -0.05, by: v(0.0, 0.05, 0.022) }),
            ..PLAIN
        },
        WeaponName::Svch => Mount {
            rail: v(0.0, 0.053, 0.06),
            bore: v(0.0, 0.0172, -0.468),
            girth: 1.15,
            away: 0.34,
            grip: Some(v(0.0, -0.011, -0.27)),
            paint: [GRAPHITE, GRAPHITE],
            long: Some(Stretch { from: -0.055, by: v(0.0, -0.055, -0.004) }),
            ..PLAIN
        },
    }
}
