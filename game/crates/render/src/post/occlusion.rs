use super::PostPipeline;
use super::passes::{Occlusion, Paint, Pass};
use super::settings::PostSettings;
use super::targets::{color_of, dot, dot_of, set_texture};
use super::uniforms::some;
use shared::math::Vec2;

impl PostPipeline {
    /// Затенение углов: на слабых настройках одним проходом, иначе с размытием.
    pub(super) fn draw_occlusion(&mut self, paint: &mut Paint, settings: &PostSettings) -> Option<Occlusion> {
        let target = self.targets.occlusion?;
        let step = dot(self.frame.render) * 2.;
        let Some(blurred) = self.targets.occlusion_blur else {
            let pass = Pass::CheapOcclusion { is_precise: settings.is_middle };
            if !self.materials.is_ready(paint, &self.uniforms, pass) {
                return None;
            }
            let material = self.materials.get(paint.store, &self.uniforms, pass);
            material.uniforms.set("uPx", step);
            paint.fresh(&material, Some(target));
            self.uniforms.occlusion.set(some(color_of(paint.store, target)));
            self.uniforms.occlusion_dot.set(dot_of(paint.store, target));
            return Some(Occlusion::Cheap);
        };
        let simple = Pass::Occlusion { is_precise: false };
        let is_blur_ready = self.materials.is_ready(paint, &self.uniforms, Pass::OcclusionBlur);
        if !(self.materials.is_ready(paint, &self.uniforms, simple) && is_blur_ready) {
            return None;
        }
        let precise = Pass::Occlusion { is_precise: true };
        let is_precise = settings.occlusion > 1 && self.materials.is_ready(paint, &self.uniforms, precise);
        let material = self.materials.get(paint.store, &self.uniforms, if is_precise { precise } else { simple });
        material.uniforms.set("uPx", step);
        paint.fresh(&material, Some(target));
        let blur = self.materials.get(paint.store, &self.uniforms, Pass::OcclusionBlur);
        for (from, to, step) in [(target, blurred, Vec2::new(step.x, 0.)), (blurred, target, Vec2::new(0., step.y))] {
            set_texture(&blur.uniforms, "tA", Some(color_of(paint.store, from)));
            blur.uniforms.set("uD", step);
            paint.fresh(&blur, Some(to));
        }
        self.uniforms.occlusion.set(some(color_of(paint.store, target)));
        Some(Occlusion::Blurred)
    }
}
