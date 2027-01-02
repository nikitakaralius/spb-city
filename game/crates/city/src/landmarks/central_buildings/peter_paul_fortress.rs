use super::kit::WINDOW_SLATE;
use crate::landmarks::align_to_edge;
use crate::landmarks::facade_kit::{add_pediment, arch_outline};
use shared::geometry::{LatheOptions, Medallion, MeshBuilder, Polygon, Rgb, add_flat_polygon, add_medallion};
use shared::js::{cos, sin};
use std::f64::consts::PI;

/// Петровские ворота, колокольня собора и кромка стен крепости.
pub fn add_peter_paul_fortress(mesh: &mut MeshBuilder) {
    const GATE_STONE: Rgb = [176.0, 174.0, 166.0];
    const TOWER_CREAM: Rgb = [236.0, 234.0, 226.0];
    const NICHE_DARK: Rgb = [52.0, 46.0, 42.0];
    const RAMPART_STONE: Rgb = [122.0, 112.0, 104.0];
    let gate_start = [121.8, 1115.6];
    let gate_end = [219.0, 1200.4];
    align_to_edge(mesh, gate_start, gate_end);
    let front_probe = mesh.to_scene(0.0, 9.0);
    let center_probe = mesh.to_scene(0.0, 0.0);
    if front_probe[0] < center_probe[0] {
        align_to_edge(mesh, gate_end, gate_start);
    }
    mesh.block(0.0, 0.0, 0.5, 13.5, 1.0, 5.4, 2.0, GATE_STONE).block(0.0, 1.0, 0.2, 12.6, 9.6, 2.6, 16.0, GATE_STONE);
    for side in [1.0, -1.0] {
        for column_x in [3.2, 5.2] {
            mesh.block(side * column_x, 1.0, 2.4, 1.5, 1.4, 1.5, 16.0, GATE_STONE).column(
                side * column_x,
                2.4,
                2.4,
                0.55,
                6.6,
                16.0,
                GATE_STONE,
            );
            for y in [4.0, 5.6, 7.2] {
                mesh.block(side * column_x, y, 2.4, 1.35, 0.75, 1.35, 16.0, GATE_STONE);
            }
        }
        mesh.block(side * 4.2, 1.0, 1.2, 3.6, 8.0, 1.0, 16.0, GATE_STONE);
    }
    add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 1.0, 4.0, 6.6, 2.0, 6), 1.55, NICHE_DARK));
    for i in 0..7 {
        let angle = ((f64::from(i) + 0.5) / 7.0) * PI;
        mesh.bar([cos(angle) * 2.1, 5.6 + sin(angle) * 2.1, 1.7], [cos(angle) * 3.0, 5.6 + sin(angle) * 3.0, 1.7], 0.28, 16.0, GATE_STONE);
    }
    mesh.block(0.0, 9.0, 1.6, 13.2, 1.1, 3.8, 16.0, GATE_STONE).block(0.0, 10.1, 1.6, 14.2, 0.5, 4.6, 16.0, GATE_STONE);
    mesh.pediment(0.0, 10.6, 1.4, 14.2, 3.0, 4.4, 16.0, GATE_STONE, 0.0);
    add_pediment(mesh, 0.0, 10.6, 14.4, 3.1, 3.7, 4.1, GATE_STONE, false);
    add_medallion(mesh, [0.0, 11.7, 3.65], [0.7, 0.8], Medallion::Oval(TOWER_CREAM), 0.3, 8);
    for side in [1.0, -1.0] {
        mesh.ball(side * 6.6, 11.6, 2.0, [0.6, 0.7, 0.6], 16.0, GATE_STONE, 8);
    }
    mesh.block(0.0, 0.2, 14.0, 9.0, 0.9, 22.0, 2.0, RAMPART_STONE);
    for side in [1.0, -1.0] {
        mesh.block(side * 4.3, 1.1, 14.0, 0.5, 0.9, 22.0, 2.0, RAMPART_STONE);
        mesh.block(side * 4.3, 1.1, 25.0, 1.2, 1.7, 1.2, 2.0, RAMPART_STONE);
    }
    mesh.at(102.2, 1044.4, 20.0);
    let tower_base_profile = [[6.1, 0.0], [6.1, 9.5], [6.5, 9.7], [6.5, 10.2], [5.9, 10.4]];
    mesh.lathe(0.0, 0.0, 0.0, &tower_base_profile, 15.0, TOWER_CREAM, LatheOptions { flat: true, ..LatheOptions::segments(8) });
    let mut tier_y = 10.4;
    for [radius, tier_height] in [[5.4, 2.0], [4.4, 1.9], [3.4, 1.8], [2.5, 3.4]] {
        mesh.lathe(
            0.0,
            tier_y,
            0.0,
            &[
                [radius, 0.0],
                [radius, tier_height - 0.5],
                [radius + 0.35, tier_height - 0.4],
                [radius + 0.35, tier_height],
                [radius - 0.6, tier_height + 0.25],
            ],
            15.0,
            TOWER_CREAM,
            LatheOptions { flat: true, ..LatheOptions::segments(8) },
        );
        tier_y += tier_height;
    }
    for i in 0..8 {
        let angle = ((f64::from(i) + 0.5) / 8.0) * 6.2832;
        mesh.bar(
            [cos(angle) * 2.33, tier_y - 2.6, sin(angle) * 2.33],
            [cos(angle) * 2.33, tier_y - 1.0, sin(angle) * 2.33],
            0.4,
            18.0,
            WINDOW_SLATE,
        );
    }
    mesh.lathe(
        0.0,
        tier_y,
        0.0,
        &[[2.6, 0.0], [1.7, 0.8], [1.1, 2.0], [1.0, 2.4], [1.1, 2.6], [0.3, 3.6], [0.12, 4.0]],
        15.0,
        TOWER_CREAM,
        LatheOptions::segments(8),
    )
    .bar([0.0, tier_y + 3.8, 0.0], [0.0, tier_y + 15.0, 0.0], 0.12, 17.0, [210.0, 210.0, 206.0]);
    mesh.at(0.0, 0.0, 0.0);
    let wall_path = [
        [-172.8, 1000.0],
        [-100.0, 1023.6],
        [-97.6, 1058.4],
        [29.4, 1065.6],
        [41.0, 1037.2],
        [110.2, 1024.8],
        [144.0, 1081.4],
        [121.8, 1115.6],
        [219.0, 1200.4],
        [247.4, 1179.0],
        [325.2, 1216.8],
    ];
    for i in 0..(wall_path.len() - 1) {
        mesh.bar([wall_path[i][0], 10.1, -wall_path[i][1]], [wall_path[i + 1][0], 10.1, -wall_path[i + 1][1]], 0.32, 16.0, RAMPART_STONE);
    }
}
