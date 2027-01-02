//! Всё, во что может упереться машина рядом с точкой: стены, столбы, деревья, парапеты, другие машины.

mod gather;
mod tiles;
mod wall_gaps;

pub(super) use gather::AXLES;
pub use gather::{CarStreet, ForeignBlows, Obstacles, SceneryPosts};
pub use tiles::CarTiles;
pub use wall_gaps::{RoadGaps, cut_walls_at_roads};
