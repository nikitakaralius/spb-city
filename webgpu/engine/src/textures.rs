//! Картинки и правила, по которым из них читают.

use serde::Deserialize;
use wgpu::*;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shape {
    pub width: u32,
    pub height: u32,
    /// слои или глубина
    pub layers: u32,
    pub mips: u32,
    pub samples: u32,
    pub format: TextureFormat,
    /// 2d, 2d-array или 3d
    pub view: TextureViewDimension,
    /// в картинку рисуют
    pub is_target: bool,
}

pub struct Image {
    pub texture: Texture,
    /// вся картинка: для чтения в шейдере
    pub view: TextureView,
}

impl Image {
    pub fn new(device: &Device, shape: &Shape) -> Self {
        let is_mipmapped = shape.mips > 1;
        let mut usage = TextureUsages::TEXTURE_BINDING;
        if shape.samples == 1 {
            usage |= TextureUsages::COPY_DST | TextureUsages::COPY_SRC;
        }
        if shape.is_target || is_mipmapped {
            usage |= TextureUsages::RENDER_ATTACHMENT;
        }
        let texture = device.create_texture(&TextureDescriptor {
            label: None,
            size: Extent3d { width: shape.width, height: shape.height, depth_or_array_layers: shape.layers },
            mip_level_count: shape.mips,
            sample_count: shape.samples,
            dimension: if shape.view == TextureViewDimension::D3 { TextureDimension::D3 } else { TextureDimension::D2 },
            format: shape.format,
            usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&TextureViewDescriptor { dimension: Some(shape.view), ..Default::default() });
        Self { texture, view }
    }

    /// Дальняя граница глубины: вид кадра хранит её наоборот, единица у глаз.
    pub fn farthest(&self) -> f32 {
        if self.texture.format() == TextureFormat::Depth32Float { 0. } else { 1. }
    }

    /// Слой объёмной картинки выбирает сам проход, у остальных он уже выбран в виде.
    pub fn slice(&self, layer: u32) -> Option<u32> {
        (self.texture.dimension() == TextureDimension::D3).then_some(layer)
    }

    /// Один слой одного уровня: в него рисуют.
    pub fn target(&self, layer: u32, mip: u32) -> TextureView {
        if self.texture.dimension() == TextureDimension::D3 {
            return self.texture.create_view(&TextureViewDescriptor {
                base_mip_level: mip,
                mip_level_count: Some(1),
                ..Default::default()
            });
        }
        self.texture.create_view(&TextureViewDescriptor {
            dimension: Some(TextureViewDimension::D2),
            base_array_layer: layer,
            array_layer_count: Some(1),
            base_mip_level: mip,
            mip_level_count: Some(1),
            ..Default::default()
        })
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sampling {
    pub wrap_x: AddressMode,
    pub wrap_y: AddressMode,
    pub wrap_z: AddressMode,
    pub mag: FilterMode,
    pub min: FilterMode,
    pub mip: MipmapFilterMode,
    /// без уменьшенных копий
    pub is_flat: bool,
    pub anisotropy: u16,
    pub compare: Option<CompareFunction>,
}

impl Sampling {
    pub fn sampler(&self, device: &Device) -> Sampler {
        let is_smooth = self.mag == FilterMode::Linear && self.min == FilterMode::Linear && self.mip == MipmapFilterMode::Linear;
        device.create_sampler(&SamplerDescriptor {
            address_mode_u: self.wrap_x,
            address_mode_v: self.wrap_y,
            address_mode_w: self.wrap_z,
            mag_filter: self.mag,
            min_filter: self.min,
            mipmap_filter: self.mip,
            lod_max_clamp: if self.is_flat { 0. } else { 32. },
            anisotropy_clamp: if is_smooth { self.anisotropy.max(1) } else { 1 },
            compare: self.compare,
            ..Default::default()
        })
    }
}
