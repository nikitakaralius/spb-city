use std::f64::consts::PI;

use shared::geometry::MeshBuilder;
use shared::js::{atan2, hypot};

/// Ставит сетку посередине стены между двумя точками, возвращает длину стены
pub fn place_between(mesh: &mut MeshBuilder, from: [f64; 2], to: [f64; 2]) -> f64 {
    mesh.at((from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0, (atan2(to[1] - from[1], to[0] - from[0]) * 180.0) / PI);
    hypot(&[to[0] - from[0], to[1] - from[1]])
}
