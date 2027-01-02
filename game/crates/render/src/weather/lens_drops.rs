use super::materials::WeatherMaterials;
use super::system::WeatherFrame;
use crate::workshop::Workshop;
use gpu::scene::{Store, TargetKey, TargetOptions, TextureKey, Uniforms};
use shared::js;
use shared::math::{clamp, lerp};

/// Капли дождя на стекле камеры.
#[derive(Debug, Default)]
pub(super) struct LensDrops {
    target: Option<TargetKey>,
}

impl LensDrops {
    /// pour: сила дождя, ease: какую часть пути пройти за кадр.
    pub fn step(
        &mut self,
        workshop: &mut dyn Workshop,
        store: &mut Store,
        shared: &Uniforms,
        materials: Option<&WeatherMaterials>,
        frame: &WeatherFrame,
        [pour, ease]: [f64; 2],
    ) {
        let amount = if frame.quality > 0 && frame.lens > 0.0 && !frame.is_in_car {
            let height = clamp((1150.0 - frame.eye.y) / 300.0, 0.0, 1.0);
            pour * height * (0.45 + 0.55 * clamp(js::or(frame.viewer.pitch, 0.0) * 3.0 + 0.6, 0.0, 1.0))
        } else {
            0.0
        };
        let shown = shared.get("uDrop").expect("общее значение есть");
        shown.set(lerp(shown.number(), if amount > 0.02 { 1.0 } else { 0.0 }, ease));
        let Some(materials) = materials else { return };
        materials.drops_amount.set(amount);
        if shown.number() > 0.004 && workshop.is_ready(store, materials.drops) {
            let target = *self.target.get_or_insert_with(|| store.add_target(640, 360, TargetOptions::default()));
            materials.aspect.set(frame.aspect);
            workshop.paint(store, Some(materials.drops), target, 0);
            shared.set("tDrop", store[target].color);
        } else if let Some(target) = self.target.filter(|_| amount < 0.02 && shown.number() < 0.003) {
            store.remove_target(target);
            self.target = None;
            shown.set(0);
            shared.set("tDrop", None::<TextureKey>);
        }
    }
}
