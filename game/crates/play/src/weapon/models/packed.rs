use indexmap::IndexMap;
use shared::js;
use shared::math::Vec3;

use super::mesh::{Mesh, MeshParts, Rgb, vertex};
use crate::weapon::names::{Part, WeaponName};

/// Сколько делений упакованной модели в одном метре.
pub const SCALE: f64 = 20000.0;
const TRIANGLE: usize = 10;

/// Детали модели. Треугольник это десять чисел: номер цвета и три точки.
#[derive(Clone, Debug, Default)]
pub struct Packed {
    pub palette: Vec<Rgb>,
    pub parts: IndexMap<Part, Vec<i16>>,
}

impl Packed {
    pub fn unpack(&self) -> MeshParts {
        self.parts.iter().map(|(&part, values)| (part, self.unpack_values(values))).collect()
    }

    pub fn unpack_part(&self, part: Part) -> Option<Mesh> {
        self.parts.get(&part).map(|values| self.unpack_values(values))
    }

    fn unpack_values(&self, values: &[i16]) -> Mesh {
        values.as_chunks().0.iter().flat_map(|triangle| self.unpack_triangle(triangle)).collect()
    }

    fn unpack_triangle(&self, triangle: &[i16; TRIANGLE]) -> Mesh {
        let corner = |i: usize| Vec3::from_slice(&[1, 2, 3].map(|axis| f64::from(triangle[i * 3 + axis]) / SCALE));
        let points = [corner(0), corner(1), corner(2)];
        let normal = (points[1] - points[0]).cross(points[2] - points[0]);
        let length = match js::hypot(&normal.to_array()) {
            0.0 => 1.0,
            length => length,
        };
        points.map(|point| vertex(point, normal.map(|value| value / length), self.palette[triangle[0] as usize])).to_vec()
    }
}

/// Упакованное оружие и его собственные сменные модули.
#[derive(Clone, Debug, Default)]
pub struct GunModel {
    pub body: Packed,
    pub modules: Packed,
}

/// Все модели. `shared`: модули, общие для всего оружия.
#[derive(Clone, Debug, Default)]
pub struct GunModels {
    pub guns: IndexMap<WeaponName, GunModel>,
    pub shared: Option<Packed>,
}
