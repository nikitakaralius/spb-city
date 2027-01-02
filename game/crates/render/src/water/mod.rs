//! Вода: волны и течение, поверхность, следы, брызги.

mod sea_map;
mod wake;
mod waves;

pub use sea_map::{SEA_MAP_HEIGHT, SEA_MAP_WIDTH, SeaMap};
pub use wake::{WakeBoat, wake_height};
pub use waves::{Sea, sin_hash, wave_shader};
