//! Цвета неба и света для времён суток.

use gpu::scene::Uniforms;
use shared::math::Vec3;

/// Время суток, которое выбирает игрок.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TimeOfDay {
    Dawn,
    #[default]
    Day,
    Dusk,
    Autumn,
    White,
    Night,
    Winter,
    Frost,
}

/// Небо и свет. Погода и смена времени суток смешивают такие наборы между собой.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    /// направление на солнце или луну в градусах
    pub azimuth: f64,
    pub elevation: f64,
    pub sun: [f64; 3],
    pub zenith: [f64; 3],
    pub horizon: [f64; 3],
    pub anti_sun_horizon: [f64; 3],
    pub glow: [f64; 3],
    /// рассеянный свет сверху и снизу
    pub ambient_top: [f64; 3],
    pub ambient_bottom: [f64; 3],
    pub night: f64,
    /// доля горящих окон
    pub lit_windows: f64,
    pub exposure: f64,
    /// к какой яркости подстраивается экспозиция
    pub exposure_key: f64,
    pub clouds: f64,
    pub winter: f64,
    pub wetness: f64,
    pub highlight_tint: [f64; 3],
    pub shadow_tint: [f64; 3],
    pub saturation: f64,
    pub autumn: f64,
}

impl TimeOfDay {
    pub const ALL: [Self; 8] = [Self::Dawn, Self::Day, Self::Dusk, Self::Autumn, Self::White, Self::Night, Self::Winter, Self::Frost];

    /// Имя в адресе страницы и в сохранениях.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Dawn => "dawn",
            Self::Day => "day",
            Self::Dusk => "dusk",
            Self::Autumn => "autumn",
            Self::White => "white",
            Self::Night => "night",
            Self::Winter => "winter",
            Self::Frost => "frost",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|time| time.key() == key)
    }

    /// Подпись в меню.
    pub const fn title(self) -> &'static str {
        match self {
            Self::Dawn => "Рассвет",
            Self::Day => "День",
            Self::Dusk => "Закат",
            Self::Autumn => "Осень",
            Self::White => "Белая ночь",
            Self::Night => "Ночь",
            Self::Winter => "Зимний вечер",
            Self::Frost => "Зимний день",
        }
    }

    pub const fn sky(self) -> Sky {
        sky_of(self)
    }
}

