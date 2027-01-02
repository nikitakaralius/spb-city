use std::f64::consts::PI;

use shared::geometry::{LatheOptions, MeshBuilder};

use crate::landmarks::outer_landmarks::kit::{Arc, ArcLettering, add_arc_lettering, place_along_arc};

/// Новое здание Российской национальной библиотеки
pub fn add_national_library(mesh: &mut MeshBuilder) {
    let stone_color = [206.0, 194.0, 174.0];
    let trim_color = [176.0, 164.0, 146.0];
    let glass_color = [40.0, 48.0, 54.0];
    let library_x = 141.0;
    let library_y = -8195.0;
    let heading = 91.5;
    mesh.at(library_x, library_y, heading);
    mesh.block(0.0, 0.0, -56.0, 74.0, 18.4, 144.0, 2.0, stone_color)
        .block(0.0, 18.4, -56.0, 75.0, 0.6, 145.0, 15.0, trim_color)
        .block(0.0, 0.0, -56.0, 76.0, 1.2, 146.0, 16.0, [120.0, 108.0, 100.0])
        .solid(0.0, -56.0, 74.0, 144.0);
    for side in [1.0, -1.0] {
        for i in 0..34 {
            let z = 12.0 - i as f64 * 4.0;
            if z >= -24.0 || z <= -94.0 {
                mesh.block_with_alpha(side * 37.0, 2.4, z, 0.2, 13.4, 1.5, 18.0, glass_color, 191.0).block(
                    side * 37.2,
                    1.2,
                    z + 2.0,
                    0.7,
                    16.4,
                    0.8,
                    15.0,
                    stone_color,
                );
            }
        }
    }
    for side in [1.0, -1.0] {
        for i in 0..3 {
            let z = -75.5 + i as f64 * 24.0;
            mesh.lathe(
                side * 37.0,
                0.0,
                z,
                &[[11.6, 0.0], [11.6, 18.4], [12.0, 18.4], [12.0, 19.2], [0.01, 19.4]],
                2.0,
                stone_color,
                LatheOptions::segments(24),
            );
            let bastion_spot = mesh.to_scene(side * 37.0, z);
            let outward = if side > 0.0 { 0.0 } else { PI };
            place_along_arc(
                mesh,
                Arc { center: [bastion_spot[0], -bastion_spot[1]], radius: 11.65, from_angle: outward - 1.2, to_angle: outward + 1.2 },
                8,
                |mesh| {
                    mesh.block_with_alpha(0.0, 2.4, 0.0, 1.4, 13.4, 0.2, 18.0, glass_color, 191.0).block(
                        1.6,
                        1.2,
                        0.1,
                        0.6,
                        16.6,
                        0.6,
                        15.0,
                        stone_color,
                    );
                },
            );
            mesh.at(library_x, library_y, heading);
        }
    }
    for side in [1.0, -1.0] {
        mesh.block(side * 34.4, 0.0, 17.0, 11.4, 19.6, 9.0, 2.0, stone_color)
            .block(side * 34.4, 19.6, 17.0, 11.8, 0.7, 9.4, 15.0, trim_color)
            .solid(side * 34.4, 17.0, 11.4, 9.0);
        for i in 0..4 {
            mesh.block(side * (30.3 + i as f64 * 2.75), 0.0, 22.2, 0.8, 13.6, 1.4, 15.0, stone_color);
        }
        for i in 0..3 {
            mesh.block_with_alpha(side * (31.7 + i as f64 * 2.75), 1.2, 21.6, 1.7, 12.2, 0.2, 18.0, glass_color, 191.0);
        }
    }
    mesh.lathe(
        0.0,
        13.0,
        0.0,
        &[
            [25.4, 0.0],
            [30.8, 0.0],
            [30.8, 7.2],
            [30.3, 7.2],
            [30.3, 8.1],
            [30.9, 8.1],
            [30.9, 11.2],
            [30.0, 11.4],
            [30.0, 10.4],
            [0.01, 11.6],
        ],
        2.0,
        stone_color,
        LatheOptions { hard: true, ..LatheOptions::segments(72) },
    )
    .lathe(0.0, 20.25, 0.0, &[[30.36, 0.0], [30.36, 0.8]], 15.0, [70.0, 64.0, 58.0], LatheOptions::segments(72))
    .lathe(0.0, 1.2, 0.0, &[[26.0, 0.0], [26.0, 11.8]], 18.0, glass_color, LatheOptions::segments(72))
    .lathe(
        0.0,
        0.0,
        0.0,
        &[[33.4, 0.0], [33.4, 0.4], [32.2, 0.4], [32.2, 0.8], [31.0, 0.8], [31.0, 1.2], [0.01, 1.2]],
        16.0,
        [150.0, 138.0, 126.0],
        LatheOptions { hard: true, ..LatheOptions::segments(72) },
    )
    .round(0.0, 0.0, 26.0);
    let loggia = Arc { center: [library_x, library_y], radius: 29.4, from_angle: PI / 2.0 - 1.12, to_angle: PI / 2.0 + 1.12 };
    place_along_arc(mesh, loggia, 17, |mesh| {
        for offset_x in [-0.75, 0.75] {
            mesh.block(offset_x, 1.2, 0.0, 0.55, 11.9, 2.3, 15.0, stone_color);
        }
        mesh.block(0.0, 1.2, -3.2, 2.1, 11.8, 0.2, 17.0, [70.0, 64.0, 58.0]);
    });
    add_arc_lettering(
        mesh,
        "РОССИЙСКАЯ НАЦИОНАЛЬНАЯ БИБЛИОТЕКА",
        ArcLettering {
            center: [library_x, library_y],
            radius: 31.1,
            mid_angle: PI / 2.0,
            angle_step: 0.0345,
            y: 15.6,
            letter_height: 1.0,
            thickness: 0.075,
            material: 15.0,
            color: [84.0, 74.0, 66.0],
        },
    );
    mesh.at(219.5, -8193.2, 91.5);
    for [pool_width, pool_depth, pool_y, pool_height] in [[24.0, 13.0, 0.0, 0.75], [17.0, 9.0, 0.75, 0.8], [11.0, 6.0, 1.55, 0.75]] {
        mesh.block(0.0, pool_y, 0.0, pool_width, pool_height, pool_depth, 16.0, [96.0, 88.0, 84.0]).block(
            0.0,
            pool_y + pool_height - 0.02,
            0.0,
            pool_width - 0.8,
            0.05,
            pool_depth - 0.8,
            18.0,
            [86.0, 112.0, 124.0],
        );
    }
    mesh.solid(0.0, 0.0, 24.0, 13.0);
}
