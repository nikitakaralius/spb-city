//! Предметы улиц: вывески, витрины, листва, заборы, мебель тротуаров, фонари, знаки.

mod coat;
mod facade_atlas;
mod foliage_atlas;
mod loose;
mod shapes;
mod street_kit;

pub use facade_atlas::{FACADE_ATLAS_HEIGHT, build_facade_atlas, paint_windows};
pub use foliage_atlas::build_foliage_atlas;
pub use loose::{LooseKind, LooseProp, LooseProps};
pub use street_kit::{KitSpots, Prop, Spot, StreetKit};
