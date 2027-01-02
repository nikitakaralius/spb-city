//! Холст 2D без браузера: те же вызовы, что у `CanvasRenderingContext2D`, одинаковые в программе и в вебе. Буквы на странице рисует браузер.
//!
//! Холсты раздаёт [`Studio`]. Рисующий код не знает, что внутри: пиксели или «холст для сверки»,
//! который вместо рисования смешивает вызовы в число, как `FakeCanvas` в `client/scripts/worker-in-node.ts`.
//!
//! ```
//! use canvas::{Studio, TextAlign};
//!
//! let mut sign = Studio::with_builtin_fonts().canvas(256, 64);
//! sign.set_fill_style("#1d3f7a");
//! sign.fill_rect(0.0, 0.0, 256.0, 64.0);
//! sign.set_font("700 32px Arial");
//! sign.set_text_align(TextAlign::Center);
//! sign.set_fill_style("#fff");
//! sign.fill_text("Аптека", 128.0, 44.0);
//! assert_eq!(sign.image_data().data.len(), 256 * 64 * 4);
//! ```
//!
//! Чтобы отпечаток сошёлся со старой игрой, вызовы идут в том же порядке, что в JS. В цепочке
//! `ctx.fillStyle = ctx.strokeStyle = color` сначала ставится правое, то есть `strokeStyle`.

mod drawing;
mod fingerprint;
mod font_spec;
#[cfg(target_arch = "wasm32")]
#[path = "browser_fonts.rs"]
mod fonts;
#[cfg(not(target_arch = "wasm32"))]
mod fonts;
#[cfg(not(target_arch = "wasm32"))]
mod letters;
mod matrix;
mod outline;
mod paint;
mod raster;
mod studio;
mod style;

pub use drawing::{Canvas, ImageData};
pub use studio::Studio;
pub use style::{Blend, Gradient, LineCap, LineJoin, Rgba, Smoothing, Style, TextAlign, TextBaseline};
