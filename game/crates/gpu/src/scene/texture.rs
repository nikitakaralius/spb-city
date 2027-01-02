use crate::device::Image;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::OnceLock;
use wgpu::TextureFormat;

/// Точки картинки в памяти, строка за строкой.
#[derive(Clone, Debug, PartialEq)]
pub enum Pixels {
    Bytes(Vec<u8>),
    /// упакованные точки или половинные числа с плавающей точкой
    Shorts(Vec<u16>),
    Floats(Vec<f32>),
}

impl Pixels {
    pub fn bytes(&self) -> &[u8] {
        match self {
            Pixels::Bytes(list) => list,
            Pixels::Shorts(list) => bytemuck::cast_slice(list),
            Pixels::Floats(list) => bytemuck::cast_slice(list),
        }
    }
}

/// Как записана точка.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PixelFormat {
    Rgba8,
    /// две байта на точку: по четыре бита на всё; в видеокарте становится Rgba8
    Rgba4,
    /// два байта на точку: по пять бит на цвет и бит прозрачности; в видеокарте становится Rgba8
    Rgb5A1,
    Rgba16F,
    Rgba32F,
    /// три числа в 11 битах; где видеокарта в них рисовать не умеет, берётся Rgba16F
    Rg11B10F,
    Rg8,
    Rg16F,
    Rg32F,
    R8,
    R16F,
    R32F,
    Depth16,
    Depth24,
    /// глубина кадра: хранится наоборот, 1 у глаз, 0 вдали
    Depth32F,
}

impl PixelFormat {
    /// Вид картинки в видеокарте.
    pub(crate) fn stored(self, has_small_floats: bool) -> TextureFormat {
        match self {
            PixelFormat::Rgba8 | PixelFormat::Rgba4 | PixelFormat::Rgb5A1 => TextureFormat::Rgba8Unorm,
            PixelFormat::Rg11B10F if has_small_floats => TextureFormat::Rg11b10Ufloat,
            PixelFormat::Rgba16F | PixelFormat::Rg11B10F => TextureFormat::Rgba16Float,
            PixelFormat::Rgba32F => TextureFormat::Rgba32Float,
            PixelFormat::Rg8 => TextureFormat::Rg8Unorm,
            PixelFormat::Rg16F => TextureFormat::Rg16Float,
            PixelFormat::Rg32F => TextureFormat::Rg32Float,
            PixelFormat::R8 => TextureFormat::R8Unorm,
            PixelFormat::R16F => TextureFormat::R16Float,
            PixelFormat::R32F => TextureFormat::R32Float,
            PixelFormat::Depth16 => TextureFormat::Depth16Unorm,
            PixelFormat::Depth24 => TextureFormat::Depth24Plus,
            PixelFormat::Depth32F => TextureFormat::Depth32Float,
        }
    }
}

/// Плоская картинка, стопка слоёв или объём.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Flat,
    Layers(u32),
    Volume(u32),
}

impl Shape {
    pub(crate) fn depth(self) -> u32 {
        match self {
            Shape::Flat => 1,
            Shape::Layers(depth) | Shape::Volume(depth) => depth,
        }
    }
}

/// Что читать за краем картинки.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Wrap {
    #[default]
    Clamp,
    Repeat,
    Mirror,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MagFilter {
    #[default]
    Nearest,
    Linear,
}

/// Как читать, когда точка экрана больше точки картинки.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MinFilter {
    #[default]
    Nearest,
    Linear,
    /// ближайшая уменьшенная копия
    LinearMipNearest,
    NearestMipLinear,
    /// смесь двух соседних копий
    LinearMipLinear,
}

impl MinFilter {
    pub(crate) fn uses_mips(self) -> bool {
        !matches!(self, MinFilter::Nearest | MinFilter::Linear)
    }
}

/// Правила чтения картинки.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Sampling {
    pub wrap_x: Wrap,
    pub wrap_y: Wrap,
    pub wrap_z: Wrap,
    pub mag: MagFilter,
    pub min: MinFilter,
    /// до 16
    pub anisotropy: u16,
}

impl Default for Sampling {
    fn default() -> Self {
        Self::NEAREST
    }
}

impl Sampling {
    pub const NEAREST: Self = Self {
        wrap_x: Wrap::Clamp,
        wrap_y: Wrap::Clamp,
        wrap_z: Wrap::Clamp,
        mag: MagFilter::Nearest,
        min: MinFilter::Nearest,
        anisotropy: 1,
    };
    pub const LINEAR: Self = Self { mag: MagFilter::Linear, min: MinFilter::Linear, ..Self::NEAREST };
    /// С уменьшенными копиями.
    pub const SMOOTH: Self = Self { mag: MagFilter::Linear, min: MinFilter::LinearMipLinear, ..Self::NEAREST };

    /// Повторять по ширине и высоте.
    pub const fn repeated(mut self) -> Self {
        self.wrap_x = Wrap::Repeat;
        self.wrap_y = Wrap::Repeat;
        self
    }

    pub const fn with_anisotropy(mut self, anisotropy: u16) -> Self {
        self.anisotropy = anisotropy;
        self
    }
}

/// Откуда берётся содержимое.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    Pixels,
    /// в неё рисуют: своего содержимого в памяти нет
    Target,
}

