//! Предметы улиц: вывески, витрины, листва, заборы, мебель тротуаров, фонари, знаки.

mod facade_atlas;
mod foliage_atlas;

pub use facade_atlas::{FACADE_ATLAS_HEIGHT, build_facade_atlas, paint_windows};
pub use foliage_atlas::build_foliage_atlas;
