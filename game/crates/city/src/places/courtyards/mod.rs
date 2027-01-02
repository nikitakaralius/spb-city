//! Дворы: где в них свободные площадки и что там стоит.

mod furnish;
mod ground;
mod plots;

pub use furnish::furnish_yards;
pub use ground::tile_yards;
pub use plots::{YardGround, YardPlot, draw_yards, find_yards};
