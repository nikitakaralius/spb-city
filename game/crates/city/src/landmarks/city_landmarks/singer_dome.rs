use std::f64::consts::PI;

use crate::landmarks::city_landmarks::kit::add_man;
use shared::geometry::{LatheOptions, MeshBuilder};
use shared::js::{cos, sin};

/// Купол дома Зингера с глобусом
pub fn add_singer_dome(mesh: &mut MeshBuilder) {
    mesh.at(566.3, -377.6, -12.0)
        .lathe(
            0.0,
            18.0,
            0.0,
            &[[4.6, 0.0], [4.6, 9.4], [5.4, 9.8], [5.4, 10.5]],
            15.0,
            [150.0, 140.0, 134.0],
            LatheOptions { flat: true, ..LatheOptions::segments(8) },
        )
        .lathe(
            0.0,
            28.4,
            0.0,
            &[[5.2, 0.0], [4.9, 3.5], [3.9, 7.0], [2.4, 10.0], [1.4, 12.0]],
            18.0,
            [90.0, 120.0, 130.0],
            LatheOptions::segments(16),
        )
        .lathe(
            0.0,
            40.4,
            0.0,
            &[[1.4, -0.4], [2.2, 0.0], [2.2, 0.6], [1.2, 0.7], [1.2, 1.5]],
            23.0,
            [70.0, 96.0, 88.0],
            LatheOptions::segments(12),
        )
        .ball(0.0, 43.2, 0.0, [1.4, 1.4, 1.4], 18.0, [120.0, 170.0, 180.0], 14);
    for i in (0..8).map(f64::from) {
        let angle = (i / 8.0) * PI * 2.0;
        let mut previous = [5.25, 28.4];
        for ring_point in [[4.95, 31.9], [3.95, 35.4], [2.45, 38.4], [1.45, 40.4]] {
            mesh.bar(
                [cos(angle) * previous[0], previous[1], sin(angle) * previous[0]],
                [cos(angle) * ring_point[0], ring_point[1], sin(angle) * ring_point[0]],
                0.14,
                23.0,
                [70.0, 96.0, 88.0],
            );
            previous = ring_point;
        }
    }
    add_man(mesh, [1.7, 41.0, 0.0], 1.4, 23.0, [70.0, 96.0, 88.0]);
}
