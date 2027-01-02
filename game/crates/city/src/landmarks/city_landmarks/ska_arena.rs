use std::f64::consts::PI;

use shared::geometry::{LatheOptions, LatheUv, MeshBuilder};
use shared::js::{cos, sin};

/// СКА Арена
pub fn add_ska_arena(mesh: &mut MeshBuilder) {
    mesh.at(1415.0, -7782.0, 0.0);
    let roof_white = [214.0, 220.0, 226.0];
    mesh.lathe(
        0.0,
        0.0,
        0.0,
        &[[139.0, 0.0], [139.0, 6.6]],
        18.0,
        [70.0, 88.0, 104.0],
        LatheOptions { alpha: 240.0, uv: LatheUv::Turn { u_repeats: 200.0, v_repeats: 2.0 }, ..LatheOptions::segments(120) },
    )
    .lathe(
        0.0,
        6.4,
        0.0,
        &[[139.0, 0.0], [141.0, 0.3], [141.0, 1.6], [139.4, 1.8], [80.0, 2.0]],
        2.0,
        [190.0, 190.0, 186.0],
        LatheOptions::segments(120),
    )
    .lathe(
        0.0,
        8.0,
        0.0,
        &[[88.0, 0.0], [98.0, 27.0]],
        18.0,
        [74.0, 104.0, 134.0],
        LatheOptions { alpha: 240.0, uv: LatheUv::Turn { u_repeats: 160.0, v_repeats: 7.0 }, ..LatheOptions::segments(120) },
    )
    .lathe(
        0.0,
        35.0,
        0.0,
        &[[98.0, 0.0], [101.0, 1.2], [102.5, 4.0], [100.0, 7.4], [90.0, 11.0], [70.0, 15.2], [45.0, 18.0], [20.0, 19.3], [0.01, 19.6]],
        17.0,
        roof_white,
        LatheOptions::segments(96),
    );
    for i in (0..60).map(f64::from) {
        let angle = (i / 60.0) * PI * 2.0;
        let top_angle = angle + 0.0524 * 2.0;
        mesh.bar([cos(angle) * 88.3, 8.0, sin(angle) * 88.3], [cos(top_angle) * 99.0, 35.6, sin(top_angle) * 99.0], 0.42, 17.0, roof_white);
    }
    for i in (0..40).map(f64::from) {
        let angle = (i / 40.0) * PI * 2.0;
        mesh.bar(
            [cos(angle) * 139.6, 0.0, sin(angle) * 139.6],
            [cos(angle) * 139.6, 7.0, sin(angle) * 139.6],
            0.4,
            2.0,
            [200.0, 200.0, 196.0],
        );
    }
    mesh.lathe(0.0, 33.0, 0.0, &[[97.6, 0.0], [98.3, 1.8]], 19.0, [60.0, 120.0, 255.0], LatheOptions::segments(96));
    mesh.lathe(0.0, 47.2, 0.0, &[[84.6, 0.0], [85.2, 0.5], [82.8, 0.9]], 17.0, [60.0, 96.0, 160.0], LatheOptions::segments(96));
    mesh.round(0.0, 0.0, 139.5);
}
