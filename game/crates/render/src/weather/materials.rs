use super::clouds::{CloudUniforms, UNSET};
use crate::workshop::Workshop;
use gpu::scene::{Material, MaterialKey, PixelFormat, Pixels, Store, Texture, TextureKey, Uniform, Uniforms};
use gpu::shaders::engine::page::shaders::{clouds, postprocess::SCREEN_VERT, precipitation::LENS_DROPS_FRAG};

/// Материалы облаков и капель на стекле, собираются при первом шаге полной погоды.
#[derive(Debug)]
pub(super) struct WeatherMaterials {
    pub noise: MaterialKey,
    pub dome: MaterialKey,
    pub shadow: MaterialKey,
    pub drops: MaterialKey,
    /// ширина экрана к высоте
    pub aspect: Uniform,
    pub drops_amount: Uniform,
    /// какой слой шума печётся
    pub noise_slice: Uniform,
    /// место карты теней в узоре облаков
    pub shadow_area: Uniform,
}

/// Проходам на весь экран глубина не нужна.
pub(super) fn without_depth(material: &mut Material) {
    material.depth_test = false;
    material.depth_write = false;
}

/// Прозрачная точка, пока настоящей картинки нет.
pub(super) fn add_blank(store: &mut Store) -> TextureKey {
    store.add_texture(Texture::new(1, 1, PixelFormat::Rgba8, Pixels::Bytes(vec![0; 4])))
}

pub(super) fn show_blank_clouds(store: &mut Store, shared: &Uniforms) {
    let blank = add_blank(store);
    for name in ["uClA", "uClB", "uClS"] {
        shared.set(name, blank);
    }
}

impl WeatherMaterials {
    pub fn new(workshop: &mut dyn Workshop, store: &mut Store, shared: &Uniforms, cloud_uniforms: &CloudUniforms) -> Self {
        let (aspect, drops_amount) = (Uniform::new(1.8), Uniform::new(0));
        let (noise_slice, shadow_area) = (Uniform::new(0), Uniform::new(UNSET));
        let mut create = |fragment, uniforms| workshop.create_material(store, SCREEN_VERT, fragment, uniforms, &without_depth);
        let noise = create(clouds::CLOUD_NOISE_FRAG, Uniforms::new().with_shared("uZ", &noise_slice));
        let dome = create(clouds::CLOUD_DOME_FRAG, cloud_uniforms.all());
        let shadow = create(clouds::CLOUD_SHADOW_MAP_FRAG, cloud_uniforms.all().with_shared("uSp", &shadow_area));
        let drops = create(LENS_DROPS_FRAG, Uniforms::new().with_shared("uAs", &aspect).with_shared("uDk", &drops_amount));
        workshop.hurry(&[noise, dome, shadow]);
        show_blank_clouds(store, shared);
        Self { noise, dome, shadow, drops, aspect, drops_amount, noise_slice, shadow_area }
    }
}
