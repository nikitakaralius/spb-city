use shared::js;
use std::ops::Index;

/// Раздел окна графики.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingGroup {
    Picture,
    Light,
    Water,
    City,
    Camera,
}

impl SettingGroup {
    pub fn label(self) -> &'static str {
        match self {
            Self::Picture => "Картинка",
            Self::Light => "Свет",
            Self::Water => "Вода и погода",
            Self::City => "Город",
            Self::Camera => "Камера",
        }
    }
}

/// Из чего выбирают.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Choice {
    Options(&'static [&'static str]),
    Range { from: f64, to: f64, step: f64 },
}

#[derive(Clone, Copy, Debug)]
pub struct SettingInfo {
    /// под этим именем настройка хранится у игрока
    pub key: &'static str,
    pub label: &'static str,
    pub choice: Choice,
    /// значения для четырёх уровней качества
    presets: [f64; LEVELS],
    pub group: SettingGroup,
}

pub const LEVELS: usize = 4;

macro_rules! choice {
    ($from:literal to $to:literal by $step:literal) => {
        Choice::Range { from: $from, to: $to, step: $step }
    };
    ($($option:literal)|+) => {
        Choice::Options(&[$($option),+])
    };
}

macro_rules! settings {
    ($($group:ident { $($name:ident $key:literal $label:literal ($($choice:tt)+) $presets:expr;)+ })+) => {
        /// Настройка графики. Порядок как в окне настроек.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Setting {
            $($(#[doc = $label] $name,)+)+
        }

        const INFO: &[(Setting, SettingInfo)] = &[$($((
            Setting::$name,
            SettingInfo { key: $key, label: $label, choice: choice!($($choice)+), presets: $presets, group: SettingGroup::$group },
        ),)+)+];
    };
}

settings! {
    Picture {
        Resolution "res" "Чёткость" (0.5 to 2. by 0.05) [1., 1.25, 1.5, 1.75];
        Smoothing "aa" "Сглаживание" ("нет" | "обычное" | "временное") [1., 1., 2., 2.];
        FrameScale "ups" "Точность кадра" (0.5 to 1. by 0.05) [0.7, 0.75, 0.85, 1.];
        Sharpness "sharp" "Резкость" (0. to 1. by 0.05) [0., 0.4, 0.5, 0.5];
        FrameLimit "fps" "Предел кадров" ("30" | "60" | "нет") [1., 1., 2., 2.];
    }
    Light {
        Shadows "shadow" "Тени" ("нет" | "простые" | "чёткие" | "мягкие") [1., 2., 2., 3.];
        CornerShade "ao" "Затенение в углах" ("нет" | "простое" | "точное") [1., 1., 2., 2.];
        IndirectLight "gi" "Отражённый свет" ("нет" | "простой" | "полный") [1., 1., 1., 2.];
        SunShafts "shafts" "Лучи солнца" ("нет" | "есть" | "густые") [0., 1., 1., 2.];
    }
    Water {
        Mirrors "refl" "Отражения" ("нет" | "вода" | "вода и лужи" | "всё блестящее") [0., 1., 2., 3.];
        Waves "water" "Волны" ("простые" | "с пеной" | "полные") [0., 1., 2., 2.];
        Clouds "clouds" "Облака" ("простые" | "объёмные") [0., 0., 1., 1.];
    }
    City {
        Materials "mat" "Материалы" ("простые" | "с рельефом" | "глубокие") [0., 1., 2., 2.];
        Trees "trees" "Деревья и трава" ("простые" | "средние" | "густые") [0., 1., 2., 2.];
        Lights "lights" "Огни города" ("простые" | "с ореолами" | "все") [0., 1., 2., 2.];
        Crowd "crowd" "Люди и машины" (0. to 1.5 by 0.1) [1., 1., 1., 1.];
        Props "phys" "Предметы и ткань" ("мало" | "много") [0., 1., 1., 1.];
        Reach "dist" "Дальность" (0.4 to 1.5 by 0.1) [0.5, 0.8, 1., 1.2];
    }
    Camera {
        Bloom "bloom" "Свечение" (0. to 2. by 0.1) [1., 1., 1., 1.];
        Flare "flare" "Блики и лучи у огней" ("нет" | "есть") [0., 0., 1., 1.];
        MotionBlur "mblur" "Размытие в движении" ("нет" | "есть") [0., 0., 0., 1.];
        Film "film" "Плёнка" ("нет" | "слайд" | "осень" | "лёд" | "открытка" | "проявка" | "ч/б" | "нуар") [0., 0., 0., 0.];
        Lens "lens" "Зерно и виньетка" (0. to 1. by 0.1) [0.3, 0.3, 0.4, 0.6];
        Exposure "ev" "Экспозиция" (-2. to 2. by 0.1) [0., 0., 0., 0.];
        Saturation "sat" "Насыщенность" (0.4 to 1.6 by 0.05) [1., 1., 1., 1.];
        Contrast "con" "Контраст" (0.7 to 1.3 by 0.05) [1., 1., 1., 1.];
        Warmth "warm" "Теплота" (-1. to 1. by 0.1) [0., 0., 0., 0.];
        FieldOfView "fov" "Угол обзора" (0.75 to 1.4 by 0.05) [1., 1., 1., 1.];
        LookSpeed "sens" "Скорость взгляда" (0.3 to 3. by 0.1) [1., 1., 1., 1.];
        LookDirection "inv" "Осмотр на телефоне" ("за пальцем" | "наоборот") [0., 0., 0., 0.];
    }
}

const COUNT: usize = INFO.len();

/// Чего нет в игре, пока её не попросили о полных эффектах.
const EXTRA_EFFECTS: [Setting; 6] = [Setting::Clouds, Setting::Bloom, Setting::Flare, Setting::SunShafts, Setting::Mirrors, Setting::Lens];

pub const LEVEL_NAMES: [&str; LEVELS] = ["лёгкая", "средняя", "высокая", "кино"];

impl Setting {
    pub fn all() -> impl Iterator<Item = Self> {
        INFO.iter().map(|&(setting, _)| setting)
    }

    pub fn find(key: &str) -> Option<Self> {
        INFO.iter().find(|(_, info)| info.key == key).map(|&(setting, _)| setting)
    }

    pub fn info(self) -> &'static SettingInfo {
        &INFO[self as usize].1
    }

    pub fn accepts(self, value: f64) -> bool {
        value.is_finite()
            && match self.info().choice {
                Choice::Options(options) => value.fract() == 0. && value >= 0. && value < options.len() as f64,
                Choice::Range { from, to, .. } => value >= from && value <= to,
            }
    }

    /// Без чего настройка ничего не меняет: другая настройка, её значение и пояснение.
    pub fn needs(self) -> Option<(Setting, f64, &'static str)> {
        (self == Self::FrameScale).then_some((Self::Smoothing, 2., "работает с временным сглаживанием"))
    }

    /// С какого значения настройка тяжёлая.
    pub fn heavy_from(self) -> Option<f64> {
        match self {
            Self::Resolution | Self::Clouds => Some(1.),
            Self::CornerShade | Self::IndirectLight | Self::SunShafts | Self::Mirrors | Self::Trees | Self::Materials => Some(2.),
            Self::Shadows => Some(3.),
            _ => None,
        }
    }
}

