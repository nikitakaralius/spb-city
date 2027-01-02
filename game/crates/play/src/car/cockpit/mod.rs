//! Салон «Классики» глазами водителя.

mod atlas;
mod build;
mod motion;
mod screen;

pub use atlas::{WallClock, dashboard_atlas};
pub use build::{CockpitMesh, cockpit_mesh, windshield_glass};
pub use motion::{CockpitMotion, CockpitPose, CockpitWeather, MirrorCar};
pub use screen::{Cockpit, cabin_to_screen};
