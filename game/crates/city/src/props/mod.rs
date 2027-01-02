//! Предметы улиц: вывески, витрины, листва, заборы, мебель тротуаров, фонари, знаки.

pub(crate) mod coat;
mod facade_atlas;
mod fences;
mod foliage_atlas;
mod loose;
mod road_grid;
pub mod scatter;
pub(crate) mod shapes;
pub mod signs;
mod street_kit;
mod street_lamps;
mod window_trim;

pub use facade_atlas::{FACADE_ATLAS_HEIGHT, build_facade_atlas, paint_windows};
pub use fences::{FenceSegment, Fences};
pub use foliage_atlas::build_foliage_atlas;
pub use loose::{LooseKind, LooseProp, LooseProps};
pub use road_grid::SegmentGrid;
pub use street_kit::{KitSpots, Prop, Spot, StreetKit};
pub use street_lamps::{Lamp, LampKind, is_near_moika_road, street_lamps};
pub use window_trim::{NO_SHOPFRONT_ZONES, TrimPiece, TrimmedFacade, window_trim};
