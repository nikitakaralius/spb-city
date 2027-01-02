//! Город вокруг игрока: очередь плиток, их сборка в сетки, срок жизни и видимость.

mod around;
mod builder;
mod building;
mod kit;
mod levels;
mod local_details;
mod motion;
mod near_cornices;
mod neighbours;
mod streaming;
mod street;
mod surroundings;
#[cfg(not(target_arch = "wasm32"))]
mod threads;
mod tile;
mod visibility;

use around::WallShader;
pub use around::{Machine, Site, StreamMoment, TileGuest, Town, first_ready_radii};
pub use builder::{BuiltTile, SlowBuilder, TileBuilder, TileJob};
pub use local_details::LocalDetails;
pub use motion::Motion;
pub use neighbours::TownLawns;
pub use streaming::{
    KeptPlace, QUICK_READY_RADII, StreamCenter, StreamScene, Streaming, TileShelf, are_tiles_ready, loaded_distance, tile_center,
    tiles_around, view_distance_for_altitude,
};
pub use surroundings::city_surroundings;
#[cfg(not(target_arch = "wasm32"))]
pub use threads::BuilderThreads;
pub use tile::{RoofMesh, RoofObstacle, TownStreet, TownTile};
