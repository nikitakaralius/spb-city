use std::f64::consts::PI;

use crate::landmarks::city_landmarks::colors::LAMP_GOLD;
use crate::landmarks::city_landmarks::saint_isaacs_cathedral::colors::{ISAAC_PLINTH, ISAAC_RED_GRANITE, ISAAC_STONE};
use crate::landmarks::facade_kit::{add_pediment, arch_outline};
use shared::geometry::{LatheOptions, MeshBuilder, Polygon, add_flat_polygon};
use shared::js::{cos, sin};

/// Две угловые колоколенки с одной стороны собора
pub fn add_bell_towers(mesh: &mut MeshBuilder, turn: f64) {
    mesh.at(-538.5, -552.3, 36.6);
    for tower_side in [1.0, -1.0] {
        let tower_x = (if turn != 0.0 { 1.0 } else { -1.0 }) * 25.0;
        let tower_z = tower_side * 16.0;
        mesh.at(-538.5, -552.3, 36.6)
            .block(tower_x, 41.3, tower_z, 9.0, 2.2, 9.0, 2.0, ISAAC_STONE)
            .block(tower_x, 43.5, tower_z, 5.6, 7.4, 5.6, 2.0, ISAAC_STONE)
            .block(tower_x, 50.4, tower_z, 8.8, 0.9, 8.8, 15.0, ISAAC_PLINTH)
            .block(tower_x, 51.3, tower_z, 7.0, 1.1, 7.0, 2.0, ISAAC_STONE);
        for dx in [-1.0, 1.0] {
            for dz in [-1.0, 1.0] {
                mesh.column(tower_x + dx * 3.6, 43.5, tower_z + dz * 3.6, 0.42, 6.9, 16.0, ISAAC_RED_GRANITE);
            }
        }
        let tower_world_x = -538.5 + tower_x * cos((36.6 * PI) / 180.0) + tower_z * sin((36.6 * PI) / 180.0);
        let tower_world_y = -552.3 + tower_x * sin((36.6 * PI) / 180.0) - tower_z * cos((36.6 * PI) / 180.0);
        for i in (0..4).map(f64::from) {
            mesh.at(tower_world_x, tower_world_y, 36.6 + i * 90.0);
            add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 43.9, 2.4, 5.4, 1.2, 6), 2.84, [44.0, 46.0, 48.0]));
            add_pediment(mesh, 0.0, 51.3, 8.6, 1.9, 3.0, 4.4, ISAAC_PLINTH, false);
            mesh.lathe(
                0.0,
                46.0,
                2.86,
                &[[0.12, 0.0], [0.7, 0.1], [0.45, 0.8], [0.1, 1.3]],
                23.0,
                [120.0, 104.0, 70.0],
                LatheOptions::segments(8),
            );
        }
        mesh.at(tower_world_x, tower_world_y, 36.6);
        mesh.lathe(0.0, 52.4, 0.0, &[[3.3, 0.0], [3.3, 0.8]], 15.0, ISAAC_PLINTH, LatheOptions::segments(16))
            .dome(0.0, 53.2, 0.0, 3.2, 3.4, 11.0, LAMP_GOLD, LatheOptions::default())
            .lathe(0.0, 56.4, 0.0, &[[0.8, 0.0], [0.8, 1.6], [0.1, 2.8]], 11.0, LAMP_GOLD, LatheOptions::segments(12))
            .cross(0.0, 59.0, 0.0, 1.3);
    }
}
