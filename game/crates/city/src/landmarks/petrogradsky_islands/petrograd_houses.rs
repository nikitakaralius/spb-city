use std::f64::consts::PI;

use crate::landmarks::petrogradsky_islands::place_between::place_between;
use shared::geometry::{ArchOptions, LatheOptions, MeshBuilder, Rgb};
use shared::js::{cos, sin};

const GATE_STONE: Rgb = [158.0, 153.0, 144.0];

const GATE_SHADE: Rgb = [112.0, 108.0, 102.0];

const GATE_GLASS: Rgb = [40.0, 44.0, 50.0];

/// Каменная сова на консоли
fn add_owl(mesh: &mut MeshBuilder, x: f64, y: f64, z: f64) {
    mesh.block(x, y - 0.5, z - 0.1, 1.0, 0.5, 1.0, 37.0, GATE_SHADE)
        .lathe(
            x,
            y,
            z,
            &[[0.3, 0.0], [0.4, 0.4], [0.4, 1.0], [0.27, 1.35], [0.31, 1.6], [0.2, 1.86], [0.03, 1.9]],
            2.0,
            GATE_SHADE,
            LatheOptions::segments(9),
        )
        .beam([x - 0.17, y + 1.75, z], [x - 0.24, y + 2.05, z], [0.14, 0.14], [0.03, 0.03], 2.0, GATE_SHADE)
        .beam([x + 0.17, y + 1.75, z], [x + 0.24, y + 2.05, z], [0.14, 0.14], [0.03, 0.03], 2.0, GATE_SHADE);
}

/// Дом с совами: два фасада с башнями и круглый балкон на углу
pub fn add_owl_house(mesh: &mut MeshBuilder) {
    let middle_pier = [-827.6, 2233.4];
    for (from, to, mirror) in [([-879.8, 2275.2], middle_pier, 1.0), (middle_pier, [-807.4, 2259.0], -1.0)] {
        let span_length = place_between(mesh, from, to);
        let tower_x = mirror * (span_length / 2.0 - 5.0);
        mesh.block(tower_x, 28.3, -1.4, 9.6, 1.6, 3.4, 15.0, GATE_STONE)
            .pediment(tower_x, 29.9, -1.4, 9.6, 6.4, 3.4, 15.0, GATE_STONE, 0.0)
            .bar([tower_x - 5.0, 29.8, 0.35], [tower_x, 36.5, 0.35], 0.24, 15.0, GATE_SHADE)
            .bar([tower_x + 5.0, 29.8, 0.35], [tower_x, 36.5, 0.35], 0.24, 15.0, GATE_SHADE);
        for i in (-1..2).map(f64::from) {
            mesh.block(tower_x + i * 1.3, 30.2, 0.32, 0.8, 2.2, 0.06, 18.0, GATE_GLASS);
        }
        for i in (0..(if mirror > 0.0 { 4 } else { 2 })).map(f64::from) {
            mesh.block(tower_x - mirror * (12.0 + i * 9.0), 28.3, -1.6, 3.4, 2.6, 3.0, 15.0, GATE_STONE)
                .pediment(tower_x - mirror * (12.0 + i * 9.0), 30.9, -1.6, 4.0, 2.2, 3.4, 17.0, [176.0, 184.0, 190.0], 0.0)
                .block(tower_x - mirror * (12.0 + i * 9.0), 28.9, -0.08, 2.0, 1.5, 0.06, 18.0, GATE_GLASS);
        }
        if mirror < 0.0 {
            mesh.arch(
                4.0,
                0.0,
                0.35,
                [7.4, 5.8, 1.0],
                [3.2, 4.6],
                37.0,
                GATE_STONE,
                ArchOptions { trim: GATE_SHADE, ..ArchOptions::default() },
            )
            .block(4.0, 0.0, 0.1, 3.2, 4.6, 0.1, 15.0, [92.0, 62.0, 40.0])
            .pediment(4.0, 5.8, 0.35, 6.4, 2.8, 1.0, 37.0, GATE_STONE, 0.0)
            .block(4.0, 0.0, 1.0, 4.2, 0.3, 1.4, 2.0, GATE_SHADE);
            add_owl(mesh, 4.0 - 2.6, 3.2, 1.2);
            add_owl(mesh, 4.0 + 2.6, 3.2, 1.2);
        }
    }
    mesh.at(middle_pier[0], middle_pier[1], 0.0);
    mesh.lathe(0.0, 15.4, 0.0, &[[0.4, -1.6], [2.5, -0.1], [2.6, 0.2], [0.1, 0.2]], 15.0, GATE_STONE, LatheOptions::segments(14));
    for i in (0..14).map(f64::from) {
        let angle = (i * PI) / 7.0;
        let next_angle = angle + PI / 7.0;
        mesh.bar(
            [cos(angle) * 2.45, 16.7, sin(angle) * 2.45],
            [cos(next_angle) * 2.45, 16.7, sin(next_angle) * 2.45],
            0.05,
            17.0,
            GATE_GLASS,
        )
        .bar([cos(angle) * 2.45, 15.5, sin(angle) * 2.45], [cos(angle) * 2.45, 16.7, sin(angle) * 2.45], 0.04, 17.0, GATE_GLASS);
    }
}

