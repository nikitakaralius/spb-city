use std::sync::Arc;

use crate::drawing::Canvas;
use crate::fonts::Fonts;

/// Раздаёт холсты. Копия дешёвая, шрифты у всех копий общие.
#[derive(Clone)]
pub struct Studio(Kind);

#[derive(Clone)]
enum Kind {
    Painting(Arc<Fonts>),
    Fingerprint,
}

impl Studio {
    /// Настоящие холсты. В программе шрифты берутся из системы, как в браузере, чего нет, из запаса. В вебе всегда запас.
    pub fn new() -> Self {
        Self(Kind::Painting(Arc::new(Fonts::system())))
    }

    /// Настоящие холсты только на запасных шрифтах: картинка одна и та же на любой машине.
    pub fn with_builtin_fonts() -> Self {
        Self(Kind::Painting(Arc::new(Fonts::builtin())))
    }

    /// Холсты для сверки: не рисуют, а смешивают вызовы в число, бит в бит как `FakeCanvas`.
    pub fn fingerprint() -> Self {
        Self(Kind::Fingerprint)
    }

    /// Новый прозрачный холст, `new OffscreenCanvas(width, height).getContext('2d')`.
    pub fn canvas(&self, width: u32, height: u32) -> Canvas {
        match &self.0 {
            Kind::Painting(fonts) => Canvas::painting(width, height, fonts.clone()),
            Kind::Fingerprint => Canvas::fingerprint(width, height),
        }
    }
}

impl Default for Studio {
    fn default() -> Self {
        Self::new()
    }
}
