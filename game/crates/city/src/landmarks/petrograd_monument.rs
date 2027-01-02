use shared::city::plantings::ROUND_PLAZA_CENTER;
use std::f64::consts::PI;

use crate::landmarks::city_landmarks::kit::add_man;
use shared::geometry::{LatheOptions, MeshBuilder, Rgb, TubeOptions};

const MONUMENT_GRANITE: Rgb = [114.0, 90.0, 76.0];

const MONUMENT_PAVING: Rgb = [150.0, 140.0, 132.0];

const MONUMENT_BRONZE: Rgb = [62.0, 70.0, 62.0];

/// Фигура на постаменте и камень рядом, какой памятник не ясно
pub fn add_petrograd_monument(mesh: &mut MeshBuilder) {
    mesh.at(ROUND_PLAZA_CENTER[0], ROUND_PLAZA_CENTER[1], 35.2 - 90.0);
    let octagon = LatheOptions { start_angle: PI / 8.0, flat: true, ..LatheOptions::segments(8) };
    mesh.lathe(0.0, 0.0, 0.0, &[[6.2, 0.0], [6.2, 0.3], [5.8, 0.36], [0.1, 0.37]], 2.0, MONUMENT_PAVING, LatheOptions::segments(32)).lathe(
        0.0,
        0.36,
        0.0,
        &[[3.0, 0.0], [3.0, 1.0], [2.8, 1.12], [0.1, 1.13]],
        16.0,
        MONUMENT_GRANITE,
        octagon,
    );
    mesh.block(0.0, 1.48, 0.0, 2.7, 0.5, 2.7, 16.0, MONUMENT_GRANITE)
        .block(0.0, 1.98, 0.0, 2.3, 0.2, 2.3, 16.0, MONUMENT_GRANITE)
        .beam([0.0, 2.18, 0.0], [0.0, 5.3, 0.0], [1.0, 1.0], [0.86, 0.86], 16.0, MONUMENT_GRANITE)
        .block(0.0, 5.3, 0.0, 2.05, 0.22, 2.05, 16.0, MONUMENT_GRANITE)
        .block(0.0, 5.52, 0.0, 1.6, 0.4, 1.6, 16.0, MONUMENT_GRANITE)
        .round(0.0, 0.0, 3.0);
    add_man(mesh, [0.0, 5.92, 0.0], 2.35, 23.0, MONUMENT_BRONZE);
    mesh.at(-438.8, 3153.2, 20.0)
        .tube(
            &[
                [-1.0, 0.1, 0.0, 0.3, 0.45],
                [-0.45, 0.45, 0.0, 0.75, 0.55],
                [0.1, 0.62, 0.0, 0.95, 0.58],
                [0.65, 0.4, 0.0, 0.6, 0.5],
                [1.05, 0.1, 0.0, 0.25, 0.35],
            ],
            2.0,
            [136.0, 134.0, 130.0],
            TubeOptions { segments: Some(7), steps: Some(2), ..TubeOptions::default() },
        )
        .solid(0.0, 0.0, 2.0, 1.0);
}
