//! Картинки: загружает, обновляет и знает, какую подставить вместо пустой.

use super::recorder::Recorder;
use crate::device::{Class, Command, Image, ImageShape};
use crate::scene::{
    DepthKind, PixelFormat, Pixels, RenderTarget, Role, Sampling, Shape, Store, TargetKey, Texture, TextureKey, expand_shorts,
};
use crate::wgsl::ImageKind;
use std::borrow::Cow;
use std::rc::Rc;
use wgpu::{Features, TextureFormat, TextureViewDimension};

/// Куда рисуют: картинка цвета, глубина и, если есть сглаживание, их крупные черновики.
#[derive(Debug)]
pub struct StoredTarget {
    pub width: u32,
    pub height: u32,
    pub samples: u32,
    /// картинка с результатом
    pub color: Rc<Image>,
    /// четыре точки на каждую
    pub draft: Option<Rc<Image>>,
    pub depth: Option<Rc<Image>>,
    /// глубина, которую потом читают шейдеры; None, если её никто не читает или черновика нет
    pub read_depth: Option<Rc<Image>>,
}

fn mips_for(width: u32, height: u32) -> u32 {
    width.max(height).ilog2() + 1
}

fn view_of(shape: Shape) -> TextureViewDimension {
    match shape {
        Shape::Flat => TextureViewDimension::D2,
        Shape::Layers(_) => TextureViewDimension::D2Array,
        Shape::Volume(_) => TextureViewDimension::D3,
    }
}

fn flip_rows(bytes: &[u8], row: usize) -> Vec<u8> {
    bytes.rchunks_exact(row).flatten().copied().collect()
}

const FLAT: ImageShape = ImageShape {
    width: 1,
    height: 1,
    layers: 1,
    mips: 1,
    samples: 1,
    format: TextureFormat::Rgba8Unorm,
    view: TextureViewDimension::D2,
    is_target: false,
};

impl Recorder {
    fn format_of(&self, format: PixelFormat) -> TextureFormat {
        format.stored(self.gpu.has(Features::RG11B10UFLOAT_RENDERABLE))
    }

    /// Вместо картинки, которой ещё нет: одна прозрачная точка.
    fn empty_image(&mut self, kind: ImageKind) -> Rc<Image> {
        if let Some(known) = self.empty.get(&kind) {
            return Rc::clone(known);
        }
        let (view, format) = match kind {
            ImageKind::Flat => (TextureViewDimension::D2, TextureFormat::Rgba8Unorm),
            ImageKind::Layers => (TextureViewDimension::D2Array, TextureFormat::Rgba8Unorm),
            ImageKind::Volume => (TextureViewDimension::D3, TextureFormat::Rgba8Unorm),
            ImageKind::Shadow => (TextureViewDimension::D2, TextureFormat::Depth24Plus),
        };
        let image = self.gpu.image(&ImageShape { view, format, is_target: kind == ImageKind::Shadow, ..FLAT });
        self.empty.insert(kind, Rc::clone(&image));
        image
    }

    fn upload_image(&mut self, texture: &mut Texture) -> Option<Rc<Image>> {
        let pixels = texture.pixels()?;
        let (width, height, depth) = (texture.width, texture.height, texture.shape.depth());
        let has_mips = texture.wants_mips() && width.max(height) > 1;
        let image = match &texture.stored {
            Some(image) => {
                let image = Rc::clone(image);
                if image.used_in.get() == self.turn {
                    self.flush_partway();
                }
                image
            }
            None => {
                let (mips, format) = (if has_mips { mips_for(width, height) } else { 1 }, self.format_of(texture.format));
                self.gpu.image(&ImageShape { width, height, layers: depth, mips, format, view: view_of(texture.shape), ..FLAT })
            }
        };
        let bytes = match (pixels, texture.format) {
            (Pixels::Shorts(dots), PixelFormat::Rgba4 | PixelFormat::Rgb5A1) => {
                Cow::Owned(expand_shorts(dots, texture.format == PixelFormat::Rgb5A1))
            }
            _ => Cow::Borrowed(pixels.bytes()),
        };
        for (layer, part) in bytes.chunks_exact(bytes.len() / depth as usize).enumerate() {
            let part = if texture.is_flipped { Cow::Owned(flip_rows(part, part.len() / height as usize)) } else { Cow::Borrowed(part) };
            self.gpu.write_image(&image, layer as u32, &part);
        }
        if has_mips {
            self.leave(false);
            self.commands.push(Command::Mipmaps { image: Rc::clone(&image), layer: None });
        }
        texture.stored = Some(Rc::clone(&image));
        texture.finish_upload();
        Some(image)
    }

