//! Предметы города и зелень: модели, их копии, деревья, трава и ткань.

pub mod catalog;
#[allow(clippy::approx_constant, reason = "углы округлены так же, как в старой игре")]
pub mod greenery;
mod instances;
mod parapet_posts;
mod playground;
mod struts;
mod towers;

pub use catalog::PropModel;
pub use instances::{InstanceLists, PlacedProp, PropInstances};
pub use parapet_posts::place_parapet_posts;
pub use towers::{TowerKind, TowerSpot, Towers, split_towers};
