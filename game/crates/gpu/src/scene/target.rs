use super::{PixelFormat, Sampling, Shape, TextureKey};
use crate::draw::StoredTarget;
use shared::math::Vec4;
use std::rc::Rc;

/// Глубина у картинки, в которую рисуют.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DepthKind {
    #[default]
    None,
    /// нужна только самому рисованию
    Buffer,
    /// её потом читают шейдеры: у неё есть своя картинка
    Texture(PixelFormat),
}

/// Какой должна быть картинка, в которую рисуют.
#[derive(Clone, Copy, Debug)]
pub struct TargetOptions {
    pub format: PixelFormat,
    pub sampling: Sampling,
    pub depth: DepthKind,
    /// сглаживать края: рисование идёт в черновик с четырьмя точками на каждую
    pub is_smooth: bool,
    pub has_mips: bool,
    pub shape: Shape,
}

impl Default for TargetOptions {
    fn default() -> Self {
        Self {
            format: PixelFormat::Rgba8,
            sampling: Sampling::LINEAR,
            depth: DepthKind::None,
            is_smooth: false,
            has_mips: false,
            shape: Shape::Flat,
        }
    }
}

/// Картинка, в которую рисуют. Саму картинку и её глубину материалы берут по ключам.
#[derive(Debug)]
pub struct RenderTarget {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) options: TargetOptions,
    /// картинка с результатом
    pub color: TextureKey,
    pub depth: Option<TextureKey>,
    /// куда рисовать: x, y, ширина, высота; строки снизу вверх
    pub viewport: Vec4,
    pub scissor: Vec4,
    pub is_scissored: bool,
    pub(crate) stored: Option<Rc<StoredTarget>>,
}

impl RenderTarget {
    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn options(&self) -> &TargetOptions {
        &self.options
    }
}
