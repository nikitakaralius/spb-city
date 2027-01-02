use std::f64::consts::PI;

use shared::js::{cos, sign, sin};
use shared::math::Vec3;

use crate::weapon::catalog::v;

const SIDES: usize = 8;

/// Сетка гильзы вдоль оси z: стенка корпуса, латунное донце (`base` равен 1) и две крышки.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Case {
    pub position: Vec<Vec3>,
    pub normal: Vec<Vec3>,
    pub base: Vec<f64>,
}

impl Case {
    fn quad(&mut self, points: [Vec3; 4], normals: [Vec3; 4], brass: f64) {
        for i in [0, 1, 2, 0, 2, 3] {
            self.position.push(points[i]);
            self.normal.push(normals[i]);
            self.base.push(brass);
        }
    }
}

pub fn build_case() -> Case {
    let rim: Vec<(f64, f64)> = (0..=SIDES)
        .map(|i| {
            let angle = (i as f64 / SIDES as f64) * PI * 2.0;
            (cos(angle), sin(angle))
        })
        .collect();
    let mut case = Case::default();
    for pair in rim.windows(2) {
        let ((ax, ay), (bx, by)) = (pair[0], pair[1]);
        let (a, b) = (v(ax, ay, 0.0), v(bx, by, 0.0));
        for (from, to, brass) in [(-0.5, 0.2, 0.0), (0.2, 0.5, 1.0)] {
            case.quad([v(ax, ay, from), v(bx, by, from), v(bx, by, to), v(ax, ay, to)], [a, b, b, a], brass);
        }
        for (z, brass) in [(-0.5, 0.0), (0.5, 1.0)] {
            case.quad([v(0.0, 0.0, z), v(ax, ay, z), v(bx, by, z), v(0.0, 0.0, z)], [v(0.0, 0.0, sign(z)); 4], brass);
        }
    }
    case
}
