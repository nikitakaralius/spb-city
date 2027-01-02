use shared::geometry::{LatheOptions, MeshBuilder};

use crate::landmarks::city_landmarks::kit::add_stroke_text;

pub fn add_ice_palace(mesh: &mut MeshBuilder) {
    let metal_color = [182.0, 188.0, 192.0];
    let glass_color = [40.0, 52.0, 62.0];
    let oval_options = LatheOptions { scale_x: 1.56, scale_z: 1.02, ..LatheOptions::segments(72) };
    mesh.at(8481.0, -1949.0, -26.1).lathe(0.0, 0.0, 0.0, &[[46.0, 0.0], [46.0, 6.0]], 15.0, [150.0, 148.0, 144.0], oval_options).lathe(
        0.0,
        6.0,
        0.0,
        &[[48.0, 0.0], [49.4, 11.0]],
        18.0,
        glass_color,
        oval_options,
    );
    for band in 0..4 {
        mesh.lathe(
            0.0,
            7.6 + band as f64 * 2.5,
            0.0,
            &[[48.4 + band as f64 * 0.32, 0.0], [48.5 + band as f64 * 0.32, 0.75]],
            17.0,
            metal_color,
            oval_options,
        );
    }
    mesh.lathe(0.0, 16.8, 0.0, &[[49.6, 0.0], [52.0, 6.6], [51.6, 6.9], [47.5, 5.4]], 17.0, metal_color, oval_options);
    for rib in 0..5 {
        mesh.lathe(
            0.0,
            17.8 + rib as f64 * 1.05,
            0.0,
            &[[50.05 + rib as f64 * 0.38, 0.0], [50.1 + rib as f64 * 0.38, 0.14]],
            17.0,
            [128.0, 134.0, 140.0],
            oval_options,
        );
    }
    mesh.lathe(0.0, 22.1, 0.0, &[[48.0, 0.0], [34.0, 1.4], [16.0, 2.1], [0.01, 2.3]], 3.0, [78.0, 82.0, 88.0], oval_options);
    for hatch_x in [-34.0, -6.0, 22.0] {
        mesh.block(hatch_x, 22.8, -30.0, 1.2, 4.6, 2.4, 17.0, metal_color);
    }
    for [leg_x, leg_z] in [[62.0, 24.0], [62.0, 26.4], [64.4, 24.0], [64.4, 26.4]] {
        mesh.bar([leg_x, 0.0, leg_z], [63.2, 42.0, 25.2], 0.12, 17.0, metal_color);
    }
    let mut rung_y = 4.0;
    while rung_y < 42.0 {
        let half_size = 1.2 * (1.0 - rung_y / 42.0) + 0.05;
        mesh.block(63.2, rung_y, 25.2, 2.0 * half_size, 0.12, 2.0 * half_size, 17.0, metal_color);
        rung_y += 3.6;
    }
    mesh.block(-31.5, 0.3, 65.55, 104.0, 3.3, 0.2, 18.0, glass_color).block(-31.5, 3.6, 65.7, 106.0, 0.5, 0.7, 17.0, metal_color).block(
        -31.5,
        6.0,
        65.0,
        106.0,
        0.9,
        0.25,
        15.0,
        [176.0, 150.0, 136.0],
    );
    add_stroke_text(mesh, "ЛЕДОВЫЙ ДВОРЕЦ", -31.0, 6.9, 65.2, 2.2, 1.6, 0.15, 19.0, [232.0, 70.0, 54.0], 1.0);
    mesh.solid(0.0, 0.0, 104.0, 82.0).solid(0.0, 0.0, 136.0, 46.0);
}
