use super::settings::{FrameSize, PostSettings, Smoothing};
use super::uniforms::{PostUniforms, size_and_dot};
use gpu::scene::{DepthKind, PixelFormat, Sampling, Store, TargetKey, TargetOptions, TextureKey, Uniform, UniformValue, Uniforms};
use shared::js;
use shared::math::Vec2;

/// Размеры кадра и счётчик накопления.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub output: [u32; 2],
    /// сколько точек рисуется на самом деле
    pub render: [u32; 2],
    pub is_temporal: bool,
    pub has_simple_bloom: bool,
    /// сколько ещё кадров не доверять прошлым
    pub reset: u32,
    pub index: u32,
    pub tier: usize,
    pub is_low: bool,
}

impl Default for Frame {
    fn default() -> Self {
        Self { output: [2; 2], render: [2; 2], is_temporal: false, has_simple_bloom: false, reset: 1, index: 0, tier: 0, is_low: false }
    }
}

/// Во сколько раз меньше кадра ступени свечения.
const SIMPLE_BLOOM: &[u32] = &[4, 16, 16];
const WIDE_BLOOM: &[u32] = &[2, 4, 8, 16, 32];

/// Какие картинки нужны настройкам: расчёт без видеокарты.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub output: [u32; 2],
    pub render: [u32; 2],
    pub is_temporal: bool,
    pub has_simple_bloom: bool,
    pub is_smooth: bool,
    /// кадр хранится тремя числами в 11 битах, иначе в половинных
    pub is_small_scene: bool,
    pub reflection: [u32; 2],
    pub has_occlusion: bool,
    pub has_occlusion_blur: bool,
    pub bloom: Vec<[u32; 2]>,
}

/// Размер картинки: не меньше двух точек.
fn at_least_two(size: [f64; 2]) -> [u32; 2] {
    size.map(|side| js::max(2., side.trunc()) as u32)
}

pub(super) fn shrink([width, height]: [u32; 2], times: u32) -> [u32; 2] {
    at_least_two([f64::from(width) / f64::from(times), f64::from(height) / f64::from(times)])
}

impl Plan {
    pub fn new(size: &FrameSize, settings: &PostSettings) -> Self {
        let output = [size.width, size.height];
        let is_temporal = settings.smoothing == Smoothing::Temporal;
        let scale = if is_temporal { js::max(0.5, settings.upscale * size.scale) } else { 1. };
        let render = output.map(|side| js::max(2., js::round(f64::from(side) * scale)) as u32);
        let is_smooth = !size.is_low && settings.smoothing == Smoothing::Samples;
        let has_simple_bloom = size.tier < 2 && !settings.has_flare;
        let divisors = if has_simple_bloom { SIMPLE_BLOOM } else { WIDE_BLOOM };
        let has_reflection = (!settings.is_city_graphics && size.tier > 0) || settings.reflections > 0;
        let has_occlusion = settings.occlusion > 0 && !size.is_low;
        Self {
            output,
            render,
            is_temporal,
            has_simple_bloom,
            is_smooth,
            is_small_scene: !is_temporal && (is_smooth || settings.reflections < 2),
            reflection: if has_reflection { shrink(render, 2) } else { [2; 2] },
            has_occlusion,
            has_occlusion_blur: has_occlusion && (size.tier > 1 || settings.occlusion > 1 || is_temporal),
            bloom: if settings.bloom > 0. { divisors.iter().map(|&times| shrink(output, times)).collect() } else { Vec::new() },
        }
    }
}

pub(super) const HALF: TargetOptions = TargetOptions {
    format: PixelFormat::Rgba16F,
    sampling: Sampling::LINEAR,
    depth: DepthKind::None,
    is_smooth: false,
    has_mips: false,
    shape: gpu::scene::Shape::Flat,
};
pub(super) const HALF_NEAREST: TargetOptions = TargetOptions { sampling: Sampling::NEAREST, ..HALF };
pub(super) const SMALL: TargetOptions = TargetOptions { format: PixelFormat::Rg11B10F, ..HALF };
const OCCLUSION: TargetOptions = TargetOptions { format: PixelFormat::Rg16F, ..HALF };

/// Картинки проходов. Каких нет, те эффекту сейчас не нужны.
#[derive(Debug, Default)]
pub struct Targets {
    pub scene: Option<TargetKey>,
    pub reflection: Option<TargetKey>,
    pub occlusion: Option<TargetKey>,
    pub occlusion_blur: Option<TargetKey>,
    pub shaft: Option<TargetKey>,
    pub shaft_blur: Option<TargetKey>,
    pub screen_reflection: Option<TargetKey>,
    pub indirect_trace: Option<TargetKey>,
    pub indirect: Option<TargetKey>,
    pub indirect_blur: Option<TargetKey>,
    pub mix: Option<TargetKey>,
    pub history: Option<TargetKey>,
    pub resolved: Option<TargetKey>,
    pub effects: Option<TargetKey>,
    pub star: Option<TargetKey>,
    pub bloom: Vec<TargetKey>,
}

