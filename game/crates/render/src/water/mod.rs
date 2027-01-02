//! Вода: волны и течение, поверхность, следы, брызги.

mod canvas;
mod materials;
mod panorama;
mod sea_map;
mod sea_mesh;
mod shaders;
mod ship_wakes;
mod shore_map;
mod shore_quads;
pub mod spray;
mod surface;
mod uniforms;
mod wake;
mod wake_mesh;
mod waves;

pub use panorama::{PanoramaFrame, PanoramaShot};
pub use sea_map::{SEA_MAP_HEIGHT, SEA_MAP_WIDTH, SeaMap};
pub use sea_mesh::sea_mesh;
pub use shaders::{lamp_glint_fragment, water_fragment, water_vertex};
pub use ship_wakes::{ShipWakes, Vessel, VesselPose};
pub use shore_map::{PierWake, WaterBoxes};
pub use shore_quads::WaterBox;
pub use surface::{WaterFrame, WaterStage, WaterSurface};
pub use uniforms::WaterUniforms;
pub use wake::{WakeBoat, wake_height};
pub use waves::{Sea, sin_hash, wave_shader};

/// Игрок глазами воды.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WaterViewer {
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub eye_height: f64,
    /// куда смотрит катер; None: его ещё не было
    pub boat_yaw: Option<f64>,
}
