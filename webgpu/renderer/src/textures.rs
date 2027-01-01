//! Текстуры города и уменьшенные копии к ним.

use crate::city::{City, Format, Picture};
use wgpu::{
    Extent3d, Origin3d, TexelCopyBufferLayout, TexelCopyTextureInfo, TextureAspect, TextureDimension, TextureFormat, TextureUsages,
};

/// Вдвое меньшая копия: каждая точка среднее из четырёх.
fn halve(pixels: &[u8], width: usize, height: usize) -> Vec<u8> {
    let (half_width, half_height) = ((width / 2).max(1), (height / 2).max(1));
    let mut small = Vec::with_capacity(half_width * half_height * 4);
    for y in 0..half_height {
        for x in 0..half_width {
            let (left, top) = (x * 2, y * 2);
            let (right, bottom) = ((left + 1).min(width - 1), (top + 1).min(height - 1));
            for channel in 0..4 {
                let at = |x: usize, y: usize| u16::from(pixels[(y * width + x) * 4 + channel]);
                small.push(((at(left, top) + at(right, top) + at(left, bottom) + at(right, bottom) + 2) / 4) as u8);
            }
        }
    }
    small
}

pub fn upload(device: &wgpu::Device, queue: &wgpu::Queue, city: &City, picture: &Picture, with_mips: bool) -> wgpu::TextureView {
    let levels = if picture.mips.len() > 1 {
        picture.mips.len() as u32
    } else if with_mips {
        picture.width.max(picture.height).ilog2() + 1
    } else {
        1
    };
    let (format, width_of_point) = match picture.format {
        Format::Byte => (TextureFormat::Rgba8Unorm, 4),
        Format::Half => (TextureFormat::Rgba16Float, 8),
    };
    let size = Extent3d { width: picture.width, height: picture.height, depth_or_array_layers: picture.layers };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size,
        mip_level_count: levels,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let mut made: Vec<u8> = Vec::new();
    for level in 0..levels {
        let side = |full: u32| (full >> level).max(1);
        let (width, height) = (side(picture.width), side(picture.height));
        let pixels = match picture.mips.get(level as usize) {
            Some(piece) => city.bytes(*piece),
            None => {
                let (was_width, was_height) = ((picture.width >> (level - 1)).max(1), (picture.height >> (level - 1)).max(1));
                let larger = if level == 1 { city.bytes(picture.mips[0]) } else { &made };
                made = halve(larger, was_width as usize, was_height as usize);
                &made
            }
        };
        queue.write_texture(
            TexelCopyTextureInfo { texture: &texture, mip_level: level, origin: Origin3d::ZERO, aspect: TextureAspect::All },
            pixels,
            TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(width * width_of_point), rows_per_image: Some(height) },
            Extent3d { width, height, depth_or_array_layers: picture.layers },
        );
    }
    let dimension = if picture.layers > 1 { wgpu::TextureViewDimension::D2Array } else { wgpu::TextureViewDimension::D2 };
    texture.create_view(&wgpu::TextureViewDescriptor { dimension: Some(dimension), ..Default::default() })
}

pub fn target(device: &wgpu::Device, width: u32, height: u32, format: TextureFormat) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC | TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

#[cfg(test)]
mod tests {
    use super::halve;

    #[test]
    fn halve_four_pixels_gives_their_average() {
        let small = halve(&[0, 0, 0, 255, 100, 0, 0, 255, 0, 40, 0, 255, 100, 0, 0, 255], 2, 2);

        assert_eq!(small, [50, 10, 0, 255]);
    }

    #[test]
    fn halve_single_row_keeps_height() {
        let small = halve(&[10, 0, 0, 0, 30, 0, 0, 0], 2, 1);

        assert_eq!(small, [20, 0, 0, 0]);
    }
}
