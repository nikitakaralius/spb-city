//! Статуи и колонны из труб и шаров. Место у всех: x, высота подошвы, z в осях сборщика.

mod columns;
mod figure;
mod horse;
mod kit;
mod lion;
mod roof;
mod sphinx;

pub use columns::{ColumnShaft, add_capital, add_column_shaft};
pub use figure::{ArmPose, FigureOptions, add_statue};
pub use horse::{HorseOptions, add_horse};
pub use kit::with_far_box;
pub use lion::{LionOptions, LionPose, add_lion};
pub use roof::{BustOptions, RoofFigure, add_bust, add_double_eagle, add_roof_figure, add_winged_glory};
pub use sphinx::add_sphinx;
