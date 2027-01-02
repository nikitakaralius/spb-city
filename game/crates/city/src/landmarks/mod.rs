//! Памятники: дворцы, соборы, мосты, корабли. Каждый строится своей функцией в общий сборщик.

pub mod cells;
pub mod facade_kit;
mod kit;

pub use kit::{add_clock_face, add_flat_roof, align_to_edge, align_to_edge_with_offset};
