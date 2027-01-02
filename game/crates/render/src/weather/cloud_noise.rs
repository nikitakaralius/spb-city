use super::clouds::Clouds;
use super::materials::WeatherMaterials;
use crate::workshop::Workshop;
use gpu::scene::{Sampling, Shape, Store, TargetKey, TargetOptions, Wrap};

/// Шум облаков в объёме: за кадр печётся несколько слоёв.
#[derive(Debug, Default)]
pub(super) struct CloudNoise {
    volume: Option<TargetKey>,
    size: u32,
    baked: u32,
}

impl CloudNoise {
    fn resize(&mut self, store: &mut Store, clouds: &Clouds, size: u32) {
        if let Some(old) = self.volume.take() {
            store.remove_target(old);
        }
        let sampling = Sampling { wrap_z: Wrap::Repeat, ..Sampling::LINEAR.repeated() };
        let volume = store.add_target(size, size, TargetOptions { shape: Shape::Volume(size), sampling, ..TargetOptions::default() });
        clouds.uniforms.noise.set(store[volume].color);
        (self.volume, self.size, self.baked) = (Some(volume), size, 0);
    }

    /// true: шум ещё не готов, купол рисовать рано.
    pub fn bake(
        &mut self,
        workshop: &mut dyn Workshop,
        store: &mut Store,
        materials: &WeatherMaterials,
        clouds: &mut Clouds,
        is_fine: bool,
    ) -> bool {
        let wanted = if is_fine { 128 } else { 64 };
        if self.size != wanted && self.baked >= self.size {
            self.resize(store, clouds, wanted);
        }
        let Some(volume) = self.volume.filter(|_| self.baked < self.size) else { return false };
        let portion = match (clouds.domes, self.size) {
            (0, _) => 32,
            (_, 128) => 6,
            _ => 4,
        };
        for layer in self.baked..self.size.min(self.baked + portion) {
            materials.noise_slice.set((f64::from(layer) + 0.5) / f64::from(self.size));
            workshop.paint(store, Some(materials.noise), volume, layer);
            self.baked += 1;
        }
        clouds.urgent = 3;
        true
    }
}
