//! Город вокруг игрока: очередь плиток, их сборка в сетки, срок жизни и видимость.

mod builder;
mod motion;
mod streaming;
#[cfg(not(target_arch = "wasm32"))]
mod threads;

pub use builder::{BuiltTile, TileBuilder, TileJob};
pub use motion::Motion;
pub use streaming::{
    KeptPlace, QUICK_READY_RADII, StreamCenter, StreamScene, Streaming, TileShelf, are_tiles_ready, tile_center, tiles_around,
    view_distance_for_altitude,
};
#[cfg(not(target_arch = "wasm32"))]
pub use threads::BuilderThreads;
