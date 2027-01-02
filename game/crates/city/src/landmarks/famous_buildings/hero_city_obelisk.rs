use std::f64::consts::PI;

use crate::landmarks::facade_kit::add_roof_statue;
use shared::geometry::{LatheOptions, MeshBuilder, TubeOptions};
use shared::js;

use crate::landmarks::famous_buildings::kit::SPIRE_GOLD;
// ../facade-kit/build-winter-palace-facades.ts: addRoofStatue

/// Обелиск городу-герою с золотой звездой
pub fn build_hero_city_obelisk(builder: &mut MeshBuilder) {
    builder.at(2569.1, -903.7, 14.0);
    let granite_color = [166.0, 156.0, 150.0];
    let bronze_color = [92.0, 82.0, 58.0];
    let star_outline = |inner_radius: f64, outer_radius: f64, turn: f64| {
        (0..10)
            .map(|i| {
                let angle = (i as f64 * 36.0 + 90.0 + turn) * (PI / 180.0);
                let radius = if i & 1 != 0 { inner_radius } else { outer_radius };
                [js::cos(angle) * radius, js::sin(angle) * radius]
            })
            .collect::<Vec<_>>()
    };
    let base_star = star_outline(1.55, 2.5, 0.0);
    let top_star = star_outline(0.92, 1.5, 0.0);
    builder.lathe(
        0.0,
        0.6,
        0.0,
        &[[4.6, 0.0], [4.6, 0.9], [3.6, 1.0], [3.6, 2.0], [3.0, 2.1], [3.0, 3.2]],
        2.0,
        [150.0, 134.0, 126.0],
        LatheOptions { flat: true, start_angle: 54.0 * (PI / 180.0), ..LatheOptions::segments(5) },
    );
    for i in 0..10 {
        let next = (i as f64 + 1.0) % 10.0;
        let normal = [base_star[i][0] + base_star[next as usize][0], 0.0, base_star[i][1] + base_star[next as usize][1]];
        builder.face(
            [
                [base_star[next as usize][0], 3.6, base_star[next as usize][1]],
                [base_star[i][0], 3.6, base_star[i][1]],
                [top_star[i][0], 32.4, top_star[i][1]],
                [top_star[next as usize][0], 32.4, top_star[next as usize][1]],
            ],
            normal,
            16.0,
            granite_color,
        );
    }
    builder.lathe(0.0, 32.4, 0.0, &[[1.55, 0.0], [1.7, 0.4], [1.1, 1.0]], 11.0, SPIRE_GOLD, LatheOptions::segments(10));
    builder.lathe(
        0.0,
        3.6,
        0.0,
        &[[2.75, 0.0], [2.75, 0.4], [2.6, 0.5], [2.6, 3.4], [2.8, 3.6], [2.8, 4.0]],
        23.0,
        bronze_color,
        LatheOptions::segments(20),
    );
    for i in 0..14 {
        let angle = i as f64 / 14.0 * 6.2832;
        builder.at(2569.1, -903.7, 14.0 + angle / (PI / 180.0));
        add_roof_statue(builder, 0.0, 4.05, 2.65, 1.65, bronze_color, i % 3);
    }
    builder.at(2569.1, -903.7, 14.0);
    {
        let mut ring_path = vec![];
        for i in 0..=20 {
            let angle = i as f64 / 20.0 * 6.2832;
            ring_path.push([js::cos(angle) * 2.35, 13.2, js::sin(angle) * 2.35, 0.42, 0.42]);
        }
        builder.tube(&ring_path, 23.0, bronze_color, TubeOptions { segments: Some(6), steps: Some(1), ..TubeOptions::default() });
    }
    let gold_star = star_outline(0.8, 2.0, 0.0);
    for side in [1.0, -1.0] {
        builder.at(2569.1, -903.7, 14.0 + (if side > 0.0 { 0.0 } else { 180.0 }));
        builder.add_vertex([0.0, 35.4, 0.62], [0.0, 0.0, 1.0], 11.0, SPIRE_GOLD, [0.0, 0.0]);
        for i in 0..10 {
            let a = gold_star[i];
            let b = gold_star[(i + 1) % 10];
            let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
            let normal = [mid[0] * 0.5, mid[1] * 0.5, 1.0];
            let corners = [
                builder.add_vertex([0.0, 35.4, 0.62], normal, 11.0, SPIRE_GOLD, [0.0, 0.0]),
                builder.add_vertex([a[0], 35.4 + a[1], 0.0], normal, 11.0, SPIRE_GOLD, [0.0, 0.0]),
                builder.add_vertex([b[0], 35.4 + b[1], 0.0], normal, 11.0, SPIRE_GOLD, [0.0, 0.0]),
            ];
            builder.add_indices(&corners);
        }
    }
    builder.at(2569.1, -903.7, 14.0).bar([0.0, 32.6, 0.0], [0.0, 35.2, 0.0], 0.16, 11.0, SPIRE_GOLD).round(0.0, 0.0, 4.6);
}
