use super::PostPipeline;
use super::bloom::Bloom;
use super::passes::{FinalParts, LightParts, Paint, Pass, Slot};
use super::settings::{Grade, PostSettings};
use super::targets::{color_of, dot, set_texture};
use super::uniforms::size_and_dot;
use gpu::scene::{TextureKey, UniformValue, Uniforms};
use shared::js;
use shared::math::{Mat4, Vec3, Vec4};

/// Место солнца на экране от 0 до 1. None: солнце за спиной.
pub fn sun_on_screen(to_screen: &Mat4, sun: Vec3) -> Option<[f64; 2]> {
    let m = &to_screen.elements;
    let along = |row: usize| m[row] * sun.x + m[row + 4] * sun.y + m[row + 8] * sun.z;
    let [x, y, w] = [along(0), along(1), along(3)];
    (w > 0.).then_some([x / w * 0.5 + 0.5, y / w * 0.5 + 0.5])
}

fn has_film(grade: &Grade, saturation: f64, contrast: f64) -> bool {
    let film = &grade.film;
    saturation != 1.
        || contrast != 1.
        || film.tone[2] != 0.
        || film.tone[3] != 0.
        || film.gain.iter().any(|&part| part != 1.)
        || film.lift.iter().any(|&part| part != 0.)
}

impl PostPipeline {
    fn place_sun(&self, shared: &Uniforms, settings: &PostSettings, grade: &Grade) -> bool {
        if !settings.has_flare || !grade.has_sun {
            return false;
        }
        let sun = shared.get("uSun").expect("солнце есть среди общих значений").vec3();
        let Some([x, y]) = sun_on_screen(&self.view.to_screen, sun) else { return false };
        self.uniforms.sun_on_screen.set(Vec3::new(x, y, 1.));
        [x, y].iter().all(|&at| at > -0.05 && at < 1.05)
    }

    /// Последний проход на экран: блик солнца, цвет, капли, резкость.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_final(
        &mut self,
        paint: &mut Paint,
        shared: &Uniforms,
        color: TextureKey,
        light: Option<LightParts>,
        bloom: Bloom,
        settings: &PostSettings,
        grade: &Grade,
    ) {
        let has_sun = self.place_sun(shared, settings, grade);
        let film = &grade.film;
        let saturation = film.tone[0] * settings.saturation;
        let contrast = film.tone[1] * settings.contrast;
        let is_wet = || {
            let amount = shared.get("uDrop").is_some_and(|drops| drops.number() > 0.004);
            amount && shared.get("tDrop").is_some_and(|picture| picture.texture().is_some())
        };
        let has_simple_bloom = self.frame.has_simple_bloom && bloom.is_on;
        let parts = FinalParts {
            light,
            has_simple_bloom,
            has_stars: bloom.has_stars,
            has_sun,
            has_film: has_film(grade, saturation, contrast),
            has_drops: is_wet(),
            has_chroma: self.frame.tier > 0 && settings.lens > 0.05,
            is_sharp: settings.sharpness > 0.,
        };
        let material = self.materials.keep_ready(paint, &self.uniforms, Slot::Final, Pass::Final(parts));
        let uniforms = &material.uniforms;
        set_texture(uniforms, "tC", Some(color));
        let glow = usize::from(!self.frame.has_simple_bloom && self.frame.tier == 0);
        set_texture(uniforms, "tB", bloom.is_on.then(|| color_of(paint.store, self.targets.bloom[glow])));
        if has_simple_bloom {
            let wide = &paint.store[self.targets.bloom[2]];
            uniforms.set("tB2", UniformValue::Texture(Some(wide.color)));
            uniforms.set("uB2", size_and_dot(f64::from(wide.width()), f64::from(wide.height())));
        }
        uniforms.set("uBl", if bloom.is_on { grade.bloom_strength * settings.bloom } else { 0. });
        set_texture(uniforms, "tST", self.targets.star.map(|star| color_of(paint.store, star)));
        uniforms.set("uExp", grade.exposure * js::pow(2., settings.exposure));
        uniforms.set("uTint", Vec3::new(1. + 0.12 * settings.warmth, 1., 1. - 0.14 * settings.warmth));
        set_texture(uniforms, "tEv", grade.adapted);
        uniforms.set("uGhi", Vec3::from(grade.highlight_tint));
        uniforms.set("uGsh", Vec3::from(grade.shadow_tint));
        uniforms.set("uSat", grade.saturation);
        uniforms.set("uT2", f64::from(self.frame.index % 64));
        uniforms.set("uSh", settings.sharpness * if self.frame.is_temporal { 0.42 } else { 0.2 });
        let grain = settings.lens * 0.035 * if self.frame.tier > 0 { 1. } else { 0.5 };
        uniforms.set("uLn", Vec3::new(settings.lens, 1., grain));
        uniforms.set("uPx", dot(self.frame.output));
        uniforms.set("uFg", Vec3::from(film.gain));
        uniforms.set("uFl", Vec3::from(film.lift));
        uniforms.set("uFk", Vec4::new(saturation, contrast, film.tone[2], film.tone[3]));
        paint.fresh(&material, None);
    }
}
