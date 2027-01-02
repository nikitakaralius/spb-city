use super::clouds::{CLOUD_WIND, Clouds, read_color};
use super::materials::WeatherMaterials;
use crate::workshop::Workshop;
use gpu::scene::{Store, TargetKey, TargetOptions, Uniforms};
use shared::js;
use shared::math::{Vec3, Vec4, length2, lerp};

/// Сторона карты в метрах.
const SPAN: f64 = 13000.0;

/// Что нарисовано на карте.
#[derive(Clone, Copy, Debug)]
struct Drawn {
    x: f64,
    z: f64,
    time: f64,
    sun: Vec3,
    /// число, которое меняется вместе с формой облаков
    signature: f64,
}

/// Карта теней от облаков на городе: рисуется заново, когда игрок, солнце или облака сдвинулись.
#[derive(Debug, Default)]
pub(super) struct CloudShadow {
    target: Option<TargetKey>,
    size: u32,
    drawn: Option<Drawn>,
}

/// То, от чего зависит карта в этом кадре.
#[derive(Clone, Copy, Debug)]
pub(super) struct ShadowFrame {
    pub now: f64,
    pub eye: Vec3,
    pub is_clear: bool,
    /// вспышка молнии тени гасит
    pub flash: f64,
    pub is_large: bool,
}

impl CloudShadow {
    /// Следующий кадр перерисует карту.
    pub fn outdate(&mut self) {
        self.drawn = None;
    }

    pub fn update(
        &mut self,
        workshop: &mut dyn Workshop,
        store: &mut Store,
        shared: &Uniforms,
        materials: &WeatherMaterials,
        clouds: &Clouds,
        frame: ShadowFrame,
    ) {
        if !workshop.is_ready(store, materials.shadow) {
            return;
        }
        let ShadowFrame { now, eye, is_clear, flash, is_large } = frame;
        let sun = read_color(shared, "uSun");
        let [low, high, coverage, density, ..] = clouds.shape;
        let signature = f64::from(u8::from(is_clear)) + coverage * 9.0 + density * 99.0 + low * 0.003 + high * 0.003;
        let size = if is_large { 512 } else { 256 };
        if self.size != size {
            if let Some(old) = self.target.take() {
                store.remove_target(old);
            }
            self.size = size;
            self.drawn = None;
        }
        let target = *self.target.get_or_insert_with(|| store.add_target(size, size, TargetOptions::default()));
        let is_fresh = |drawn: &Drawn| {
            length2(eye.x - drawn.x, eye.z - drawn.z) <= 1500.0
                && drawn.sun.distance_squared(sun) <= 0.00001
                && (signature - drawn.signature).abs() <= 0.02
                && now - drawn.time <= 900.0
        };
        let drawn = match self.drawn.filter(is_fresh) {
            Some(drawn) => drawn,
            None => {
                let reach = (low + (high - low) * 0.3) / js::max(sun.y, 0.04);
                let place = |eye: f64, sun: f64, axis: usize| eye + sun * reach - CLOUD_WIND[axis] * now + clouds.offset[axis];
                materials.shadow_area.set(Vec4::new(place(eye.x, sun.x, 0), place(eye.z, sun.z, 1), SPAN, 0.0));
                let layer = &clouds.uniforms.layer;
                let saved = layer.get();
                layer.set(Vec4::new(low, high, coverage - if is_clear { 0.045 } else { 0.0 }, density));
                workshop.paint(store, Some(materials.shadow), target, 0);
                layer.set(saved);
                shared.set("uClS", store[target].color);
                *self.drawn.insert(Drawn { x: eye.x, z: eye.z, time: now, sun, signature })
            }
        };
        let age = now - drawn.time;
        // сплошная облачность теней не даёт, с высоты они заметнее
        let strength = lerp(0.4, 0.74, js::clamp((eye.y - 8.0) / 110.0, 0.0, 1.0))
            * js::clamp((0.72 - coverage) / 0.1, 0.0, 1.0)
            * (1.0 - js::min(1.0, flash * 3.0));
        shared.set("uClP", Vec4::new(drawn.x + CLOUD_WIND[0] * age, drawn.z + CLOUD_WIND[1] * age, 1.0 / SPAN, strength));
    }
}
