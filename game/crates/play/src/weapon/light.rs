//! Свет на оружии и цвет дыма.

use shared::js;
use shared::math::Vec3;
use shared::view::CameraMatrices;

/// Свет сцены в осях камеры.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GunLight {
    pub sun: Vec3,
    pub sun_color: Vec3,
    pub sky: Vec3,
    pub earth: Vec3,
}

/// Краски неба: солнце, верх и низ.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkyColors {
    pub sun: Vec3,
    pub top: Vec3,
    pub bottom: Vec3,
}

impl GunLight {
    /// `sun`: откуда светит солнце в мире.
    pub fn new(camera: &CameraMatrices, sun: Vec3, sky: SkyColors) -> Self {
        Self {
            sun: camera.to_camera(sun),
            sun_color: sky.sun * 0.2,
            sky: sky.top * 0.7 + Vec3::splat(0.07),
            earth: sky.bottom * 0.6 + Vec3::splat(0.03),
        }
    }

    pub fn smoke_color(&self) -> [f64; 3] {
        let light = self.sky * 2.2 + self.sun_color * 2.0;
        light.to_array().map(|light| js::pow(light / (1.0 + light), 1.0 / 2.2))
    }
}
