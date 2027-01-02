use super::PostPipeline;
use super::passes::{Paint, Pass};
use super::settings::{Grade, PostSettings};
use super::targets::{SMALL, color_of, dot, dot_of, ensure, set_texture, shrink};
use gpu::scene::{TargetKey, TextureKey};
use shared::math::Vec2;

/// Насколько ступень шире предыдущей при сборке назад.
const SPREAD: [f64; 5] = [0., 0.9, 0.95, 1., 1.1];

/// Что вышло из свечения.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Bloom {
    pub is_on: bool,
    pub has_stars: bool,
}

impl PostPipeline {
    fn blur_into(&mut self, paint: &mut Paint, pass: Pass, from: (TextureKey, Vec2), threshold: Option<f64>, to: TargetKey) {
        let material = self.materials.get(paint.store, &self.uniforms, pass);
        set_texture(&material.uniforms, "tA", Some(from.0));
        material.uniforms.set("uD", from.1);
        if let Some(threshold) = threshold {
            material.uniforms.set("uT", threshold);
        }
        paint.fresh(&material, Some(to));
    }

    fn draw_simple_bloom(&mut self, paint: &mut Paint, color: TextureKey, threshold: f64, is_cheap: bool) {
        let [first, average, wide] = [0, 1, 2].map(|level| self.targets.bloom[level]);
        let read = |paint: &Paint, target| (color_of(paint.store, target), dot_of(paint.store, target));
        let whole = (color, dot(self.frame.output));
        self.blur_into(paint, Pass::BloomDownsample { is_first: true, is_cheap }, whole, Some(threshold), first);
        self.blur_into(paint, Pass::BloomAverage, read(paint, first), None, average);
        self.blur_into(paint, Pass::WideBloom, read(paint, average), None, wide);
    }

    fn draw_wide_bloom(&mut self, paint: &mut Paint, color: TextureKey, threshold: f64, settings: &PostSettings) -> bool {
        let first = usize::from(self.frame.tier == 0);
        let levels = self.targets.bloom.clone();
        let read = |paint: &Paint, target| (color_of(paint.store, target), dot_of(paint.store, target));
        let mut source = (color, dot(self.frame.output));
        for (level, &target) in levels.iter().enumerate().skip(first) {
            let pass = Pass::BloomDownsample { is_first: level == first, is_cheap: first > 0 };
            self.blur_into(paint, pass, source, Some(threshold), target);
            source = read(paint, target);
        }
        let has_stars = settings.has_flare && self.materials.is_ready(paint, &self.uniforms, Pass::Starburst);
        if has_stars {
            let star = ensure(&mut self.targets.star, paint.store, shrink(self.frame.output, 4), SMALL);
            self.blur_into(paint, Pass::Starburst, read(paint, levels[1]), None, star);
        }
        let up = self.materials.get(paint.store, &self.uniforms, Pass::BloomUpsample);
        for level in (first + 1..levels.len()).rev() {
            let (texture, step) = read(paint, levels[level]);
            set_texture(&up.uniforms, "tA", Some(texture));
            up.uniforms.set("uD", step);
            up.uniforms.set("uT", SPREAD[level]);
            paint.over(&up, levels[level - 1]);
        }
        has_stars
    }

    /// Свечение ярких мест и лучи звёздочек вокруг огней.
    pub(super) fn draw_bloom(&mut self, paint: &mut Paint, color: TextureKey, settings: &PostSettings, grade: &Grade) -> Bloom {
        if settings.bloom <= 0. || self.targets.bloom.is_empty() {
            return Bloom::default();
        }
        let is_cheap = self.frame.tier == 0;
        let first = Pass::BloomDownsample { is_first: true, is_cheap };
        let passes = if self.frame.has_simple_bloom {
            [first, Pass::BloomAverage, Pass::WideBloom]
        } else {
            [first, Pass::BloomDownsample { is_first: false, is_cheap }, Pass::BloomUpsample]
        };
        let is_ready = passes.map(|pass| self.materials.is_ready(paint, &self.uniforms, pass));
        if is_ready.contains(&false) {
            return Bloom::default();
        }
        if self.frame.has_simple_bloom {
            self.draw_simple_bloom(paint, color, grade.bloom_threshold, is_cheap);
            return Bloom { is_on: true, has_stars: false };
        }
        Bloom { is_on: true, has_stars: self.draw_wide_bloom(paint, color, grade.bloom_threshold, settings) }
    }
}
