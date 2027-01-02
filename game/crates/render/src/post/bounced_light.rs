use super::PostPipeline;
use super::passes::{Paint, Pass};
use super::settings::{Grade, PostSettings};
use super::targets::{HALF, HALF_NEAREST, color_of, dot, dot_of, ensure, set_texture, shrink};
use super::uniforms::some;
use gpu::scene::{TargetKey, Uniforms};
use shared::js;
use shared::math::{Vec2, Vec4};

/// Сила отражённого света днём и ночью и яркость ночного неба.
const DAY: f64 = 1.5;
const NIGHT: f64 = 3.2;
const NIGHT_SKY: f64 = 0.12;

impl PostPipeline {
    /// Отражения того, что уже видно на экране.
    pub(super) fn draw_reflections(&mut self, paint: &mut Paint, scene: TargetKey, settings: &PostSettings) -> bool {
        if settings.reflections < 2 || self.frame.is_low || paint.store[scene].options().is_smooth {
            return false;
        }
        let pass = Pass::Reflections { is_full: settings.reflections > 2 };
        if !self.materials.is_ready(paint, &self.uniforms, pass) {
            return false;
        }
        let target = ensure(&mut self.targets.screen_reflection, paint.store, shrink(self.frame.render, 2), HALF);
        let material = self.materials.get(paint.store, &self.uniforms, pass);
        set_texture(&material.uniforms, "tC", Some(color_of(paint.store, scene)));
        material.uniforms.set("uPx", dot(self.frame.render));
        paint.fresh(&material, Some(target));
        self.uniforms.reflections.set(some(color_of(paint.store, target)));
        true
    }

    /// Свет, отражённый от стен и земли.
    pub(super) fn draw_indirect_light(
        &mut self,
        paint: &mut Paint,
        shared: &Uniforms,
        scene: TargetKey,
        settings: &PostSettings,
        grade: &Grade,
    ) -> bool {
        if !self.frame.is_temporal || self.frame.is_low || settings.indirect_light < 2 {
            return false;
        }
        let passes = [Pass::IndirectDownsample, Pass::IndirectLight, Pass::IndirectBlur];
        let is_ready = passes.map(|pass| self.materials.is_ready(paint, &self.uniforms, pass));
        if is_ready.contains(&false) {
            return false;
        }
        let [gather, light, blur] = passes.map(|pass| self.materials.get(paint.store, &self.uniforms, pass));
        let half = shrink(self.frame.render, 2);
        let trace = ensure(&mut self.targets.indirect_trace, paint.store, shrink(self.frame.render, 4), HALF_NEAREST);
        let target = ensure(&mut self.targets.indirect, paint.store, half, HALF_NEAREST);
        let blurred = ensure(&mut self.targets.indirect_blur, paint.store, half, HALF_NEAREST);

        set_texture(&gather.uniforms, "tC", Some(color_of(paint.store, scene)));
        gather.uniforms.set("uPx", dot(self.frame.render));
        paint.fresh(&gather, Some(trace));
        set_texture(&light.uniforms, "tA", Some(color_of(paint.store, trace)));
        light.uniforms.set("uPx", dot(self.frame.render));
        paint.fresh(&light, Some(target));
        let step = dot_of(paint.store, target);
        for (from, to, step) in [
            (target, blurred, Vec2::new(step.x, 0.)),
            (blurred, target, Vec2::new(0., step.y)),
            (target, blurred, Vec2::new(step.x * 3., 0.)),
            (blurred, target, Vec2::new(0., step.y * 3.)),
        ] {
            set_texture(&blur.uniforms, "tA", Some(color_of(paint.store, from)));
            blur.uniforms.set("uD", step);
            paint.fresh(&blur, Some(to));
        }
        self.uniforms.indirect_light.set(some(color_of(paint.store, target)));

        let sky = shared.get("uAmbT").expect("свет неба есть среди общих значений").vec3();
        let brightest = js::max(js::max(sky.x, sky.y), sky.z);
        let night = grade.night;
        let [width, height] = half.map(f64::from);
        let strength = DAY * (1. - night) + NIGHT * night;
        let scale = 0.45 / (brightest * (1. - night) + NIGHT_SKY * night + 0.02);
        self.uniforms.indirect_size.set(Vec4::new(width, height, strength, scale));
        true
    }
}
