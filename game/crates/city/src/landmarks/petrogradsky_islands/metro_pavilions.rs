use std::f64::consts::PI;

use shared::geometry::{LatheOptions, LatheUv, MeshBuilder};
use shared::js::{cos, sin};

/// Круглый вестибюль «Горьковской»
pub fn add_gorkovskaya_pavilion(mesh: &mut MeshBuilder) {
    mesh.at(165.3, 1904.8, 0.0);
    let brown_color = [122.0, 98.0, 80.0];
    let grey_color = [120.0, 120.0, 118.0];
    mesh.lathe(
        0.0,
        3.4,
        0.0,
        &[[22.6, 0.0], [27.6, 1.5], [28.4, 2.0]],
        43.0,
        grey_color,
        LatheOptions { uv: LatheUv::Turn { u_repeats: 60.0, v_repeats: 3.0 }, ..LatheOptions::segments(60) },
    )
    .lathe(
        0.0,
        5.4,
        0.0,
        &[[28.4, 0.0], [28.9, 0.5], [28.2, 1.3], [25.6, 2.1], [21.5, 2.8]],
        43.0,
        brown_color,
        LatheOptions { uv: LatheUv::Turn { u_repeats: 30.0, v_repeats: 2.0 }, ..LatheOptions::segments(60) },
    )
    .lathe(
        0.0,
        8.2,
        0.0,
        &[[21.5, 0.0], [16.5, 0.9]],
        18.0,
        [44.0, 50.0, 58.0],
        LatheOptions { uv: LatheUv::Turn { u_repeats: 60.0, v_repeats: 1.0 }, ..LatheOptions::segments(60) },
    )
    .lathe(
        0.0,
        9.1,
        0.0,
        &[[16.5, 0.0], [9.0, 0.9], [0.05, 1.3]],
        43.0,
        grey_color,
        LatheOptions { uv: LatheUv::Turn { u_repeats: 24.0, v_repeats: 5.0 }, ..LatheOptions::segments(48) },
    );
    for i in (0..20).map(f64::from) {
        let angle = ((i + 0.5) * PI) / 10.0;
        mesh.tapered_bar(
            [cos(angle) * 23.5, 1.6, sin(angle) * 23.5],
            [cos(angle) * 27.4, 4.8, sin(angle) * 27.4],
            [0.28, 0.42],
            17.0,
            grey_color,
        );
    }
}

/// Шестиугольный вестибюль «Чёрной речки»
pub fn add_chernaya_rechka_pavilion(mesh: &mut MeshBuilder) {
    mesh.at(-832.5, 5171.5, 45.0);
    let pavilion_stone = [178.0, 175.0, 168.0];
    mesh.lathe(
        0.0,
        3.4,
        0.0,
        &[[15.6, 0.0], [16.4, 0.2], [16.4, 2.7], [15.9, 2.8], [0.05, 2.9]],
        15.0,
        pavilion_stone,
        LatheOptions { start_angle: PI / 6.0, flat: true, ..LatheOptions::segments(6) },
    );
    for i in (0..9).map(f64::from) {
        mesh.block(-4.8 + i * 1.2, 3.4, 15.9, 0.14, 3.6, 0.2, 17.0, [150.0, 130.0, 90.0]);
    }
    mesh.block(0.0, 3.4, 13.6, 9.8, 3.5, 4.4, 18.0, [96.0, 104.0, 100.0]).block(0.0, 6.9, 13.5, 10.4, 0.4, 5.0, 15.0, pavilion_stone);
}