/// Где запущена игра: от этого зависят значения по умолчанию.
#[derive(Clone, Copy, Debug)]
pub struct SettingsHome {
    pub is_mobile: bool,
    /// облака, свечение, блики, лучи, отражения и зерно по умолчанию как в уровнях, а не выключены
    pub has_full_effects: bool,
    /// точек экрана на точку окна
    pub pixel_ratio: f64,
}

/// Настройки графики: что выбрал игрок поверх значений уровня.
#[derive(Clone, Debug)]
pub struct GraphicsSettings {
    values: [f64; COUNT],
    chosen: [Option<f64>; COUNT],
    presets: [[f64; LEVELS]; COUNT],
    pub pixel_ratio: f64,
    pub has_full_effects: bool,
}

impl Index<Setting> for GraphicsSettings {
    type Output = f64;

    fn index(&self, setting: Setting) -> &f64 {
        &self.values[setting as usize]
    }
}

impl GraphicsSettings {
    pub fn new(home: SettingsHome, level: usize) -> Self {
        let mut presets = [[0.; LEVELS]; COUNT];
        for (preset, (setting, info)) in presets.iter_mut().zip(INFO) {
            if home.has_full_effects || !EXTRA_EFFECTS.contains(setting) {
                *preset = info.presets;
            }
        }
        if home.is_mobile {
            presets[Setting::Resolution as usize][0] = 1.75;
        }
        let mut settings = Self {
            values: [0.; COUNT],
            chosen: [None; COUNT],
            presets,
            pixel_ratio: home.pixel_ratio,
            has_full_effects: home.has_full_effects,
        };
        settings.apply_level(level);
        settings
    }

