//! Дороги и езда: правила, высоты, разметка, знаки, расчёт машины.

pub mod controls;
pub mod drive;
mod lines;
pub mod obstacles;
mod painter;
pub mod posts;
pub mod rules;
pub mod signs;
pub(crate) mod smoothing;
mod strips;
pub mod surface;
mod track;
pub mod tyre;
pub mod vehicles;

pub use lines::StripRole;
pub use painter::{CrossingSpan, Mark, MarkKind, RoadPainter, StreetLayer};
pub use strips::{BridgeDeck, mark_roads_with_tracks};
pub use track::{DividerMode, LaneLayout, RoadTrack, TrackPoint};
