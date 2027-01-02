use std::f64::consts::PI;

use shared::geometry::{LatheOptions, MeshBuilder, TubeOptions};
use shared::js;
use shared::landmarks::statues::{LionOptions, add_lion};

use crate::landmarks::economics_university::bank_kit::add_flat_strip;

/// Банковский мост: грифоны с золотыми крыльями, фонари, решётки, настил
pub fn add_bank_bridge(mesh: &mut MeshBuilder) {
    let pedestal_stone = [116.0, 121.0, 118.0];
    let gold = [236.0, 178.0, 62.0];
    let deck_height = |x: f64| 0.27 + 0.8 * js::max(0.0, 1.0 - x.abs() / 10.35);
    for [griffin_x, griffin_z] in [[-10.9, -1.6], [-10.9, 1.6], [10.9, -1.6], [10.9, 1.6]] {
        mesh.at(509.6, -765.8, -49.7);
        let inward = if griffin_x < 0.0 { 1.0 } else { -1.0 };
        let pedestal_x = griffin_x - inward * 0.2;
        mesh.block(pedestal_x, 0.0, griffin_z, 2.16, 0.26, 1.02, 17.0, pedestal_stone)
            .block(pedestal_x, 0.26, griffin_z, 2.0, 0.56, 0.9, 17.0, pedestal_stone)
            .block(pedestal_x, 0.82, griffin_z, 2.1, 0.08, 0.98, 17.0, [58.0, 60.0, 58.0])
            .solid(pedestal_x, griffin_z, 2.1, 0.95);
        add_lion(
            mesh,
            [griffin_x - inward * 0.05, 0.9, griffin_z],
            1.62,
            if inward > 0.0 { 0.0 } else { PI },
            23.0,
            [46.0, 46.0, 44.0],
            LionOptions { has_gilt_wings: true, ..LionOptions::default() },
        );
        let lamp_x = griffin_x + inward * 0.36;
        mesh.tube(
            &[
                [lamp_x - inward * 0.02, 2.56, griffin_z, 0.07, 0.09],
                [lamp_x - inward * 0.2, 2.66, griffin_z, 0.05, 0.06],
                [lamp_x - inward * 0.34, 3.0, griffin_z, 0.034, 0.034],
                [lamp_x - inward * 0.26, 3.45, griffin_z, 0.032, 0.032],
                [lamp_x - inward * 0.02, 3.66, griffin_z, 0.032, 0.032],
                [lamp_x + inward * 0.16, 3.64, griffin_z, 0.03, 0.03],
            ],
            11.0,
            gold,
            TubeOptions { segments: Some(7), steps: Some(2), ..TubeOptions::default() },
        );
        mesh.lathe(
            lamp_x + inward * 0.16,
            3.52,
            griffin_z,
            &[[0.215, 0.0], [0.25, 0.05], [0.22, 0.09], [0.12, 0.14], [0.05, 0.17], [0.05, 0.22], [0.01, 0.27]],
            11.0,
            gold,
            LatheOptions::segments(14),
        )
        .ball(lamp_x + inward * 0.16, 3.38, griffin_z, [0.2, 0.19, 0.2], 19.0, [255.0, 240.0, 214.0], 14);
        for i in 0..12 {
            let angle = i as f64 / 12.0 * 2.0 * PI;
            mesh.ball(
                lamp_x + inward * 0.16 + js::cos(angle) * 0.245,
                3.6,
                griffin_z + js::sin(angle) * 0.245,
                [0.028, 0.04, 0.028],
                11.0,
                gold,
                4,
            );
        }
    }
    mesh.at(508.7, -765.05, -49.73);
    for side_z in [-1.0, 1.0] {
        for side_x in [-1.0, 1.0] {
            let anchor_x = if side_x < 0.0 { -9.05 } else { 11.35 };
            let anchor_z = side_z * 1.6 - 0.2;
            let cable_point = |t: f64| {
                [anchor_x * (1.0 - t), 2.33 - 1.55 * t + 0.5 * t * t, anchor_z + (side_z * 1.33 - anchor_z) * js::min(1.0, t * 3.0)]
            };
            for i in 0..5 {
                let from = cable_point(i as f64 / 5.0);
                let to = cable_point((i as f64 + 1.0) / 5.0);
                mesh.bar(from, to, 0.032, 23.0, [62.0, 70.0, 66.0]);
                if i != 0 {
                    mesh.ball(from[0], from[1], from[2], [0.075, 0.075, 0.06], 23.0, [62.0, 70.0, 66.0], 6);
                    let deck_y = deck_height(from[0]);
                    if from[1] > deck_y + 0.1 {
                        mesh.bar([from[0], deck_y - 0.25, from[2]], from, 0.018, 23.0, [62.0, 70.0, 66.0]);
                    }
                }
            }
        }
    }
    for side in [-1.0, 1.0] {
        let panel_width = 1.985;
        for panel in 0..10 {
            let center_x = -8.75 + (f64::from(panel) + 0.5) * panel_width;
            let rail_z = side * 1.2;
            let left_x = center_x - panel_width / 2.0;
            let right_x = center_x + panel_width / 2.0;
            let left_y = deck_height(left_x);
            let right_y = deck_height(right_x);
            let center_y = deck_height(center_x);
            let fan_radius = 0.88;
            let fan_point = |angle: f64, radius: f64| {
                [
                    center_x + js::cos(angle) * radius,
                    center_y + 0.06 + js::sin(angle) * radius + (deck_height(center_x + js::cos(angle) * radius) - center_y),
                    rail_z,
                ]
            };
            let iron_color = [52.0, 60.0, 56.0];
            mesh.bar([left_x, left_y + 1.02, rail_z], [right_x, right_y + 1.02, rail_z], 0.028, 23.0, iron_color);
            add_flat_strip(mesh, [left_x, left_y + 0.06, rail_z], [right_x, right_y + 0.06, rail_z], 0.04, iron_color);
            mesh.bar([left_x, left_y - 0.1, rail_z], [left_x, left_y + 1.08, rail_z], 0.026, 23.0, iron_color);
            mesh.ball(left_x, left_y + 1.12, rail_z, [0.05, 0.05, 0.05], 23.0, iron_color, 6);
            for i in 0..=10 {
                add_flat_strip(mesh, fan_point(i as f64 / 10.0 * PI, 0.2), fan_point(i as f64 / 10.0 * PI, fan_radius), 0.026, iron_color);
            }
            for (arc_radius, arc_steps) in [(0.2, 5), (0.56, 7), (fan_radius, 10)] {
                for i in 0..arc_steps {
                    add_flat_strip(
                        mesh,
                        fan_point(i as f64 / f64::from(arc_steps) * PI, arc_radius),
                        fan_point((i as f64 + 1.0) / f64::from(arc_steps) * PI, arc_radius),
                        0.034,
                        iron_color,
                    );
                }
            }
            for [curl_x, curl_y] in [[left_x + 0.17, left_y + 0.84], [right_x - 0.17, right_y + 0.84]] {
                for i in 0..6 {
                    let curl_point = |angle: f64| [curl_x + js::cos(angle) * 0.13, curl_y + js::sin(angle) * 0.13, rail_z];
                    add_flat_strip(mesh, curl_point(i as f64 / 3.0 * PI), curl_point((i as f64 + 1.0) / 3.0 * PI), 0.026, iron_color);
                }
            }
        }
    }
    for i in 0..8 {
        for j in 0..8 {
            let x = -10.3 + i as f64 * 2.575;
            let next_x = x + 2.575;
            let z = -1.13 + j as f64 * 0.2825;
            let shade = (i as f64 * 3.0 + j as f64 * 5.0) % 7.0 * 3.0;
            mesh.face(
                [
                    [x, deck_height(x) + 0.02, z + 0.012],
                    [next_x, deck_height(next_x) + 0.02, z + 0.012],
                    [next_x, deck_height(next_x) + 0.02, z + 0.27],
                    [x, deck_height(x) + 0.02, z + 0.27],
                ],
                [0.0, 1.0, 0.0],
                15.0,
                [122.0 + shade, 98.0 + shade, 72.0 + shade],
            );
        }
    }
}
