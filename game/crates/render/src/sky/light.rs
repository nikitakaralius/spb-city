use super::WeatherKind;
use super::under_weather::between;
use crate::time_of_day::Sky;
use gpu::scene::Uniforms;
use shared::js;
use shared::math::Vec3;

/// Направление на солнце или луну по углам в градусах.
pub fn sun_direction(azimuth: f64, elevation: f64) -> Vec3 {
    use std::f64::consts::PI;
    let (azimuth, elevation) = (azimuth * PI / 180.0, elevation * PI / 180.0);
    Vec3::new(js::sin(azimuth) * js::cos(elevation), js::sin(elevation), -js::cos(azimuth) * js::cos(elevation))
}

/// Чем небо зависит от настроек.
#[derive(Clone, Copy, Debug)]
pub struct SkyLight {
    /// отражённый свет, настройка `gi`
    pub indirect: f64,
    /// тени, настройка `shadow`
    pub shadow: f64,
    /// облегчённая картинка города: в ясную погоду без облаков
    pub is_city_graphics: bool,
    pub has_volume_clouds: bool,
}

impl SkyLight {
    /// Отдаёт небо шейдерам.
    pub fn show(&self, sky: &Sky, weather: WeatherKind, shared: &Uniforms) {
        shared.set("uSun", sun_direction(sky.azimuth, sky.elevation));
        sky.load_colors(shared);
        let is_cloudless = self.is_city_graphics && !self.has_volume_clouds && weather == WeatherKind::Clear;
        for (name, value) in [
            ("uGi", self.indirect),
            ("uShm", self.shadow),
            ("uNight", sky.night),
            ("uLit", sky.lit_windows),
            ("uCloud", if is_cloudless { 0.0 } else { sky.clouds }),
            ("uWinter", sky.winter),
            ("uAut", sky.autumn),
            ("uWet", sky.wetness),
        ] {
            shared.set(name, value);
        }
    }
}

impl Sky {
    /// Плавно ведёт небо к целевому.
    pub fn step(&mut self, goal: &Sky, dt: f64) {
        *self = between(self, goal, 1.0 - js::exp(-dt * 2.2));
        if (self.winter - goal.winter).abs() < 0.01 {
            self.winter = goal.winter;
        }
    }
}
