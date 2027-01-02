//! Основа плиток: город, разложенный по плиткам, и сборщик сетки.

mod bridge_approach;
mod building_hits;
mod building_tile;
mod exclusions;
mod generator;
mod grid;
pub(crate) mod ground_mask;
mod junctions;
mod lots;
mod mesh;
mod obstacle_cells;
mod plan;
mod size_split;
mod street_roads;
mod street_tile;

pub use crate::landmarks::outer_landmarks::moscow_square::Plant;
pub use bridge_approach::{cap_height_near_bridge, is_on_bridge_approach, touches_bridge_approach};
pub use building_hits::{BuildingHits, GROUND_BASE};
pub use building_tile::{BuildingTile, Parapet, WallSet, WaterStairs};
pub use exclusions::{MASK_CLEARINGS, SKIPPED_BRIDGES, TREE_CLEARINGS, YARD_CLEARINGS};
pub use generator::CityGenerator;
pub use grid::{TileIndex, Tiled, bounds_of};
pub use ground_mask::{MaskDetail, paint_ground_mask};
pub use junctions::Junctions;
pub use lots::{ParkingSpot, PathStrip, PowerWire, TileLot, is_sleeping_district, parking_spots};
pub use mesh::{MeshMark, StreetSplit, TileMesh, TileMeshBuilder, Wall};
pub use obstacle_cells::{cells_under, obstacle_cells};
pub use plan::{CityPlan, GroundArea, Surroundings, ViewCorridor, open_district, tile_origin};
pub use size_split::SizeSplit;
pub use street_roads::{NearRoad, RoadSegment, nearest_road, road_segments};
pub use street_tile::{Instance, ParkedCar, StreetModel, StreetModels, StreetTile, YardPath};
