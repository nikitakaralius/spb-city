use super::uniforms::WaterUniforms;
use crate::screen_pass::screen_material;
use crate::shared_uniforms::SharedUniforms;
use crate::workshop::Workshop;
use gpu::scene::{Blend, Blending, Material, MaterialKey, Store, TextureKey, Uniform, Uniforms};
use gpu::shaders::engine::page::water::shaders::{
    RIPPLE_TEXTURE_FRAG, SHORE_MAP_FRAG, SHORE_MAP_VERT, VERTICAL_BLUR_FRAG, WAKE_FIELD_FRAG, WAKE_FIELD_VERT,
};
use gpu::{BlendFactor, BlendOperation};

/// Чем рисуют картинки для воды: рябь, карту берегов, следы и размытое отражение.
#[derive(Debug)]
pub(super) struct WaterMaterials {
    pub ripples: MaterialKey,
    pub shore: MaterialKey,
    pub wakes: MaterialKey,
    pub blur: MaterialKey,
    /// что размывать
    pub blur_source: Uniform,
}

fn flat_material(shaders: [&str; 2], uniforms: Uniforms, operation: BlendOperation) -> Material {
    Material::new(shaders[0], shaders[1]).with_uniforms(uniforms).flat().with(|material| {
        material.is_transparent = true;
        material.blending = Blending::Custom(Blend { source: BlendFactor::One, target: BlendFactor::One, operation, alpha: None });
    })
}

impl WaterMaterials {
    pub fn new(store: &mut Store, shared: &SharedUniforms, water: &WaterUniforms) -> Self {
        let blur_source = Uniform::new(None::<TextureKey>);
        let blur = Uniforms::new().with_shared("tA", &blur_source).with("uS", 0.13);
        let wakes =
            Uniforms::new().with_shared("uO", &water.wake_place).with_shared("uT", &shared.time).with_shared("uRip", &water.ripples);
        let shore = Uniforms::new().with_shared("uO", &water.shore_place);
        Self {
            ripples: store.add_material(screen_material(RIPPLE_TEXTURE_FRAG, Uniforms::new())),
            shore: store.add_material(flat_material([SHORE_MAP_VERT, SHORE_MAP_FRAG], shore, BlendOperation::Max)),
            wakes: store.add_material(flat_material([WAKE_FIELD_VERT, WAKE_FIELD_FRAG], wakes, BlendOperation::Add)),
            blur: store.add_material(screen_material(VERTICAL_BLUR_FRAG, blur)),
            blur_source,
        }
    }

    pub fn are_ready(&self, workshop: &mut dyn Workshop, store: &mut Store) -> bool {
        let all = [self.ripples, self.shore, self.wakes, self.blur];
        // спрашиваем про все сразу: вопрос отдаёт шейдер на сборку
        all.map(|material| workshop.is_ready(store, material)) == [true; 4]
    }
}
