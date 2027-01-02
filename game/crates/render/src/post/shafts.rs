use super::PostPipeline;
use super::passes::{Paint, Pass};
use super::settings::{Grade, PostSettings};
use super::targets::{HALF_NEAREST, color_of, dot_of, ensure, set_texture, shrink};
use super::uniforms::some;
use gpu::scene::Uniforms;
use shared::js;
use shared::math::{Mat4, Vec2, Vec3, Vec4};

impl PostPipeline {
    /// Лучи солнца и ореолы ближних фонарей.
    pub(super) fn draw_shafts(&mut self, paint: &mut Paint, shared: &Uniforms, eye: &Mat4, settings: &PostSettings, grade: &Grade) -> bool {
        if settings.shafts == 0 || !grade.has_shafts {
            return false;
        }
        let is_dense = settings.shafts > 1;
        let pass = Pass::Shafts { is_dense };
        let is_main_ready = self.materials.is_ready(paint, &self.uniforms, pass);
        if !(self.materials.is_ready(paint, &self.uniforms, Pass::ShaftsBlur) && is_main_ready) {
            return false;
        }
        let size = shrink(self.frame.render, 4);
        let target = ensure(&mut self.targets.shaft, paint.store, size, HALF_NEAREST);
        let blurred = ensure(&mut self.targets.shaft_blur, paint.store, size, HALF_NEAREST);
        if grade.night > 0.05 {
            self.lamps.load(&self.uniforms, eye);
        } else {
            self.uniforms.lamp_count.set(0);
        }
        let material = self.materials.get(paint.store, &self.uniforms, pass);
        paint.fresh(&material, Some(target));
        let blur = self.materials.get(paint.store, &self.uniforms, Pass::ShaftsBlur);
        let step = dot_of(paint.store, target);
        for (from, to, step) in [(target, blurred, Vec2::new(step.x, 0.)), (blurred, target, Vec2::new(0., step.y))] {
            set_texture(&blur.uniforms, "tA", Some(color_of(paint.store, from)));
            blur.uniforms.set("uD", step);
            paint.fresh(&blur, Some(to));
        }
        self.uniforms.shafts.set(some(color_of(paint.store, target)));

        let boost = if is_dense { 1.45 } else { 1. };
        let [width, height] = size.map(f64::from);
        let haze = grade.shaft_strength * 0.6 * boost * (1. - grade.night);
        self.uniforms.shaft_size.set(Vec4::new(width, height, haze, 0.));
        let sun = shared.get("uSunC").expect("цвет солнца есть среди общих значений").vec3();
        let softened = js::min(1., js::pow(3. / sun.x, 1.6));
        self.uniforms.shaft_sun.set(sun * (grade.shaft_strength * boost * softened));
        self.uniforms.shaft_lamp.set(Vec3::new(1., 0.62, 0.32) * (0.04 * grade.night * boost * grade.lamp_strength));
        true
    }
}
