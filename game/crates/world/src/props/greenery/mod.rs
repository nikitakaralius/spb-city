//! Деревья, кусты, изгороди, плющ и цветы.

mod atlas;
mod culling;
mod foliage;
mod garden;
mod impostors;
mod layout;
mod leaves;
mod plants;
mod scatter;
mod trees;
mod trellis;

pub use foliage::PlantMesh;
pub use garden::{GreenMoment, Greenery};
pub use layout::{GreenLand, TownLand};
pub use plants::PlantKind;
pub use scatter::{PlantedTile, ScatteredPlant, scatter_plants};
pub use trees::{TREE_SPECIES, TreeModel, build_tree, pick_tree_species};
pub use trellis::{HedgeSection, hedge_sections};
