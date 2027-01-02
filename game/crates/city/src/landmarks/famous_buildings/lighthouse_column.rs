use std::f64::consts::PI;

use crate::landmarks::{add_flat_roof, align_to_edge};
use shared::geometry::{LatheOptions, MeshBuilder};
use shared::js;

/// Колонна-маяк с фонарём и мачтой, что за объект неясно
pub fn build_lighthouse_column(builder: &mut MeshBuilder) {
    let shaft_color = [118.0, 116.0, 116.0];
    let collar_color = [78.0, 78.0, 80.0];
    let iron_color = [40.0, 42.0, 46.0];
    builder.at(-6414.2, 4732.5, 0.0);
    builder
        .lathe(
            0.0,
            0.0,
            0.0,
            &[[3.6, 0.0], [3.6, 0.5], [3.1, 0.5], [3.1, 1.0], [2.6, 1.0], [2.6, 1.5]],
            2.0,
            [150.0, 140.0, 134.0],
            LatheOptions { flat: true, ..LatheOptions::segments(12) },
        )
        .lathe(0.0, 1.5, 0.0, &[[1.75, 0.0], [1.7, 0.5], [1.55, 8.0], [1.4, 17.2]], 2.0, shaft_color, LatheOptions::segments(20));
    for [y, radius] in [[7.2, 1.56], [16.4, 1.42]] {
        builder.lathe(
            0.0,
            y,
            0.0,
            &[[radius, 0.0], [radius + 0.55, 0.5], [radius + 0.55, 1.0], [radius, 1.2]],
            2.0,
            collar_color,
            LatheOptions::segments(20),
        );
        for i in 0..8 {
            let angle = i as f64 * PI / 4.0;
            builder.bar(
                [js::cos(angle) * (radius + 0.45), y - 0.7, js::sin(angle) * (radius + 0.45)],
                [js::cos(angle) * (radius + 0.6), y + 1.7, js::sin(angle) * (radius + 0.6)],
                0.17,
                2.0,
                collar_color,
            );
        }
    }
    builder.lathe(0.0, 17.6, 0.0, &[[1.0, 0.0], [1.0, 1.9]], 19.0, [255.0, 214.0, 140.0], LatheOptions::segments(10)).lathe(
        0.0,
        19.5,
        0.0,
        &[[1.35, 0.0], [1.35, 0.2], [0.5, 0.9], [0.06, 1.4]],
        17.0,
        iron_color,
        LatheOptions::segments(12),
    );
    for i in 0..5 {
        let angle = i as f64 * 1.2566;
        builder.bar(
            [js::cos(angle) * 1.06, 17.6, js::sin(angle) * 1.06],
            [js::cos(angle) * 1.06, 19.5, js::sin(angle) * 1.06],
            0.07,
            17.0,
            iron_color,
        );
    }
    builder.bar([0.0, 20.6, 0.0], [0.0, 24.8, 0.0], 0.07, 17.0, iron_color);
    for y in [22.4, 24.5] {
        builder.bar([0.0, y, 0.0], [3.2, y, 0.0], 0.09, 17.0, iron_color);
    }
    builder
        .bar([3.2, 22.4, 0.0], [3.2, 24.5, 0.0], 0.07, 17.0, iron_color)
        .bar([0.0, 22.4, 0.0], [3.2, 24.5, 0.0], 0.09, 17.0, iron_color)
        .bar([0.0, 24.5, 0.0], [3.2, 22.4, 0.0], 0.09, 17.0, iron_color)
        .round(0.0, 0.0, 3.7);
    let base_corners = [[-6424.0, 4725.1], [-6407.2, 4720.7], [-6393.6, 4773.3], [-6410.5, 4777.6]];
    for i in 0..4 {
        let edge_length = align_to_edge(builder, base_corners[i], base_corners[(i + 1) % 4]);
        builder.block(0.0, 0.0, 0.0, edge_length + 0.6, 0.27, 0.6, 2.0, [120.0, 112.0, 108.0]);
    }
    add_flat_roof(builder, &base_corners, 0.25, 2.0, [176.0, 172.0, 166.0]);
}
