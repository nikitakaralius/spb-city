//! Деревья, кусты, изгороди, плющ и цветы.

mod foliage;
mod plants;
mod scatter;
mod trees;
mod trellis;

pub use foliage::PlantMesh;
pub use plants::PlantKind;
pub use scatter::{PlantedTile, ScatteredPlant, scatter_plants};
pub use trees::{Branch, TREE_SPECIES, TreeModel, build_tree, pick_tree_species};
pub use trellis::{HedgeSection, hedge_sections};
