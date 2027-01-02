//! Карта города: дома, дороги, вода и всё, что лежит в `city.bin`, вместе с ручными правками.

mod arches;
mod building_fixes;
mod buildings;
mod ceiling;
mod cut_passages;
mod decode;
mod fix_tables;
mod grid;
mod layers;
mod pack;
mod road_fixes;
mod road_profiles;
mod roads;

pub use arches::ArchIndex;
pub use buildings::{Arch, ArchSpot, Buildings, Passage};
pub use ceiling::BridgeCeiling;
pub use decode::City;
pub use grid::{CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_COUNT, TILE_ROWS, TILE_SIZE, hash01, project_lon_lat, tile_index_at};
pub use layers::{GreenPolygon, Path, PointOfInterest, StreetNode, WaterLine, WaterPolygon};
pub use pack::BadPack;
pub use road_fixes::is_on_extra_deck;
pub use roads::{Curb, Road};