/// Зелёный угловой купол
pub fn add_green_corner_dome(mesh: &mut MeshBuilder) {
    mesh.at(-1293.4, 1617.5, 0.0);
    let dome_green = [36.0, 88.0, 54.0];
    mesh.lathe(
        0.0,
        26.6,
        0.0,
        &[
            [4.7, -1.0],
            [4.7, 3.0],
            [5.5, 3.2],
            [5.5, 3.8],
            [4.9, 3.9],
            [4.5, 5.6],
            [3.5, 7.2],
            [2.0, 8.2],
            [1.4, 8.4],
            [1.4, 8.8],
            [0.05, 8.9],
        ],
        17.0,
        dome_green,
        LatheOptions::segments(20),
    );
    for i in (0..8).map(f64::from) {
        let angle = (i * PI) / 4.0;
        mesh.bar([cos(angle) * 1.3, 35.4, sin(angle) * 1.3], [cos(angle) * 1.6, 36.9, sin(angle) * 1.6], 0.05, 17.0, GATE_GLASS);
    }
}

/// Охристый фасад с пилястрами и большими окнами
pub fn add_ochre_facade(mesh: &mut MeshBuilder) {
    let ochre_color = [228.0, 176.0, 70.0];
    let white_trim = [238.0, 236.0, 228.0];
    let facade_width = place_between(mesh, [579.0, 3583.2], [609.8, 3596.0]);
    mesh.block(0.0, 0.0, 0.12, facade_width, 13.0, 0.3, 15.0, ochre_color).block(
        0.0,
        12.7,
        0.3,
        facade_width + 0.8,
        0.5,
        1.2,
        15.0,
        ochre_color,
    );
    for i in 0..=10 {
        let x = (f64::from(i) / 10.0 - 0.5) * (facade_width - 1.4);
        mesh.block(x, 0.0, 0.45, 1.0, 12.7, 0.5, 15.0, ochre_color);
        if i < 10 {
            for [window_y, window_height] in [[0.8, 1.2], [3.0, 3.5], [7.4, 4.2]] {
                let bay_x = x + (facade_width - 1.4) / 20.0;
                mesh.block(bay_x, window_y, 0.29, 2.0, window_height, 0.06, 15.0, white_trim);
                for offset_x in [-0.47, 0.47] {
                    for pane in (0..(if window_height > 2.0 { 2 } else { 1 })).map(f64::from) {
                        mesh.block(
                            bay_x + offset_x,
                            window_y + 0.1 + (pane * window_height) / 2.0,
                            0.34,
                            0.82,
                            window_height / (if window_height > 2.0 { 2.0 } else { 1.0 }) - 0.2,
                            0.04,
                            18.0,
                            [46.0, 54.0, 62.0],
                        );
                    }
                }
            }
        }
    }
}
