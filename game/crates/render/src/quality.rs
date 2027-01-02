use crate::device::Device;
use crate::post::{FrameSize, PostSettings, Smoothing};
use crate::settings::{GraphicsSettings, Setting};
use shared::js;

/// Насколько беречь слабое устройство. Ступень растёт после падений.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Care {
    pub step: usize,
    /// множитель дальности подробных плиток
    pub reach: f64,
    pub pixel_budget: f64,
    pub shadow_map_size: u32,
    pub crowd: f64,
    pub landmark_reach: f64,
    /// слабое устройство: упрощённые материалы и тени
    pub is_weak: bool,
    /// устройство средней силы
    pub is_middling: bool,
    /// город уже показан
    pub is_playing: bool,
}

impl Care {
    pub const STEPS: usize = 3;

    pub fn new(step: usize) -> Self {
        let [reach, pixel_budget, crowd, landmark_reach] = [[1., 1., 1., 1.], [0.62, 0.4, 0.6, 0.7], [0.45, 0.27, 0., 0.45]][step];
        let shadow_map_size = [1024, 512, 256][step];
        Self { step, reach, pixel_budget, shadow_map_size, crowd, landmark_reach, is_weak: false, is_middling: false, is_playing: false }
    }

    pub fn weaken(&mut self) {
        (self.is_weak, self.is_middling) = (true, false);
        self.reach = js::min(self.reach, 0.8);
        self.crowd = js::min(self.crowd, 0.48);
        self.pixel_budget = js::min(self.pixel_budget, 0.6);
        self.landmark_reach = js::min(self.landmark_reach, 0.7);
    }

    /// Устройство оказалось не таким слабым.
    pub fn recover(&mut self) {
        let Self { reach, pixel_budget, crowd, landmark_reach, .. } = Self::new(self.step);
        *self = Self { reach, pixel_budget, crowd, landmark_reach, is_weak: false, ..*self };
    }
}

/// Ступени чёткости телефона, от самой резкой.
pub const MOBILE_RESOLUTION_STEPS: [f64; 10] = [1.143, 1., 0.93, 0.86, 0.79, 0.72, 0.66, 0.6, 0.55, 0.5];

const MOBILE_START_STEP: usize = 5;
const MOBILE_SLOW_STEP: usize = 7;

/// Доля чёткости до первых замеров.
pub fn first_resolution_scale(is_mobile: bool, level: usize, is_weak: bool) -> f64 {
    if is_mobile && level == 0 { MOBILE_RESOLUTION_STEPS[if is_weak { MOBILE_SLOW_STEP } else { MOBILE_START_STEP }] } else { 1. }
}

/// Всё, что решает, насколько подробно рисовать.
#[derive(Clone, Debug)]
pub struct Graphics {
    pub device: Device,
    pub care: Care,
    pub settings: GraphicsSettings,
    /// выбранный уровень, от 0 до 3
    pub requested: usize,
    /// 0: работает, 1: экономия, 2: без теней
    pub economy: u8,
    /// доля чёткости, которую подбирает регулятор
    pub resolution_scale: f64,
    /// уровень подбирает регулятор, а не игрок
    pub is_auto: bool,
    /// для взгляда на дальние стены лёгким шейдером, м; меньше нуля: всегда
    pub far_walls: f64,
    /// то же для земли
    pub far_ground: f64,
    /// плоская сцена для слабых телефонов
    pub is_lean: bool,
    starts_weak: bool,
}

impl Graphics {
    pub fn new(device: Device, care: Care, mut settings: GraphicsSettings, requested: usize) -> Self {
        settings.apply_level(requested);
        Self {
            device,
            care,
            settings,
            requested,
            economy: if care.is_weak && requested == 0 { 2 } else { 0 },
            resolution_scale: first_resolution_scale(device.is_mobile, requested, care.is_weak),
            is_auto: false,
            far_walls: 260.,
            far_ground: -1.,
            is_lean: false,
            starts_weak: device.is_mobile && care.is_weak,
        }
    }

    /// Уровень, по которому выбирают шейдеры и проходы: выше второго он не различается.
    pub fn level(&self) -> usize {
        self.requested.min(2)
    }

