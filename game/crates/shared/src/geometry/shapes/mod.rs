//! Фигуры сборщика.

mod far;
mod flat;
mod large;
mod tube;
mod turned;

pub use large::{ArchOptions, HullOptions};
pub use tube::TubeOptions;
pub use turned::{LatheOptions, LatheUv, OnionOptions};
