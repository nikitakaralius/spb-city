//! Прицеливание: вскидка, место глаза, светящаяся метка.

use shared::js::clamp;
use shared::math::Vec3;
use shared::motion::smooth;

use super::catalog::v;
use super::names::WeaponName;

/// Светящаяся метка: размер, доля точки, есть ли кольцо.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reticle {
    pub size: f64,
    pub dot: f64,
    pub ring: f64,
}

/// Окуляр оптики.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lens {
    pub radius: f64,
    /// Сетка с делениями.
    pub etched: bool,
}

/// Прицеливание: где мушка, окно прицела, расстояние до глаза, секунд на вскидку, приближение.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AimView {
    pub sight: Vec3,
    pub window: [f64; 2],
    pub distance: f64,
    pub time: f64,
    pub zoom: f64,
    pub kick: f64,
    pub reticle: Option<Reticle>,
    pub lens: Option<Lens>,
}

/// Во сколько раз медленнее ходят с прицелом у глаза.
pub const WALK: f64 = 0.6;

/// Каким прицеливание описано без модулей.
pub const fn view(name: WeaponName) -> AimView {
    match name {
        WeaponName::Pistol => AimView {
            sight: v(0.0, 0.0465, 0.028),
            window: [0.0062, 0.0042],
            distance: 0.14,
            time: 0.16,
            zoom: 0.18,
            kick: 0.24,
            reticle: Some(Reticle { size: 0.0022, dot: 0.3, ring: 0.0 }),
            lens: None,
        },
        WeaponName::Rifle => AimView {
            sight: v(0.0, 0.068, 0.059),
            window: [0.0105, 0.0095],
            distance: 0.15,
            time: 0.2,
            zoom: 0.32,
            kick: 0.4,
            reticle: Some(Reticle { size: 0.0044, dot: 0.12, ring: 1.0 }),
            lens: None,
        },
        WeaponName::Shotgun => AimView {
            sight: v(0.0, 0.0565, 0.082),
            window: [0.0062, 0.0042],
            distance: 0.14,
            time: 0.22,
            zoom: 0.18,
            kick: 0.4,
            reticle: Some(Reticle { size: 0.0022, dot: 0.3, ring: 0.0 }),
            lens: None,
        },
        WeaponName::Beretta => AimView {
            sight: v(0.0, 0.0465, 0.022),
            window: [0.0062, 0.0042],
            distance: 0.14,
            time: 0.17,
            zoom: 0.2,
            kick: 0.24,
            reticle: Some(Reticle { size: 0.0022, dot: 0.3, ring: 0.0 }),
            lens: None,
        },
        WeaponName::Mp9 => AimView {
            sight: v(0.0, 0.0649, 0.009),
            window: [0.0068, 0.0068],
            distance: 0.13,
            time: 0.16,
            zoom: 0.24,
            kick: 0.4,
            reticle: Some(Reticle { size: 0.0022, dot: 0.3, ring: 0.0 }),
            lens: None,
        },
        WeaponName::Apc9 => AimView {
            sight: v(0.0, 0.1, 0.039),
            window: [0.0105, 0.0095],
            distance: 0.15,
            time: 0.18,
            zoom: 0.28,
            kick: 0.4,
            reticle: Some(Reticle { size: 0.0044, dot: 0.12, ring: 1.0 }),
            lens: None,
        },
        WeaponName::Scar => AimView {
            sight: v(0.0, 0.1046, 0.0987),
            window: [0.0095, 0.0095],
            distance: 0.055,
            time: 0.27,
            zoom: 0.6,
            kick: 0.3,
            reticle: None,
            lens: Some(Lens { radius: 0.0147, etched: false }),
        },
        WeaponName::Aa12 => AimView {
            sight: v(0.0, 0.0959, 0.059),
            window: [0.0068, 0.0068],
            distance: 0.15,
            time: 0.27,
            zoom: 0.18,
            kick: 0.4,
            reticle: Some(Reticle { size: 0.0022, dot: 0.3, ring: 0.0 }),
            lens: None,
        },
        WeaponName::Mrad => AimView {
            sight: v(0.0, 0.0921, 0.2115),
            window: [0.011, 0.011],
            distance: 0.055,
            time: 0.34,
            zoom: 0.82,
            kick: 0.3,
            reticle: None,
            lens: Some(Lens { radius: 0.0185, etched: true }),
        },
        WeaponName::Barrett => AimView {
            sight: v(0.0, 0.1029, 0.2745),
            window: [0.012, 0.012],
            distance: 0.065,
            time: 0.42,
            zoom: 0.8,
            kick: 0.3,
            reticle: None,
            lens: Some(Lens { radius: 0.0225, etched: true }),
        },
        WeaponName::Ak12 => AimView {
            sight: v(0.0, 0.0821, 0.029),
            window: [0.0105, 0.0095],
            distance: 0.15,
            time: 0.21,
            zoom: 0.32,
            kick: 0.4,
            reticle: Some(Reticle { size: 0.0044, dot: 0.12, ring: 1.0 }),
            lens: None,
        },
        WeaponName::Akm => AimView {
            sight: v(0.0, 0.0864, 0.039),
            window: [0.0068, 0.0068],
            distance: 0.13,
            time: 0.22,
            zoom: 0.24,
            kick: 0.4,
            reticle: Some(Reticle { size: 0.0022, dot: 0.3, ring: 0.0 }),
            lens: None,
        },
        WeaponName::Vityaz => AimView {
            sight: v(0.0, 0.0819, 0.029),
            window: [0.0068, 0.0068],
            distance: 0.13,
            time: 0.17,
            zoom: 0.24,
            kick: 0.4,
            reticle: Some(Reticle { size: 0.0022, dot: 0.3, ring: 0.0 }),
            lens: None,
        },
        WeaponName::Pp2000 => AimView {
            sight: v(0.0, 0.0849, 0.049),
            window: [0.0068, 0.0068],
            distance: 0.13,
            time: 0.14,
            zoom: 0.24,
            kick: 0.4,
            reticle: Some(Reticle { size: 0.0022, dot: 0.3, ring: 0.0 }),
            lens: None,
        },
        WeaponName::Saiga => AimView {
            sight: v(0.0, 0.1009, 0.054),
            window: [0.0068, 0.0068],
            distance: 0.15,
            time: 0.24,
            zoom: 0.18,
            kick: 0.4,
            reticle: Some(Reticle { size: 0.0022, dot: 0.3, ring: 0.0 }),
            lens: None,
        },
        WeaponName::Svch => AimView {
            sight: v(0.0, 0.0981, 0.2215),
            window: [0.011, 0.011],
            distance: 0.055,
            time: 0.31,
            zoom: 0.8,
            kick: 0.3,
            reticle: None,
            lens: Some(Lens { radius: 0.0185, etched: true }),
        },
    }
}

