//! Основа плиток: город, разложенный по плиткам, и сборщик сетки.

mod bridge_approach;
mod building_hits;
mod exclusions;
mod grid;
mod junctions;
mod lots;
mod mesh;
mod obstacle_cells;
mod plan;
mod street_roads;

pub use bridge_approach::{cap_height_near_bridge, is_on_bridge_approach, touches_bridge_approach};
pub use building_hits::{BuildingHits, GROUND_BASE};
pub use exclusions::{MASK_CLEARINGS, SKIPPED_BRIDGES, TREE_CLEARINGS, YARD_CLEARINGS};
pub use grid::{TileIndex, Tiled, bounds_of};
pub use junctions::Junctions;
pub use lots::{ParkingSpot, PathStrip, PowerWire, TileLot, is_sleeping_district, parking_spots};
pub use mesh::{MeshMark, StreetSplit, TileMesh, TileMeshBuilder, Wall};
pub use obstacle_cells::{cells_under, obstacle_cells};
pub use plan::{CityPlan, GroundArea, Surroundings, ViewCorridor, tile_origin};
pub use street_roads::{NearRoad, RoadSegment, nearest_road, road_segments};
