//! Карта города: дома, дороги, вода и всё, что лежит в `city.bin`, вместе с ручными правками.

mod arches;
mod building_fixes;
mod buildings;
mod ceiling;
mod cut_passages;
mod decode;
mod district;
mod embankments;
mod fix_tables;
mod fountains;
mod grid;
mod layers;
mod letters;
mod pack;
mod piers;
pub mod plantings;
mod road_fixes;
mod road_profiles;
mod roads;

pub use arches::ArchIndex;
pub use buildings::{Arch, ArchSpot, Buildings, Passage};
pub use ceiling::BridgeCeiling;
pub use decode::City;
pub use district::{ConstructionSite, District, Lot, MetroCar, PowerLine, RowSection, row_section_placements};
pub use embankments::{RAILWAY_BRIDGE_LINE, RailwayBridgeSpan, has_embankment_stairs};
pub use fountains::{Basin, Fountain, Jet, extra_jets, fountains};
pub use grid::{CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_COUNT, TILE_ROWS, TILE_SIZE, hash01, project_lon_lat, tile_index_at};
pub use layers::{GreenPolygon, Path, PointOfInterest, StreetNode, WaterLine, WaterPolygon};
pub use letters::{LetterStream, decode_base64};
pub use pack::BadPack;
pub use piers::{is_pier_excluded, is_troitsky_bridge};
pub use road_fixes::is_on_extra_deck;
pub use roads::{Curb, Road};
