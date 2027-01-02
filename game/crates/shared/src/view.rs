//! Где место в городе видно на экране и на миникарте.

use crate::js;
use crate::math::{Mat4, Vec3, Vec4};

/// Камера для расчётов: место в мире и проекция.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CameraMatrices {
    pub world: Mat4,
    pub projection: Mat4,
}

impl CameraMatrices {
    /// Направление мира в осях камеры.
    pub fn to_camera(&self, direction: Vec3) -> Vec3 {
        let along = |axis: usize| direction.dot(self.world.axis(axis));
        Vec3::new(along(0), along(1), along(2))
    }

    /// Место в координатах отсечения. Глубины нет, w это расстояние вперёд.
    pub fn to_clip(&self, point: Vec3) -> Vec4 {
        let p = &self.projection.elements;
        let Vec3 { x, y, z } = self.to_camera(point - self.world.position());
        Vec4::new(x * p[0] + z * p[8], y * p[5] + z * p[9], 0.0, -z)
    }

    /// Точка экрана над местом в городе, от 0 до 1 от левого верхнего угла. За спиной ничего.
    pub fn project(&self, point: Vec3) -> Option<[f64; 2]> {
        let p = &self.projection.elements;
        let Vec3 { x, y, z } = self.to_camera(point - self.world.position());
        let depth = -z;
        (depth >= 0.5 || depth.is_nan()).then(|| [0.5 + x * p[0] / depth / 2.0, 0.5 - y * p[5] / depth / 2.0])
    }
}

/// Место метки на экране, от -1 до 1. Цель сбоку или сзади прижимается к краю.
pub fn mark_place(clip: Vec4) -> [f64; 2] {
    let Vec4 { x, y, w: depth, .. } = clip;
    if depth < 0.1 {
        return [js::sign(js::or(x, 1.0)) * 0.8, -0.2];
    }
    [js::clamp(x / depth, -0.8, 0.8), js::clamp(y / depth, -0.75, 0.75)]
}

/// Переводит место в городе в точку миникарты, повёрнутой по взгляду игрока. Далёкое прижато к краю.
#[derive(Clone, Copy, Debug)]
pub struct MapPlace {
    viewer: [f64; 2],
    sin: f64,
    cos: f64,
    scale: f64,
    edge: f64,
}

impl MapPlace {
    pub fn new(viewer: [f64; 2], yaw: f64, scale: f64, edge: f64) -> Self {
        Self { viewer, sin: js::sin(yaw), cos: js::cos(yaw), scale, edge }
    }

    pub fn place(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        const NEAREST: f64 = 26.0;
        let (dx, dy) = ((x - self.viewer[0]) * self.scale, (self.viewer[1] - y) * self.scale);
        let length = js::or(js::hypot(&[dx, dy]), 1.0);
        let pull = js::clamp(length, NEAREST, self.edge) / length;
        [(dx * self.cos + dy * self.sin) * pull, (dy * self.cos - dx * self.sin) * pull]
    }
}
