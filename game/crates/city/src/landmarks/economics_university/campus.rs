use crate::landmarks::facade_kit::{Facade, StripFaces};
use shared::geometry::MeshBuilder;

use crate::landmarks::economics_university::bank_kit::{BANK_OCHRE, BANK_ORIGIN, bank_to_world};
use shared::landmarks::SKEWED_AXIS_DEGREES;

/// Ставит сетку в координаты комплекса
pub fn use_campus_frame(mesh: &mut MeshBuilder, turn: f64) {
    mesh.at(BANK_ORIGIN[0], BANK_ORIGIN[1], SKEWED_AXIS_DEGREES + turn);
}

/// Ставит сетку в точку комплекса
pub fn place_campus(mesh: &mut MeshBuilder, x: f64, z: f64, turn: f64) -> &mut MeshBuilder {
    let [world_x, world_y] = bank_to_world([x, z]);
    mesh.at(world_x, world_y, SKEWED_AXIS_DEGREES + turn)
}

/// Путь по комплексу в координатах города
pub fn to_world_path(path: &[[f64; 2]]) -> Vec<[f64; 2]> {
    path.iter().copied().map(bank_to_world).collect()
}

/// Горизонтальные швы руста по фасаду
pub fn add_rustication(mesh: &mut MeshBuilder, facade: &Facade, depth: f64, from_y: f64, to_y: f64, step: f64) {
    let mut y = from_y;
    while y < to_y {
        facade.strip(mesh, depth - 0.1, depth + 0.03, y, y + 0.05, BANK_OCHRE, 15.0, StripFaces::FRONT_ONLY);
        y += step;
    }
}
