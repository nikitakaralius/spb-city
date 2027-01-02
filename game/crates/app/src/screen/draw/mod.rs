//! Чем рисуются панели: кисть в точках страницы, значки и тень.

mod brush;
pub mod shadow;
mod svg;

pub use brush::{Brush, DARK, Frame, Ink, KeyLook, WHITE, YELLOW};
pub use shadow::Shadow;
pub use svg::Icon;