    pub fn preset(&self, setting: Setting, level: usize) -> f64 {
        self.presets[setting as usize][level]
    }

    /// Значения уровня, кроме выбранного игроком.
    pub fn apply_level(&mut self, level: usize) {
        for at in 0..COUNT {
            self.values[at] = self.chosen[at].unwrap_or(self.presets[at][level]);
        }
    }

    /// Выбор игрока. false: такого значения у настройки нет.
    pub fn choose(&mut self, setting: Setting, value: f64, level: usize) -> bool {
        if !setting.accepts(value) {
            return false;
        }
        let preset = self.preset(setting, level);
        let usual = if setting == Setting::Resolution { js::min(self.pixel_ratio, preset) } else { preset };
        let at = setting as usize;
        self.chosen[at] = (value != usual).then_some(value);
        self.values[at] = self.chosen[at].unwrap_or(preset);
        true
    }

    pub fn is_chosen(&self, setting: Setting) -> bool {
        self.chosen[setting as usize].is_some()
    }

    pub fn reset(&mut self, setting: Setting, level: usize) {
        self.chosen[setting as usize] = None;
        self.apply_level(level);
    }

    pub fn reset_all(&mut self, level: usize) {
        self.chosen = [None; COUNT];
        self.apply_level(level);
    }

    /// Забывает выбор там, где уровни отличаются: после смены уровня он должен стать виден.
    pub fn reset_for_level(&mut self, level: usize) {
        for (chosen, presets) in self.chosen.iter_mut().zip(&self.presets) {
            if presets.iter().any(|preset| *preset != presets[0]) {
                *chosen = None;
            }
        }
        self.apply_level(level);
    }

    /// Что сохранить у игрока.
    pub fn chosen(&self) -> impl Iterator<Item = (&'static str, f64)> {
        INFO.iter().zip(&self.chosen).filter_map(|((_, info), chosen)| Some((info.key, (*chosen)?)))
    }

    /// Возвращает сохранённое; незнакомое и негодное пропускает.
    pub fn restore<'a>(&mut self, saved: impl IntoIterator<Item = (&'a str, f64)>, level: usize) {
        self.chosen = [None; COUNT];
        for (key, value) in saved {
            if let Some(setting) = Setting::find(key).filter(|setting| setting.accepts(value)) {
                self.chosen[setting as usize] = Some(value);
            }
        }
        self.apply_level(level);
    }

    /// Точек картинки на точку окна.
    pub fn render_pixel_ratio(&self) -> f64 {
        self.chosen[Setting::Resolution as usize].unwrap_or_else(|| js::min(self.pixel_ratio, self[Setting::Resolution]))
    }
}