/// Картинка заводится, когда впервые понадобилась.
pub(super) fn ensure(slot: &mut Option<TargetKey>, store: &mut Store, size: [u32; 2], options: TargetOptions) -> TargetKey {
    *slot.get_or_insert_with(|| store.add_target(size[0], size[1], options))
}

pub(super) fn color_of(store: &Store, target: TargetKey) -> TextureKey {
    store[target].color
}

/// Одна точка картинки в долях её размера.
pub(super) fn dot_of(store: &Store, target: TargetKey) -> Vec2 {
    let target = &store[target];
    dot([target.width(), target.height()])
}

pub(super) fn dot([width, height]: [u32; 2]) -> Vec2 {
    Vec2::new(1. / f64::from(width), 1. / f64::from(height))
}

impl Targets {
    fn clear(&mut self, store: &mut Store) {
        let old = std::mem::take(self);
        let single = [
            old.scene,
            old.reflection,
            old.occlusion,
            old.occlusion_blur,
            old.shaft,
            old.shaft_blur,
            old.screen_reflection,
            old.indirect_trace,
            old.indirect,
            old.indirect_blur,
            old.mix,
            old.history,
            old.resolved,
            old.effects,
            old.star,
        ];
        for target in single.into_iter().flatten().chain(old.bloom) {
            store.remove_target(target);
        }
    }

    /// Заводит картинки под новый размер и настройки.
    pub(super) fn resize(&mut self, store: &mut Store, plan: &Plan) {
        self.clear(store);
        let mut add = |[width, height]: [u32; 2], options| store.add_target(width, height, options);
        let scene = TargetOptions {
            format: if plan.is_small_scene { PixelFormat::Rg11B10F } else { PixelFormat::Rgba16F },
            depth: DepthKind::Texture(PixelFormat::Depth32F),
            is_smooth: plan.is_smooth,
            ..HALF
        };
        self.scene = Some(add(plan.render, scene));
        self.reflection = Some(add(plan.reflection, TargetOptions { depth: DepthKind::Buffer, ..HALF }));
        let half = shrink(plan.render, 2);
        self.occlusion = plan.has_occlusion.then(|| add(half, OCCLUSION));
        self.occlusion_blur = plan.has_occlusion_blur.then(|| add(half, OCCLUSION));
        self.bloom = plan.bloom.iter().map(|&size| add(size, SMALL)).collect();
        if plan.is_temporal {
            self.history = Some(add(plan.output, HALF));
            self.resolved = Some(add(plan.output, HALF));
        }
    }
}

impl Frame {
    pub(super) fn resize(&mut self, plan: &Plan, size: &FrameSize, uniforms: &PostUniforms, shared: &Uniforms) {
        (self.output, self.render) = (plan.output, plan.render);
        (self.is_temporal, self.has_simple_bloom) = (plan.is_temporal, plan.has_simple_bloom);
        (self.tier, self.is_low) = (size.tier, size.is_low);
        self.reset = 1;
        let [width, height] = self.render.map(f64::from);
        uniforms.render_size.set(size_and_dot(width, height));
        uniforms.output_size.set(size_and_dot(f64::from(self.output[0]), f64::from(self.output[1])));
        shared.set("uRes", Vec2::new(width, height));
    }
}

/// Ставит картинку в значение материала.
pub(super) fn set_texture(uniforms: &Uniforms, name: &str, texture: Option<TextureKey>) {
    let uniform: &Uniform = uniforms.get(name).expect("имя картинки задано при сборке материала");
    uniform.set(UniformValue::Texture(texture));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn size(tier: usize) -> FrameSize {
        FrameSize { width: 1281, height: 721, tier, is_low: false, scale: 1. }
    }

    #[test]
    fn plan_temporal_draws_fewer_dots() {
        // Arrange
        let settings = PostSettings::for_level(2);

        // Act
        let plan = Plan::new(&size(2), &settings);

        // Assert
        assert_eq!((plan.render, plan.reflection), ([1089, 613], [544, 306]));
        assert!(plan.has_occlusion_blur && !plan.is_smooth && !plan.is_small_scene && !plan.has_simple_bloom);
        assert_eq!(plan.bloom, [[640, 360], [320, 180], [160, 90], [80, 45], [40, 22]]);
    }

    #[test]
    fn plan_light_level_keeps_simple_passes() {
        // Arrange
        let settings = PostSettings::for_level(0);

        // Act
        let plan = Plan::new(&size(0), &settings);

        // Assert
        assert_eq!((plan.render, plan.reflection), ([1281, 721], [2, 2]));
        assert!(plan.has_occlusion && !plan.has_occlusion_blur && plan.is_smooth && plan.is_small_scene && plan.has_simple_bloom);
        assert_eq!(plan.bloom, [[320, 180], [80, 45], [80, 45]]);
    }

    #[test]
    fn plan_low_frame_drops_occlusion_and_samples() {
        // Arrange
        let settings = PostSettings::for_level(1);

        // Act
        let plan = Plan::new(&FrameSize { is_low: true, ..size(1) }, &settings);

        // Assert
        assert!(!plan.has_occlusion && !plan.is_smooth);
    }
}
