use crate::film_look::FilmLook;
use crate::time_of_day::Sky;
use gpu::scene::TextureKey;
use shared::js;
use shared::math::lerp;

/// Сглаживание краёв.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Smoothing {
    None,
    /// четыре точки видеокарты на каждую точку кадра
    #[default]
    Samples,
    /// по прошлым кадрам
    Temporal,
}

/// Чего от обработки кадра хотят настройки графики. Целые ступени те же, что в меню.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PostSettings {
    pub smoothing: Smoothing,
    /// доля точек кадра, которую рисуют при сглаживании по прошлым кадрам
    pub upscale: f64,
    pub sharpness: f64,
    /// затенение углов: 0 нет, 1 простое, 2 точное
    pub occlusion: u8,
    /// отражённый свет: работает ступень 2
    pub indirect_light: u8,
    /// лучи солнца: 0 нет, 1 есть, 2 густые
    pub shafts: u8,
    /// 0 нет, 1 вода, 2 вода и лужи, 3 всё блестящее
    pub reflections: u8,
    pub bloom: f64,
    /// блики и лучи у огней
    pub has_flare: bool,
    /// размытие в движении
    pub motion_blur: f64,
    /// зерно и виньетка
    pub lens: f64,
    /// экспозиция в ступенях
    pub exposure: f64,
    pub saturation: f64,
    pub contrast: f64,
    pub warmth: f64,
    /// средний уровень на настоящей видеокарте: сглаживание и затенение проще
    pub is_middle: bool,
    /// картинку рисует своё кольцо города: отражение держат маленьким, пока его не просят
    pub is_city_graphics: bool,
}

impl PostSettings {
    /// Значения меню для уровня качества от 0 до 3.
    pub fn for_level(level: usize) -> Self {
        let pick = |values: [f64; 4]| values[level];
        let step = |values: [u8; 4]| values[level];
        Self {
            smoothing: if level < 2 { Smoothing::Samples } else { Smoothing::Temporal },
            upscale: pick([0.7, 0.75, 0.85, 1.]),
            sharpness: pick([0., 0.4, 0.5, 0.5]),
            occlusion: step([1, 1, 2, 2]),
            indirect_light: step([1, 1, 1, 2]),
            shafts: step([0, 1, 1, 2]),
            reflections: step([0, 1, 2, 3]),
            bloom: 1.,
            has_flare: level > 1,
            motion_blur: pick([0., 0., 0., 1.]),
            lens: pick([0.3, 0.3, 0.4, 0.6]),
            exposure: 0.,
            saturation: 1.,
            contrast: 1.,
            warmth: 0.,
            is_middle: false,
            is_city_graphics: false,
        }
    }
}

/// Размер кадра и насколько его можно упростить.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameSize {
    pub width: u32,
    pub height: u32,
    /// ступень качества: 0, 1, 2
    pub tier: usize,
    /// видеокарта не успевает: без отражений экрана, затенения и сглаживания точками
    pub is_low: bool,
    /// во сколько раз уменьшен кадр, чтобы успевать
    pub scale: f64,
}

/// Что кадр передаёт в обработку: экспозиция, оттенки, сияние.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grade {
    pub exposure: f64,
    pub highlight_tint: [f64; 3],
    pub shadow_tint: [f64; 3],
    pub saturation: f64,
    /// картинка 1 на 1 с подстроенной экспозицией
    pub adapted: Option<TextureKey>,
    pub night: f64,
    pub has_shafts: bool,
    pub has_sun: bool,
    pub shaft_strength: f64,
    pub lamp_strength: f64,
    pub bloom_threshold: f64,
    pub bloom_strength: f64,
    pub film: FilmLook,
}

impl Grade {
    /// Оттенки и сила света от неба. sun_height: высота солнца в его направлении, is_strained: видеокарта совсем не
    /// успевает, лучей не будет.
    pub fn of_sky(sky: &Sky, sun_height: f64, film: FilmLook, adapted: TextureKey, is_strained: bool) -> Self {
        let low_sun = js::max(0., 1. - sun_height * 2.2);
        Self {
            exposure: sky.exposure,
            highlight_tint: sky.highlight_tint,
            shadow_tint: sky.shadow_tint,
            saturation: sky.saturation,
            adapted: Some(adapted),
            night: sky.night,
            has_shafts: !is_strained,
            has_sun: sky.night < 0.6 && sky.wetness < 0.5,
            shaft_strength: (0.0005 + low_sun * 0.0014) * (1. - sky.wetness * 0.8) * (1. - sky.winter * 0.45),
            lamp_strength: 1. + sky.wetness * 0.2 + sky.winter * 0.4,
            bloom_threshold: 1.7 / sky.exposure,
            bloom_strength: lerp(0.1, 0.16, sky.night),
            film,
        }
    }
}
