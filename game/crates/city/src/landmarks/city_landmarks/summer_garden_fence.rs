use std::f64::consts::PI;

use crate::landmarks::city_landmarks::colors::LAMP_GOLD;
use crate::landmarks::city_landmarks::kit::PEDESTAL_GRANITE;
use shared::geometry::{LatheOptions, MeshBuilder};
use shared::js::cos;

/// Ограда Летнего сада со стороны Невы
pub fn add_summer_garden_fence(mesh: &mut MeshBuilder) {
    let degree = PI / 180.0;
    let grille_length = 228.0 / cos(23.9 * degree);
    mesh.at(907.0, 870.0, 23.9);
    let column_count = 36.0;
    let grille_z = 13.0;
    let column_granite = [196.0, 176.0, 168.0];
    for i in 0..column_count as i32 {
        let x = 12.0 + (f64::from(i) * (grille_length - 26.0)) / (column_count - 1.0);
        mesh.block(x, 0.0, grille_z, 1.25, 0.7, 1.25, 2.0, PEDESTAL_GRANITE).lathe(
            x,
            0.7,
            grille_z,
            &[[0.5, 0.0], [0.46, 0.6], [0.4, 4.6], [0.52, 4.8], [0.52, 5.1]],
            16.0,
            column_granite,
            LatheOptions::segments(14),
        );
        mesh.lathe(
            x,
            5.8,
            grille_z,
            if i % 2 != 0 {
                &[[0.2, 0.0], [0.34, 0.4], [0.42, 0.9], [0.2, 1.2], [0.3, 1.35], [0.05, 1.7]][..]
            } else {
                &[[0.2, 0.0], [0.46, 0.3], [0.5, 0.55], [0.1, 0.8], [0.05, 1.0]]
            },
            16.0,
            column_granite,
            LatheOptions::segments(14),
        );
        mesh.solid(x, grille_z, 1.2, 1.2);
        if f64::from(i) == column_count - 1.0 || i == 17 {
            continue;
        }
        let span_width = (grille_length - 26.0) / (column_count - 1.0) - 1.2;
        let span_center = x + (grille_length - 26.0) / (column_count - 1.0) / 2.0;
        mesh.block(span_center, 0.0, grille_z, span_width, 0.6, 0.5, 2.0, PEDESTAL_GRANITE)
            .block(span_center, 0.75, grille_z, span_width, 0.07, 0.07, 23.0, [38.0, 40.0, 42.0])
            .block(span_center, 3.7, grille_z, span_width, 0.07, 0.07, 23.0, [38.0, 40.0, 42.0])
            .solid(span_center, grille_z, span_width + 0.4, 0.4);
        for i in 0..16 {
            let x = span_center - span_width / 2.0 + ((f64::from(i) + 0.5) * span_width) / 16.0;
            mesh.block(x, 0.6, grille_z, 0.045, 3.6, 0.045, 23.0, [38.0, 40.0, 42.0])
                .block(x, 4.15, grille_z, 0.1, 0.34, 0.1, 11.0, LAMP_GOLD);
            if i % 2 != 0 {
                mesh.block(x, 3.82, grille_z, 0.42, 0.16, 0.06, 11.0, LAMP_GOLD)
                    .lathe(x, 2.2, grille_z + 0.05, &[[0.01, 0.02], [0.01, 0.0]], 23.0, [38.0, 40.0, 42.0], LatheOptions::segments(3))
                    .block(x - 0.13, 1.0, grille_z, 0.035, 2.5, 0.05, 23.0, [38.0, 40.0, 42.0])
                    .block(x + 0.13, 1.0, grille_z, 0.035, 2.5, 0.05, 23.0, [38.0, 40.0, 42.0])
                    .block(x, 2.15, grille_z, 0.3, 0.3, 0.07, 11.0, LAMP_GOLD)
                    .block(x, 2.2, grille_z, 0.2, 0.2, 0.1, 23.0, [38.0, 40.0, 42.0]);
            }
        }
    }
}
