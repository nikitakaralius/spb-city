//! Оружие в осях камеры: где его держат и где это на экране.

use std::f64::consts::PI;

use shared::js::{self, cos, sin};
use shared::math::{Mat4, Vec3};
use shared::view::CameraMatrices;

use super::catalog::v;

/// Сдвиг и поворот: наклон, поворот, крен.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Placing {
    pub shift: Vec3,
    pub turn: Vec3,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

/// Сколько точек экрана на единицу по горизонтали и вертикали у оружия.
pub type GunLens = [f64; 2];

const WEAPON_FOV: f64 = 52.0;
const FORWARD: Vec3 = v(0.0, 0.0, -1.0);

pub fn rotate(Vec3 { x, y, z }: Vec3, Vec3 { x: pitch, y: yaw, z: roll }: Vec3) -> Vec3 {
    let (rx, ry) = (x * cos(roll) - y * sin(roll), x * sin(roll) + y * cos(roll));
    let (py, pz) = (ry * cos(pitch) - z * sin(pitch), ry * sin(pitch) + z * cos(pitch));
    v(rx * cos(yaw) + pz * sin(yaw), py, -rx * sin(yaw) + pz * cos(yaw))
}

impl Placing {
    pub const REST: Self = Self { shift: Vec3::ZERO, turn: Vec3::ZERO };

    pub const fn new(shift: Vec3, turn: Vec3) -> Self {
        Self { shift, turn }
    }

    /// Точка оружия в осях камеры.
    pub fn point(&self, point: Vec3) -> Vec3 {
        rotate(point, self.turn) + self.shift
    }

    /// Куда смотрит ствол.
    pub fn forward(&self) -> Vec3 {
        rotate(FORWARD, self.turn)
    }
}

impl Size {
    pub fn aspect(self) -> f64 {
        self.width / self.height
    }

    /// 0 на узком экране телефона, 1 на широком.
    pub fn breadth(self) -> f64 {
        js::clamp((self.width / self.height - 0.45) / 0.75, 0.0, 1.0)
    }

    /// Оружие рисуется своим углом обзора, он не зависит от прицеливания и бега.
    pub fn gun_lens(self) -> GunLens {
        let scale = (0.75 + 0.25 * self.breadth()) / js::tan((WEAPON_FOV * PI) / 360.0);
        [scale / self.aspect(), scale]
    }
}

fn to_world(camera: &Mat4, Vec3 { x, y, z }: Vec3, w: f64) -> Vec3 {
    let m = &camera.elements;
    let along = |i: usize| m[i] * x + m[i + 4] * y + m[i + 8] * z + m[i + 12] * w;
    v(along(0), along(1), along(2))
}

/// Точка из осей камеры в мир.
pub fn point_to_world(camera: &CameraMatrices, point: Vec3) -> Vec3 {
    to_world(&camera.world, point, 1.0)
}

/// Направление из осей камеры в мир.
pub fn direction_to_world(camera: &CameraMatrices, direction: Vec3) -> Vec3 {
    to_world(&camera.world, direction, 0.0)
}

/// Где в мире точка, которую игрок видит на оружии: у оружия и у мира разные углы обзора.
pub fn seen_at(camera: &CameraMatrices, lens: GunLens, Vec3 { x, y, z }: Vec3) -> Vec3 {
    let p = &camera.projection.elements;
    point_to_world(camera, v((x * lens[0]) / p[0], (y * lens[1]) / p[5], z))
}