    /// Картинка, свежая.
    pub fn store_image(&mut self, store: &mut Store, key: Option<TextureKey>, kind: ImageKind) -> Rc<Image> {
        let Some(texture) = key.and_then(|key| store.texture_mut(key)) else { return self.empty_image(kind) };
        if let Some(image) = &texture.stored {
            // читать то, во что рисуют, нельзя: игра такое подставляет, только когда шейдеру эта картинка не нужна
            let is_drawn = Rc::ptr_eq(image, &self.at.to.color) || (!self.at.ignores_depth && self.at.to.is_depth(image));
            if is_drawn && self.is_preparing {
                return self.empty_image(kind);
            }
            if texture.is_uploaded() {
                return Rc::clone(image);
            }
        }
        if texture.role == Role::Target {
            return self.empty_image(kind);
        }
        let last = texture.stored.clone();
        self.upload_image(texture).or(last).unwrap_or_else(|| self.empty_image(kind))
    }

    pub fn class_of(&self, image: &Image, kind: ImageKind) -> Class {
        use TextureFormat::*;
        match image.format {
            _ if kind == ImageKind::Shadow => Class::Compare,
            Depth16Unorm | Depth24Plus | Depth32Float => Class::Exact,
            R32Float | Rg32Float | Rgba32Float if !self.gpu.has(Features::FLOAT32_FILTERABLE) => Class::Exact,
            _ => Class::Smooth,
        }
    }

    fn create_target(&mut self, store: &mut Store, key: TargetKey) -> Rc<StoredTarget> {
        let &RenderTarget { width, height, options, color, depth: depth_key, .. } = &store[key];
        let samples = if options.is_smooth { 4 } else { 1 };
        let format = self.format_of(options.format);
        let size = ImageShape { width, height, is_target: true, ..FLAT };
        let mips = if store[color].wants_mips() { mips_for(width, height) } else { 1 };
        let result = self.gpu.image(&ImageShape { layers: options.shape.depth(), view: view_of(options.shape), mips, format, ..size });
        store[color].stored = Some(Rc::clone(&result));
        let depth_format = match options.depth {
            DepthKind::None => None,
            DepthKind::Buffer => Some(TextureFormat::Depth32Float),
            DepthKind::Texture(format) => Some(self.format_of(format)),
        };
        let mut create_depth = |samples| depth_format.map(|format| self.gpu.image(&ImageShape { format, samples, ..size }));
        let is_draft = samples > 1;
        let plain_depth = if depth_key.is_some() || !is_draft { create_depth(1) } else { None };
        if let Some(key) = depth_key {
            store[key].stored = plain_depth.clone();
        }
        let depth = if is_draft { create_depth(samples) } else { plain_depth.clone() };
        let draft = is_draft.then(|| self.gpu.image(&ImageShape { format, samples, ..size }));
        let read_depth = if is_draft { plain_depth } else { None };
        Rc::new(StoredTarget { width, height, samples, color: result, draft, depth, read_depth })
    }

    pub fn target_of(&mut self, store: &mut Store, key: TargetKey) -> Rc<StoredTarget> {
        if let Some(known) = &store[key].stored {
            return Rc::clone(known);
        }
        let made = self.create_target(store, key);
        store[key].stored = Some(Rc::clone(&made));
        made
    }

    /// Экран: игра рисует в картинку, потом её показывают в окне.
    pub fn create_screen(gpu: &mut crate::device::Gpu, width: u32, height: u32) -> Rc<StoredTarget> {
        let size = ImageShape { width, height, is_target: true, ..FLAT };
        let color = gpu.image(&size);
        let depth = gpu.image(&ImageShape { format: TextureFormat::Depth32Float, ..size });
        Rc::new(StoredTarget { width, height, samples: 1, color, draft: None, depth: Some(depth), read_depth: None })
    }
}

impl StoredTarget {
    fn is_depth(&self, image: &Rc<Image>) -> bool {
        self.depth.as_ref().is_some_and(|depth| Rc::ptr_eq(depth, image))
    }
}

/// Правила чтения; у картинки, которой нет, самые простые.
pub fn sampling_of(store: &Store, key: Option<TextureKey>) -> Sampling {
    key.and_then(|key| store.texture(key)).map_or(Sampling::NEAREST, |texture| texture.sampling)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flip_rows_two_rows_swaps_them() {
        // Arrange
        let bytes = [1, 2, 3, 4];

        // Act
        let flipped = flip_rows(&bytes, 2);

        // Assert
        assert_eq!(flipped, [3, 4, 1, 2]);
    }

    #[test]
    fn mips_for_wide_picture_counts_down_to_one_dot() {
        // Arrange
        let sizes = [(1, 1), (256, 16), (300, 200)];

        // Act
        let mips = sizes.map(|(width, height)| mips_for(width, height));

        // Assert
        assert_eq!(mips, [1, 9, 9]);
    }
}
