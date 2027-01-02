use crate::time_of_day::Sky;
use shared::js;
use shared::math::lerp;

type Color = [f64; 3];

fn mix(from: Color, to: Color, part: f64) -> Color {
    std::array::from_fn(|i| lerp(from[i], to[i], part))
}

fn scale(color: Color, amount: f64) -> Color {
    color.map(|channel| channel * amount)
}

fn tint(color: Color, by: Color) -> Color {
    std::array::from_fn(|i| color[i] * by[i])
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum WeatherKind {
    #[default]
    Clear,
    Cloud,
    Rain,
    Storm,
    Snow,
    Aurora,
}

impl WeatherKind {
    pub const ALL: [Self; 6] = [Self::Clear, Self::Cloud, Self::Rain, Self::Storm, Self::Snow, Self::Aurora];

    /// Имя в сохранении и в сообщениях сервера.
    pub fn key(self) -> &'static str {
        match self {
            Self::Clear => "clear",
            Self::Cloud => "cloud",
            Self::Rain => "rain",
            Self::Storm => "storm",
            Self::Snow => "snow",
            Self::Aurora => "aurora",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.key() == key)
    }

    /// Подпись на кнопке.
    pub fn title(self) -> &'static str {
        match self {
            Self::Clear => "Ясно",
            Self::Cloud => "Облачно",
            Self::Rain => "Дождь",
            Self::Storm => "Гроза",
            Self::Snow => "Снегопад",
            Self::Aurora => "Сияние",
        }
    }

    /// Дождь или гроза.
    pub fn is_rainy(self) -> bool {
        matches!(self, Self::Rain | Self::Storm)
    }
}

fn luminance([red, green, blue]: Color) -> f64 {
    red * 0.3 + green * 0.59 + blue * 0.11
}

/// Пасмурное мокрое небо.
fn rainy(preset: Sky, brightness: f64) -> Sky {
    let is_night = preset.night > 0.9;
    let is_low_sun = preset.elevation < 20.0;
    let level = brightness
        * if is_night {
            0.035
        } else if preset.night > 0.2 {
            0.3
        } else if is_low_sun {
            0.36
        } else {
            0.5
        };
    let gray = |color: Color| scale(color, level);
    Sky {
        wetness: 1.0,
        sun: scale(preset.sun, if is_night { 0.2 } else { 0.07 }),
        zenith: mix(preset.zenith, gray([0.72, 0.8, 0.92]), 0.9),
        horizon: mix(preset.horizon, gray([0.98, 1.02, 1.08]), if is_night { 0.5 } else { 0.9 }),
        glow: scale(preset.glow, 0.12),
        ambient_top: if is_night { preset.ambient_top } else { mix(preset.ambient_top, gray([0.98, 1.06, 1.2]), 0.8) },
        ambient_bottom: if is_night { preset.ambient_bottom } else { mix(preset.ambient_bottom, gray([0.5, 0.5, 0.5]), 0.6) },
        exposure: preset.exposure * if is_night { 1.05 } else { 1.12 },
        lit_windows: js::max(preset.lit_windows, 0.3),
        night: js::max(preset.night, if is_low_sun { 0.45 } else { 0.22 }),
        exposure_key: preset.exposure_key * 0.85,
        highlight_tint: [1.0; 3],
        shadow_tint: [0.95, 1.0, 1.07],
        ..preset
    }
}

fn cloudy(preset: Sky) -> Sky {
    let gray = luminance(preset.horizon);
    Sky {
        sun: scale(preset.sun, 0.5),
        glow: scale(preset.glow, 0.2),
        horizon: mix(preset.horizon, [gray * 0.92, gray * 0.98, gray * 1.06], 0.45),
        zenith: mix(preset.zenith, [gray * 0.42, gray * 0.5, gray * 0.64], 0.35),
        ..preset
    }
}

fn stormy(preset: Sky) -> Sky {
    let sky = rainy(preset, if preset.night > 0.9 { 0.8 } else { 0.46 });
    Sky {
        horizon: tint(sky.horizon, [0.86, 1.02, 1.04]),
        night: js::max(sky.night, 0.55),
        lit_windows: js::max(sky.lit_windows, 0.42),
        exposure_key: sky.exposure_key * 0.62,
        ..sky
    }
}

fn snowy(preset: Sky) -> Sky {
    let is_night = preset.night > 0.9;
    let gray = luminance(preset.horizon) * if is_night { 1.35 } else { 1.08 };
    let snow = scale([0.98, 1.0, 1.05], gray);
    Sky {
        sun: scale(preset.sun, if is_night { 0.3 } else { 0.1 }),
        glow: scale(preset.glow, 0.2),
        zenith: mix(preset.zenith, scale(snow, 0.85), 0.85),
        horizon: snow,
        ambient_top: mix(preset.ambient_top, scale(snow, 1.1), if is_night { 0.3 } else { 0.6 }),
        ambient_bottom: mix(preset.ambient_bottom, scale(snow, 0.7), 0.4),
        exposure: preset.exposure * if is_night { 1.0 } else { 1.3 },
        highlight_tint: if is_night { preset.highlight_tint } else { [1.0, 1.0, 1.03] },
        exposure_key: preset.exposure_key * if is_night { 1.0 } else { 1.35 },
        lit_windows: js::max(preset.lit_windows, 0.35),
        night: js::max(preset.night, 0.2),
        ..preset
    }
}

fn auroral(preset: Sky) -> Sky {
    let [red, green, blue] = scale(preset.ambient_top, 0.8);
    Sky {
        sun: scale(preset.sun, 0.4),
        zenith: mix(preset.zenith, [0.004, 0.012, 0.022], 0.7),
        horizon: mix(preset.horizon, [0.018, 0.05, 0.05], 0.6),
        ambient_top: [red, green + 0.03, blue + 0.018],
        ..preset
    }
}

fn change(sky: Sky, kind: WeatherKind) -> Sky {
    match kind {
        WeatherKind::Clear => sky,
        WeatherKind::Cloud => cloudy(sky),
        WeatherKind::Rain => rainy(sky, 1.0),
        WeatherKind::Storm => stormy(sky),
        WeatherKind::Snow => snowy(sky),
        WeatherKind::Aurora => auroral(sky),
    }
}

/// Небо по дороге от одного к другому: part от 0 до 1.
pub(super) fn between(from: &Sky, to: &Sky, part: f64) -> Sky {
    macro_rules! blend {
        ($blend:ident: $($field:ident)*; $mix:ident: $($color:ident)*) => {
            Sky { $($field: $blend(from.$field, to.$field, part),)* $($color: $mix(from.$color, to.$color, part),)* }
        };
    }
    blend! {
        lerp: azimuth elevation night lit_windows exposure exposure_key clouds winter wetness saturation autumn;
        mix: sun zenith horizon anti_sun_horizon glow ambient_top ambient_bottom highlight_tint shadow_tint
    }
}

/// Небо времени суток под погодой. is_drying: дождь только что кончился, земля ещё мокрая.
pub fn sky_under_weather(preset: Sky, kind: WeatherKind, is_drying: bool) -> Sky {
    let opposite = Sky { horizon: preset.anti_sun_horizon, ..preset };
    let sky = Sky { anti_sun_horizon: change(opposite, kind).horizon, ..change(preset, kind) };
    if !is_drying {
        return sky;
    }
    let highest = if preset.elevation > 30.0 { 31.0 } else { 99.0 };
    Sky { wetness: js::max(sky.wetness, 0.75), elevation: js::min(sky.elevation, highest), ..sky }
}
