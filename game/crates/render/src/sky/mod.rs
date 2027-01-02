//! Небо: как его меняет погода и чем оно светит городу. Цвета времён суток в `time_of_day`.

mod light;
mod mesh;
mod under_weather;

pub use light::{SkyLight, sun_direction};
pub use mesh::add_sky;
pub use under_weather::{WeatherKind, sky_under_weather};
