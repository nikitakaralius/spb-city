//! Фасады памятников: окна, фронтоны, колонны, балюстрады, портики и целые стены по ломаной.

mod facade;
mod parts;
mod portico;
mod winter_palace;

pub use facade::{Colonnade, Facade, FacadeBelt, FacadeSpec, FloorRow, RoofSlope, StripFaces, WindowBay, WindowOrnament, build_facade};
pub use parts::{
    Capital, ColumnStyle, STATUE_PATINA, TRIM_WHITE, WindowStyle, add_balustrade, add_column, add_pediment, add_window, arch_outline,
};
pub use portico::{PorticoStyle, add_portico};
pub use winter_palace::{add_roof_statue, add_urn, build_winter_palace_facades};
