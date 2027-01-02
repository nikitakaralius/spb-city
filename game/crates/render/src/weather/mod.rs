//! Погода в кадре: облака, осадки, молнии, капли на стекле.

mod aerial_clouds;
mod cloud_noise;
mod cloud_shadow;
mod clouds;
mod lens_drops;
mod lightning;
mod lite_clouds;
mod materials;
mod meshes;
mod precipitation;
mod system;
mod volume_clouds;

pub use system::{Weather, WeatherFrame, WeatherNews, WeatherStage, WeatherViewer};
