use super::PostPipeline;
use super::passes::{LightParts, Paint, Pass, Slot};
use super::settings::PostSettings;
use super::targets::{HALF, color_of, ensure, set_texture};
use super::uniforms::some;
use gpu::scene::{TargetKey, TextureKey, UniformValue};
use shared::math::Vec4;

/// Кадр после сборки.
pub(super) struct Composed {
    pub color: TextureKey,
    /// свет ещё не положен: это сделает последний проход
    pub is_raw: bool,
}

impl PostPipeline {
    fn describe_light(&self, light: LightParts) {
        let empty = || UniformValue::Texture(None);
        if !light.has_indirect {
            self.uniforms.indirect_light.set(empty());
        }
        if light.occlusion.is_none() {
            self.uniforms.occlusion.set(some(self.white));
        }
        if !light.has_shafts {
            self.uniforms.shafts.set(empty());
            self.uniforms.shaft_size.set(Vec4::new(1., 1., 0., 0.));
        }
        if !light.has_reflections {
            self.uniforms.reflections.set(empty());
        }
    }

    fn blur_motion(&mut self, paint: &mut Paint, color: TextureKey, strength: f64) -> TextureKey {
        if !self.materials.is_ready(paint, &self.uniforms, Pass::MotionBlur) {
            return color;
        }
        let target = ensure(&mut self.targets.effects, paint.store, self.frame.output, HALF);
        let material = self.materials.get(paint.store, &self.uniforms, Pass::MotionBlur);
        set_texture(&material.uniforms, "tC", Some(color));
        material.uniforms.set("uMb", strength);
        paint.fresh(&material, Some(target));
        color_of(paint.store, target)
    }

    /// Смешивает кадр с прошлыми. None: сглаживание ещё собирается.
    fn resolve(&mut self, paint: &mut Paint, mix: TextureKey) -> Option<TextureKey> {
        if !self.materials.is_ready(paint, &self.uniforms, Pass::Temporal) {
            self.frame.reset = 2;
            return None;
        }
        let (history, resolved) = (self.targets.history?, self.targets.resolved?);
        let material = self.materials.get(paint.store, &self.uniforms, Pass::Temporal);
        set_texture(&material.uniforms, "tC", Some(mix));
        set_texture(&material.uniforms, "tH", Some(color_of(paint.store, history)));
        material.uniforms.set("uRe", self.frame.reset > 0);
        paint.fresh(&material, Some(resolved));
        (self.targets.history, self.targets.resolved) = (Some(resolved), Some(history));
        Some(color_of(paint.store, resolved))
    }

    /// Сборка кадра: свет поверх сцены, сглаживание по прошлым кадрам и смаз.
    pub(super) fn compose(&mut self, paint: &mut Paint, scene: TargetKey, light: LightParts, settings: &PostSettings) -> Composed {
        self.describe_light(light);
        let scene = color_of(paint.store, scene);
        let blur = if self.frame.reset > 0 { 0. } else { settings.motion_blur * 0.5 };
        let has_blur = blur > 0.01;
        if !self.frame.is_temporal && !has_blur {
            return Composed { color: scene, is_raw: true };
        }
        let target = ensure(&mut self.targets.mix, paint.store, self.frame.render, HALF);
        let material = self.materials.keep_ready(paint, &self.uniforms, Slot::Mix, Pass::Mix(light));
        set_texture(&material.uniforms, "tC", Some(scene));
        paint.fresh(&material, Some(target));
        let mut color = color_of(paint.store, target);
        if self.frame.is_temporal {
            color = self.resolve(paint, color).unwrap_or(color);
        }
        if has_blur {
            color = self.blur_motion(paint, color, blur);
        }
        Composed { color, is_raw: false }
    }
}
