use crate::material_bake::{BAKE_SHADERS, BakeDetail, recipes};
use crate::scene::Scene;
use crate::settings::Setting;
use crate::stage::Stage;
use gpu::draw::MaterialBaker;

/// Печёт узоры материалов по слою за вызов и отдаёт их шейдерам.
#[derive(Debug)]
pub struct Patterns {
    baker: MaterialBaker,
    detail: Option<BakeDetail>,
}

impl Patterns {
    pub fn new(scene: &mut Scene) -> Self {
        Self { baker: MaterialBaker::new(&mut scene.store, BAKE_SHADERS, recipes()), detail: None }
    }

    /// Сколько слоёв осталось.
    pub fn left(&self) -> usize {
        self.baker.left()
    }

    /// Печёт один слой; сменились настройки: начинает заново.
    pub fn step(&mut self, stage: &mut Stage) {
        let Stage { renderer, scene } = stage;
        let graphics = &scene.graphics;
        let materials = graphics.settings[Setting::Materials];
        let detail = BakeDetail::new(materials as usize, graphics.requested, graphics.device.is_mobile || graphics.device.is_software);
        if self.detail != Some(detail) {
            self.detail = Some(detail);
            scene.shared.patterns_quality.set(materials);
            self.baker.start(renderer, &mut scene.store, detail.pixels, detail.anisotropy);
        }
        if let Some(picture) = self.baker.step(renderer, &mut scene.store) {
            scene.shared.patterns.set(picture);
        }
    }
}