/// Картинка для шейдеров.
#[derive(Debug)]
pub struct Texture {
    pub width: u32,
    pub height: u32,
    pub shape: Shape,
    pub format: PixelFormat,
    pub sampling: Sampling,
    /// строить уменьшенные копии после загрузки
    pub has_mips: bool,
    /// строки в памяти идут сверху вниз: при загрузке перевернуть
    pub is_flipped: bool,
    pixels: Option<Pixels>,
    frees: bool,
    version: u32,
    pub(crate) role: Role,
    pub(crate) stored: Option<Rc<Image>>,
    pub(crate) uploaded: Cell<u32>,
}

impl Texture {
    /// Картинка из чисел: точки не сглаживаются, строки идут снизу вверх.
    pub fn new(width: u32, height: u32, format: PixelFormat, pixels: Pixels) -> Self {
        Self {
            width,
            height,
            shape: Shape::Flat,
            format,
            sampling: Sampling::NEAREST,
            has_mips: false,
            is_flipped: false,
            pixels: Some(pixels),
            frees: false,
            version: 1,
            role: Role::Pixels,
            stored: None,
            uploaded: Cell::new(0),
        }
    }

    /// Нарисованная на холсте: строки сверху вниз, сглажена и уменьшается.
    pub fn painted(width: u32, height: u32, rgba: Vec<u8>) -> Self {
        Self {
            sampling: Sampling::SMOOTH,
            has_mips: true,
            is_flipped: true,
            ..Self::new(width, height, PixelFormat::Rgba8, Pixels::Bytes(rgba))
        }
    }

    pub(crate) fn target(width: u32, height: u32, shape: Shape, format: PixelFormat, sampling: Sampling, has_mips: bool) -> Self {
        let empty = Self::new(width, height, format, Pixels::Bytes(Vec::new()));
        Self { shape, sampling, has_mips, pixels: None, role: Role::Target, ..empty }
    }

    pub fn with_shape(mut self, shape: Shape) -> Self {
        self.shape = shape;
        self
    }

    pub fn with_sampling(mut self, sampling: Sampling) -> Self {
        self.sampling = sampling;
        self
    }

    pub fn with_mips(mut self) -> Self {
        self.has_mips = true;
        self
    }

    /// После загрузки в видеокарту точки из памяти выбрасываются.
    pub fn freed_after_upload(mut self) -> Self {
        self.frees = true;
        self
    }

    pub fn pixels(&self) -> Option<&Pixels> {
        self.pixels.as_ref()
    }

    /// Правит точки; картинка загрузится заново.
    pub fn edit(&mut self) -> Option<&mut Pixels> {
        self.version += 1;
        self.pixels.as_mut()
    }

    /// Меняет точки целиком, размер прежний.
    pub fn set_pixels(&mut self, pixels: Pixels) {
        self.pixels = Some(pixels);
        self.version += 1;
    }

    /// Последнее изменение уже в видеокарте.
    pub fn is_uploaded(&self) -> bool {
        self.stored.is_some() && (self.role == Role::Target || self.uploaded.get() == self.version)
    }

    /// Видеокарта забывает картинку; понадобится снова, загрузится заново.
    pub fn dispose(&mut self) {
        self.stored = None;
        self.uploaded.set(0);
    }

    pub(crate) fn wants_mips(&self) -> bool {
        self.has_mips && self.sampling.min.uses_mips()
    }

    pub(crate) fn finish_upload(&mut self) {
        self.uploaded.set(self.version);
        if self.frees {
            self.pixels = None;
        }
    }
}

type Table = [[u8; 4]; 65536];

fn create_table(expand: impl Fn(u16) -> [u8; 4]) -> Box<Table> {
    let list: Vec<[u8; 4]> = (0..=u16::MAX).map(expand).collect();
    list.into_boxed_slice().try_into().expect("точек ровно 65536")
}

fn expand_fifths(dot: u16) -> [u8; 4] {
    let fifth = |value: u16| (f64::from(value & 31) * 255. / 31.).round() as u8;
    [fifth(dot >> 11), fifth(dot >> 6), fifth(dot >> 1), (dot & 1) as u8 * 255]
}

fn expand_fourths(dot: u16) -> [u8; 4] {
    [12, 8, 4, 0].map(|shift| ((dot >> shift) & 15) as u8 * 17)
}

/// Точка в двух байтах: пять бит на цвет и бит прозрачности либо по четыре бита на всё.
pub(crate) fn expand_shorts(source: &[u16], has_alpha_bit: bool) -> Vec<u8> {
    static FIFTHS: OnceLock<Box<Table>> = OnceLock::new();
    static FOURTHS: OnceLock<Box<Table>> = OnceLock::new();
    let table = if has_alpha_bit {
        FIFTHS.get_or_init(|| create_table(expand_fifths))
    } else {
        FOURTHS.get_or_init(|| create_table(expand_fourths))
    };
    source.iter().flat_map(|&dot| table[dot as usize]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expand_shorts_every_dot_spreads_to_full_bytes() {
        // Arrange
        let dots: Vec<u16> = (0..=u16::MAX).collect();
        let share = |value: u16, most: f64| (f64::from(value) * 255. / most).round() as u8;
        let fourths: Vec<u8> =
            dots.iter().flat_map(|dot| [dot >> 12, (dot >> 8) & 15, (dot >> 4) & 15, dot & 15].map(|part| share(part, 15.))).collect();
        let fifths: Vec<u8> = dots
            .iter()
            .flat_map(|dot| [share(dot >> 11, 31.), share((dot >> 6) & 31, 31.), share((dot >> 1) & 31, 31.), share(dot & 1, 1.)])
            .collect();

        // Act
        let spread = [expand_shorts(&dots, false), expand_shorts(&dots, true)];

        // Assert
        assert!(spread == [fourths, fifths]);
    }
}