const fn sky_of(time: TimeOfDay) -> Sky {
    match time {
        TimeOfDay::Dawn => Sky {
            azimuth: 58.,
            elevation: 6.5,
            sun: [6.6, 3.3, 1.6],
            zenith: [0.11, 0.27, 0.58],
            horizon: [1.16, 0.66, 0.46],
            anti_sun_horizon: [0.38, 0.48, 0.78],
            glow: [1.5, 0.74, 0.36],
            ambient_top: [0.28, 0.4, 0.72],
            ambient_bottom: [0.13, 0.12, 0.15],
            night: 0.,
            lit_windows: 0.05,
            exposure: 1.05,
            exposure_key: 0.34,
            clouds: 0.52,
            winter: 0.,
            wetness: 0.,
            highlight_tint: [1.05, 1., 0.93],
            shadow_tint: [0.92, 0.99, 1.11],
            saturation: 1.2,
            autumn: 0.,
        },
        TimeOfDay::Day => Sky {
            azimuth: 203.,
            elevation: 33.,
            sun: [6.3, 4.8, 2.9],
            zenith: [0.075, 0.2, 0.56],
            horizon: [0.56, 0.72, 0.92],
            anti_sun_horizon: [0.4, 0.6, 0.9],
            glow: [0.7, 0.52, 0.3],
            ambient_top: [0.31, 0.47, 0.8],
            ambient_bottom: [0.2, 0.19, 0.19],
            night: 0.,
            lit_windows: 0.,
            exposure: 0.67,
            exposure_key: 0.3,
            clouds: 0.5,
            winter: 0.,
            wetness: 0.,
            highlight_tint: [1.02, 1., 0.97],
            shadow_tint: [0.95, 1., 1.07],
            saturation: 1.3,
            autumn: 0.,
        },
        TimeOfDay::Dusk => Sky {
            azimuth: 287.,
            elevation: 8.5,
            sun: [7.8, 3.05, 0.9],
            zenith: [0.05, 0.2, 0.4],
            horizon: [1.15, 0.54, 0.24],
            anti_sun_horizon: [0.3, 0.4, 0.66],
            glow: [1.9, 0.72, 0.2],
            ambient_top: [0.26, 0.37, 0.6],
            ambient_bottom: [0.13, 0.12, 0.18],
            night: 0.,
            lit_windows: 0.1,
            exposure: 0.95,
            exposure_key: 0.28,
            clouds: 0.46,
            winter: 0.,
            wetness: 0.,
            highlight_tint: [1.06, 1., 0.9],
            shadow_tint: [0.9, 0.98, 1.12],
            saturation: 1.2,
            autumn: 0.,
        },
        TimeOfDay::Autumn => Sky {
            azimuth: 236.,
            elevation: 19.,
            sun: [6.2, 4., 2.05],
            zenith: [0.08, 0.2, 0.5],
            horizon: [0.86, 0.72, 0.56],
            anti_sun_horizon: [0.42, 0.52, 0.74],
            glow: [1.2, 0.72, 0.3],
            ambient_top: [0.3, 0.42, 0.74],
            ambient_bottom: [0.16, 0.14, 0.15],
            night: 0.,
            lit_windows: 0.03,
            exposure: 0.76,
            exposure_key: 0.3,
            clouds: 0.47,
            winter: 0.,
            wetness: 0.,
            highlight_tint: [1.05, 1., 0.94],
            shadow_tint: [0.95, 0.99, 1.08],
            saturation: 1.16,
            autumn: 1.,
        },
        TimeOfDay::White => Sky {
            azimuth: 338.,
            elevation: 2.6,
            sun: [2.7, 1.2, 0.8],
            zenith: [0.11, 0.31, 0.6],
            horizon: [1., 0.7, 0.64],
            anti_sun_horizon: [0.36, 0.5, 0.76],
            glow: [1.2, 0.52, 0.36],
            ambient_top: [0.32, 0.46, 0.76],
            ambient_bottom: [0.12, 0.13, 0.2],
            night: 0.3,
            lit_windows: 0.14,
            exposure: 1.15,
            exposure_key: 0.38,
            clouds: 0.5,
            winter: 0.,
            wetness: 0.,
            highlight_tint: [1.04, 1., 0.98],
            shadow_tint: [0.91, 0.99, 1.12],
            saturation: 1.22,
            autumn: 0.,
        },
        TimeOfDay::Night => Sky {
            azimuth: 205.,
            elevation: 34.,
            sun: [0.07, 0.11, 0.23],
            zenith: [0.004, 0.013, 0.05],
            horizon: [0.06, 0.05, 0.062],
            anti_sun_horizon: [0.04, 0.043, 0.075],
            glow: [0.02, 0.03, 0.06],
            ambient_top: [0.026, 0.047, 0.11],
            ambient_bottom: [0.021, 0.026, 0.042],
            night: 1.,
            lit_windows: 0.6,
            exposure: 1.3,
            exposure_key: 0.12,
            clouds: 0.48,
            winter: 0.,
            wetness: 0.,
            highlight_tint: [1.07, 1., 0.9],
            shadow_tint: [0.88, 0.97, 1.18],
            saturation: 1.24,
            autumn: 0.,
        },
        TimeOfDay::Winter => Sky {
            azimuth: 205.,
            elevation: 32.,
            sun: [0.09, 0.13, 0.25],
            zenith: [0.006, 0.017, 0.06],
            horizon: [0.07, 0.062, 0.08],
            anti_sun_horizon: [0.05, 0.055, 0.09],
            glow: [0.03, 0.03, 0.06],
            ambient_top: [0.024, 0.038, 0.09],
            ambient_bottom: [0.024, 0.023, 0.03],
            night: 1.,
            lit_windows: 0.62,
            exposure: 1.1,
            exposure_key: 0.13,
            clouds: 0.42,
            winter: 1.,
            wetness: 0.,
            highlight_tint: [1.07, 1., 0.92],
            shadow_tint: [0.89, 0.97, 1.17],
            saturation: 1.2,
            autumn: 0.,
        },
        TimeOfDay::Frost => Sky {
            azimuth: 198.,
            elevation: 9.,
            sun: [5.4, 3.35, 1.85],
            zenith: [0.09, 0.22, 0.55],
            horizon: [0.9, 0.77, 0.74],
            anti_sun_horizon: [0.4, 0.56, 0.86],
            glow: [1.3, 0.78, 0.46],
            ambient_top: [0.27, 0.4, 0.8],
            ambient_bottom: [0.17, 0.2, 0.29],
            night: 0.,
            lit_windows: 0.08,
            exposure: 0.62,
            exposure_key: 0.36,
            clouds: 0.4,
            winter: 1.,
            wetness: 0.,
            highlight_tint: [1.04, 1., 0.95],
            shadow_tint: [0.94, 0.99, 1.1],
            saturation: 1.12,
            autumn: 0.,
        },
    }
}

impl Sky {
    /// Цвета под именами, какими их ждут шейдеры.
    pub const fn colors(&self) -> [(&'static str, [f64; 3]); 7] {
        [
            ("uSunC", self.sun),
            ("uZen", self.zenith),
            ("uHor", self.horizon),
            ("uHr2", self.anti_sun_horizon),
            ("uGlow", self.glow),
            ("uAmbT", self.ambient_top),
            ("uAmbB", self.ambient_bottom),
        ]
    }

    /// Ставит цвета неба в общие значения шейдеров.
    pub fn load_colors(&self, shared: &Uniforms) {
        for (name, color) in self.colors() {
            shared.set(name, Vec3::from(color));
        }
    }
}