    /// Меняет уровень. Дальше надо сбросить счёт кадров, размер картин теней и картинки: `Stage::resize`.
    pub fn apply(&mut self, requested: usize, resolution_scale: Option<f64>) {
        self.requested = requested;
        self.settings.apply_level(requested);
        self.resolution_scale =
            resolution_scale.unwrap_or_else(|| first_resolution_scale(self.device.is_mobile, requested, self.care.is_weak));
        self.economy = if self.is_weak_and_low() { 2 } else { 0 };
    }

    pub fn is_weak_and_low(&self) -> bool {
        self.care.is_weak && self.level() == 0
    }

    /// Компьютер, который не тянет полную картинку.
    pub fn is_light_desktop(&self) -> bool {
        !self.device.is_mobile && self.level() < 2 && (self.device.is_integrated || self.economy > 0)
    }

    pub fn is_low_mobile(&self) -> bool {
        self.device.is_mobile && self.level() == 0
    }

    /// Компьютер со своей видеокартой на среднем уровне.
    pub fn is_middle_desktop(&self) -> bool {
        self.level() == 1 && !self.device.is_mobile && !self.device.is_integrated && self.economy == 0
    }

    /// Тени без мягких краёв: слабый телефон.
    pub fn has_simple_shadows(&self) -> bool {
        self.starts_weak && self.settings[Setting::Shadows] < 1.5 && self.settings[Setting::IndirectLight] < 1.5
    }

    pub fn shadow_map_size(&self) -> u32 {
        if self.level() > 0 || !self.device.is_mobile { 2048 } else { self.care.shadow_map_size }
    }

    /// Размер картинки для окна такого размера.
    pub fn frame_size(&self, width: f64, height: f64) -> (u32, u32) {
        let mut ratio = self.settings.render_pixel_ratio();
        if self.device.is_mobile {
            ratio = js::min(js::min(ratio, self.settings.pixel_ratio), 2.);
        }
        let budget = if self.device.is_mobile { 2_600_000. * self.care.pixel_budget } else { 13_000_000. };
        ratio *= js::min(1., (budget / (width * height * ratio * ratio)).sqrt())
            * if self.settings[Setting::Smoothing] > 1. { 1. } else { self.resolution_scale };
        let whole = |size: f64| js::int32(size * ratio).max(2) as u32;
        (whole(width), whole(height))
    }

    /// Размер картинки для обработки кадра.
    pub fn post_size(&self, (width, height): (u32, u32)) -> FrameSize {
        FrameSize { width, height, tier: self.level(), is_low: self.economy > 0, scale: self.resolution_scale }
    }

    /// Настройки игрока для обработки кадра.
    pub fn post_settings(&self) -> PostSettings {
        let value = |setting| self.settings[setting];
        let step = |setting| value(setting) as u8;
        PostSettings {
            smoothing: match step(Setting::Smoothing) {
                0 => Smoothing::None,
                1 => Smoothing::Samples,
                _ => Smoothing::Temporal,
            },
            upscale: value(Setting::FrameScale),
            sharpness: value(Setting::Sharpness),
            occlusion: step(Setting::CornerShade),
            indirect_light: step(Setting::IndirectLight),
            shafts: step(Setting::SunShafts),
            reflections: step(Setting::Mirrors),
            bloom: value(Setting::Bloom),
            has_flare: value(Setting::Flare) > 0.,
            motion_blur: value(Setting::MotionBlur),
            lens: value(Setting::Lens),
            exposure: value(Setting::Exposure),
            saturation: value(Setting::Saturation),
            contrast: value(Setting::Contrast),
            warmth: value(Setting::Warmth),
            is_middle: self.is_middle_desktop(),
            is_city_graphics: !self.settings.has_full_effects,
        }
    }

    /// Плоская сцена включается вместе с самым слабым уровнем и уходит с ним. true: переключилась.
    pub fn choose_lean(&mut self) -> bool {
        let is_lean = if self.is_lean { self.level() == 0 } else { self.is_weak_and_low() };
        std::mem::replace(&mut self.is_lean, is_lean) != is_lean
    }

    /// Землю вдали рисует лёгкий шейдер, пока она сухая и зелёная.
    pub fn choose_far_ground(&mut self, wet: f64, autumn: f64) {
        self.far_ground = if self.far_walls > 1e8 {
            1e9
        } else if wet < 0.01 && !(autumn > 0.01 && self.far_walls > 0.) {
            -1.
        } else if self.far_walls < 0. {
            60.
        } else {
            1e9
        };
    }
}