/// Вскинуто ли оружие к глазу.
#[derive(Clone, Debug, Default)]
pub struct Aim {
    progress: f64,
}

impl Aim {
    /// Отдаёт долю вскидки без сглаживания. `time`: сколько длится вскидка.
    pub fn step(&mut self, time: f64, wanted: bool, dt: f64) -> f64 {
        self.progress = clamp(self.progress + (if wanted { dt } else { -dt }) / time, 0.0, 1.0);
        self.progress
    }

    pub fn reset(&mut self) {
        self.progress = 0.0;
    }

    /// От 0 у бедра до 1 у глаза.
    pub fn value(&self) -> f64 {
        smooth(self.progress)
    }
}

/// Где держать оружие, чтобы мушка была перед глазом.
pub fn eye_place(view: &AimView) -> Vec3 {
    v(-view.sight.x, -view.sight.y, -view.distance - view.sight.z)
}

/// Где в окне прицела светится метка. Пусто, если ствол отвёрнут.
pub fn reticle_at(window: [f64; 2], center: Vec3, forward: Vec3, aim: f64) -> Option<Vec3> {
    if forward.z > -0.5 {
        return None;
    }
    let far = center.z / forward.z;
    let shift = |forward: f64, center: f64, limit: f64| clamp((forward * far - center) * aim, -limit, limit);
    Some(v(center.x + shift(forward.x, center.x, window[0]), center.y + shift(forward.y, center.y, window[1]), center.z))
}
