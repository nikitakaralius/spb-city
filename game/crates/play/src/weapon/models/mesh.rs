use indexmap::IndexMap;
use shared::js;
use shared::math::Vec3;

use crate::weapon::catalog::v;
use crate::weapon::names::Part;

pub type Rgb = [f64; 3];

/// Место, нормаль, цвет.
pub type Vertex = [f64; 9];

/// По три вершины на треугольник.
pub type Mesh = Vec<Vertex>;

pub type MeshParts = IndexMap<Part, Mesh>;

pub fn vertex(place: Vec3, normal: Vec3, color: Rgb) -> Vertex {
    [place.x, place.y, place.z, normal.x, normal.y, normal.z, color[0], color[1], color[2]]
}

/// Брусок со срезанными рёбрами: середина, размеры, цвет.
#[derive(Clone, Copy, Debug)]
pub struct Bar {
    pub at: Vec3,
    pub size: Vec3,
    pub bevel: f64,
    pub pitch: f64,
    pub yaw: f64,
    pub color: Rgb,
}

impl Bar {
    pub const fn new(at: Vec3, size: Vec3, color: Rgb) -> Self {
        Self { at, size, bevel: 0.2, pitch: 0.0, yaw: 0.0, color }
    }

    #[must_use]
    pub const fn bevel(self, bevel: f64) -> Self {
        Self { bevel, ..self }
    }

    #[must_use]
    pub const fn pitch(self, pitch: f64) -> Self {
        Self { pitch, ..self }
    }

    #[must_use]
    pub const fn yaw(self, yaw: f64) -> Self {
        Self { yaw, ..self }
    }
}

fn octagon(width: f64, height: f64, bevel: f64) -> [[f64; 2]; 8] {
    let cut = js::min(width, height) * bevel;
    let (x, y) = (width / 2.0, height / 2.0);
    [[x, -y + cut], [x, y - cut], [x - cut, y], [-x + cut, y], [-x, y - cut], [-x, -y + cut], [-x + cut, -y], [x - cut, -y]]
}

fn turning(pitch: f64, yaw: f64) -> impl Fn(Vec3) -> Vec3 {
    let (sin_pitch, cos_pitch, sin_yaw, cos_yaw) = (js::sin(pitch), js::cos(pitch), js::sin(yaw), js::cos(yaw));
    move |Vec3 { x, y, z }| {
        let (turned_y, turned_z) = (y * cos_pitch - z * sin_pitch, y * sin_pitch + z * cos_pitch);
        v(x * cos_yaw + turned_z * sin_yaw, turned_y, -x * sin_yaw + turned_z * cos_yaw)
    }
}

fn side_normal(from: [f64; 2], to: [f64; 2]) -> Vec3 {
    let edge = match js::hypot(&[to[0] - from[0], to[1] - from[1]]) {
        0.0 => 1.0,
        edge => edge,
    };
    v((to[1] - from[1]) / edge, (from[0] - to[0]) / edge, 0.0)
}

/// Копит вершины брусков.
#[derive(Debug, Default)]
pub struct MeshBuilder {
    /// На сколько сдвинуты все следующие бруски.
    pub shift: Vec3,
    pub mesh: Mesh,
}

impl MeshBuilder {
    pub fn bar(&mut self, bar: Bar) {
        let at = bar.at + self.shift;
        let turn = turning(bar.pitch, bar.yaw);
        let (front, back) = (-bar.size.z / 2.0, bar.size.z / 2.0);
        let profile = octagon(bar.size.x, bar.size.y, bar.bevel);
        let mut triangle = |normal: Vec3, points: [([f64; 2], f64); 3]| {
            let normal = turn(normal);
            self.mesh.extend(points.map(|([x, y], z)| vertex(turn(v(x, y, z)) + at, normal, bar.color)));
        };
        for (i, &from) in profile.iter().enumerate() {
            let to = profile[(i + 1) % profile.len()];
            let normal = side_normal(from, to);
            triangle(normal, [(from, front), (to, front), (to, back)]);
            triangle(normal, [(from, front), (to, back), (from, back)]);
            if i == 0 || i == profile.len() - 1 {
                continue;
            }
            triangle(v(0.0, 0.0, -1.0), [(profile[0], front), (from, front), (to, front)]);
            triangle(v(0.0, 0.0, 1.0), [(profile[0], back), (from, back), (to, back)]);
        }
    }

    /// Бруски, размеры и места которых умножены на `girth`.
    pub fn build(at: Vec3, girth: f64, bars: impl IntoIterator<Item = Bar>) -> Mesh {
        let mut builder = Self::default();
        for bar in bars {
            builder.bar(Bar { at: at + bar.at * girth, size: bar.size * girth, ..bar });
        }
        builder.mesh
    }
}
