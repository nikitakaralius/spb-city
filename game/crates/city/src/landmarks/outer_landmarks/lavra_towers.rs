use std::f64::consts::PI;

use shared::geometry::{LatheOptions, MeshBuilder, OnionOptions};
use shared::js;

pub fn add_lavra_towers(mesh: &mut MeshBuilder) {
    let white_color = [236.0, 230.0, 218.0];
    let salmon_color = [214.0, 136.0, 112.0];
    for (x, y, base_height, radius, has_square_base, wall_color) in [
        (3879.5, -1951.5, 11.0, 3.1, true, salmon_color),
        (3965.5, -2164.5, 11.0, 3.1, true, salmon_color),
        (4061.0, -1834.0, 14.5, 4.4, false, [204.0, 112.0, 92.0]),
        (4160.0, -2114.0, 12.0, 3.9, false, salmon_color),
    ] {
        mesh.at(x, y, -66.3);
        let mut top_y = base_height;
        if has_square_base {
            mesh.block(0.0, 0.0, 0.0, 14.6, base_height + 3.6, 14.6, 15.0, wall_color)
                .block(0.0, base_height + 3.0, 0.0, 15.4, 0.7, 15.4, 15.0, white_color)
                .lathe(
                    0.0,
                    base_height + 3.7,
                    0.0,
                    &[[10.8, 0.0], [4.6, 3.0]],
                    3.0,
                    [168.0, 84.0, 80.0],
                    LatheOptions { flat: true, start_angle: PI / 4.0, ..LatheOptions::segments(4) },
                );
            top_y += 5.6;
        } else {
            mesh.block(0.0, top_y, 0.0, radius * 2.3, 3.0, radius * 2.3, 15.0, wall_color).block(
                0.0,
                top_y + 2.6,
                0.0,
                radius * 2.4,
                0.5,
                radius * 2.4,
                15.0,
                white_color,
            );
            top_y += 3.0;
        }
        let drum_height = radius * 2.0;
        mesh.lathe(
            0.0,
            top_y,
            0.0,
            &[[radius, 0.0], [radius, drum_height]],
            15.0,
            wall_color,
            LatheOptions { hard: true, ..LatheOptions::segments(8) },
        )
        .lathe(0.0, top_y, 0.0, &[[radius * 1.05, 0.0], [radius * 1.05, 0.6]], 15.0, white_color, LatheOptions::segments(8))
        .lathe(
            0.0,
            top_y + drum_height - 0.7,
            0.0,
            &[[radius * 1.04, 0.0], [radius * 1.14, 0.4], [radius * 1.14, 0.8]],
            15.0,
            white_color,
            LatheOptions::segments(8),
        );
        for i in 0..8 {
            let mid_angle = (i as f64 + 0.5) * PI / 4.0;
            let cos = js::cos(mid_angle);
            let sin = js::sin(mid_angle);
            let corner_angle = i as f64 * PI / 4.0;
            let face_radius = radius * 0.945;
            let half_window = radius * 0.2;
            let face_point = |across: f64, point_y: f64, outset: f64| {
                [cos * (face_radius + outset) - sin * across, point_y, sin * (face_radius + outset) + cos * across]
            };
            mesh.face(
                [
                    face_point(-half_window * 1.5, top_y + drum_height * 0.2, 0.04),
                    face_point(half_window * 1.5, top_y + drum_height * 0.2, 0.04),
                    face_point(half_window * 1.5, top_y + drum_height * 0.8, 0.04),
                    face_point(-half_window * 1.5, top_y + drum_height * 0.8, 0.04),
                ],
                [cos, 0.0, sin],
                15.0,
                white_color,
            )
            .face(
                [
                    face_point(-half_window, top_y + drum_height * 0.26, 0.08),
                    face_point(half_window, top_y + drum_height * 0.26, 0.08),
                    face_point(half_window, top_y + drum_height * 0.74, 0.08),
                    face_point(-half_window, top_y + drum_height * 0.74, 0.08),
                ],
                [cos, 0.0, sin],
                18.0,
                [46.0, 50.0, 58.0],
            );
            mesh.bar(
                [js::cos(corner_angle) * radius, top_y, js::sin(corner_angle) * radius],
                [js::cos(corner_angle) * radius, top_y + drum_height, js::sin(corner_angle) * radius],
                radius * 0.09,
                15.0,
                white_color,
            );
        }
        top_y += drum_height;
        mesh.dome(0.0, top_y, 0.0, radius * 1.05, radius * 0.95, 3.0, [72.0, 72.0, 76.0], LatheOptions::segments(16))
            .lathe(
                0.0,
                top_y + radius * 0.85,
                0.0,
                &[[radius * 0.36, 0.0], [radius * 0.36, radius * 0.8], [radius * 0.5, radius * 0.86], [radius * 0.44, radius * 1.02]],
                15.0,
                white_color,
                LatheOptions::segments(8),
            )
            .onion(0.0, top_y + radius * 1.85, 0.0, radius * 0.4, radius * 1.15, 11.0, [255.0, 190.0, 70.0], OnionOptions::default());
    }
}
