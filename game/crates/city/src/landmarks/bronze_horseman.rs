//! Медный всадник.

use shared::geometry::{MeshBuilder, Rgb, TubeOptions};
use shared::landmarks::statues::{ArmPose, FigureOptions, HorseOptions, add_horse, add_statue};

/// Медный всадник на Гром-камне.
pub fn build_bronze_horseman(builder: &mut MeshBuilder, x: f64, y: f64) {
    const ROCK_COLOR: Rgb = [150.0, 134.0, 124.0];
    const BRONZE_COLOR: Rgb = [66.0, 78.0, 72.0];
    builder.at(x, y, 62.0);
    let sections = [
        [-8.0, 0.3, 0.5, 0.3],
        [-6.4, 1.2, 1.7, 0.9],
        [-4.4, 2.2, 2.3, 1.3],
        [-2.2, 3.2, 2.6, 1.6],
        [-0.2, 4.0, 2.7, 1.7],
        [2.0, 4.35, 2.6, 1.6],
        [3.9, 4.6, 2.2, 1.35],
        [5.2, 4.6, 1.5, 1.0],
    ];
    let jitter = [0.0, 0.16, -0.1, 0.12, -0.14, 0.1, -0.08, 0.06];
    let rings: [[[f64; 3]; 8]; 8] = std::array::from_fn(|index| {
        let [section_x, section_height, half_width, top_width] = sections[index];
        let overhang = if index == 7 {
            1.9
        } else if index == 6 {
            0.5
        } else {
            0.0
        };
        let offset = jitter[index];
        [
            [section_x - overhang * 0.55, 0.0, half_width * (if index > 5 { 0.8 } else { 1.0 })],
            [section_x + 0.1, section_height * 0.42 + overhang * 0.2, half_width * 1.04 + offset],
            [section_x, section_height * 0.86, top_width * 1.22 + offset],
            [section_x, section_height, top_width * 0.7],
            [section_x, section_height + 0.03, -top_width * 0.7],
            [section_x, section_height * 0.82, -top_width * 1.25 - offset],
            [section_x + 0.1, section_height * 0.4 + overhang * 0.2, -half_width * 1.02 + offset],
            [section_x - overhang * 0.55, 0.0, -half_width * (if index > 5 { 0.8 } else { 1.0 })],
        ]
    });
    for i in 0..7 {
        for k in 0..7 {
            builder.face(
                [rings[i][k], rings[i + 1][k], rings[i + 1][k + 1], rings[i][k + 1]],
                [
                    0.0,
                    1.0,
                    if k < 3 {
                        1.4
                    } else if k > 3 {
                        -1.4
                    } else {
                        0.0
                    },
                ],
                37.0,
                ROCK_COLOR,
            );
        }
    }
    for k in 1..6 {
        builder.face([rings[7][0], rings[7][k], rings[7][k + 1], rings[7][k + 1]], [1.0, 0.0, 0.0], 37.0, ROCK_COLOR);
    }
    builder.face([rings[7][0], rings[7][6], rings[7][7], rings[7][7]], [1.0, 0.0, 0.0], 37.0, ROCK_COLOR);
    builder.block(-1.0, -0.3, 0.0, 14.6, 0.55, 6.6, 2.0, [150.0, 132.0, 122.0]);
    add_horse(
        builder,
        [1.4, 3.98, 0.0],
        2.2,
        23.0,
        BRONZE_COLOR,
        HorseOptions { rear_angle: 0.5, has_saddle: true, reins: Some([0.42, 2.62, -0.12]), ..HorseOptions::default() },
    );
    add_statue(
        builder,
        [0.95, 7.98, 0.0],
        2.5,
        0.0,
        23.0,
        BRONZE_COLOR,
        FigureOptions {
            is_seated: true,
            right_arm: ArmPose::Forward,
            has_cloak: true,
            has_robe: false,
            has_wreath: true,
            ..FigureOptions::default()
        },
    );
    builder
        .tube(
            &[
                [-4.4, 2.4, 0.5, 0.1, 0.1],
                [-3.3, 2.95, -0.2, 0.17, 0.17],
                [-2.4, 3.3, 0.35, 0.17, 0.17],
                [-1.5, 3.75, -0.1, 0.15, 0.15],
                [-0.7, 4.2, 0.0, 0.08, 0.08],
            ],
            23.0,
            BRONZE_COLOR,
            TubeOptions { segments: Some(8), ..TubeOptions::default() },
        )
        .solid(-1.0, 0.0, 13.0, 5.0);
}
