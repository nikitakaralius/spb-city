use std::f64::consts::PI;

use shared::geometry::MeshBuilder;
use shared::js;

use crate::landmarks::city_landmarks::kit::add_stroke_text;

/// Морской вокзал со стеклянными фасадами и шпилем с корабликом
pub fn add_sea_terminal(mesh: &mut MeshBuilder) {
    let white_color = [178.0, 180.0, 176.0];
    let grey_color = [150.0, 153.0, 150.0];
    let glass_color = [34.0, 40.0, 46.0];
    let tower_width = 97.5;
    let tower_depth = 54.0;
    mesh.at(-4516.5, -1440.0, -30.9);
    mesh.block(9.5, 0.0, 3.0, 112.0, 3.3, 58.0, 18.0, glass_color)
        .block(9.5, 3.3, 3.6, 119.0, 1.15, 66.0, 15.0, white_color)
        .block(0.0, 0.0, 35.5, 96.0, 3.3, 6.0, 18.0, glass_color)
        .block(9.8, 3.3, 35.4, 118.0, 1.05, 7.4, 15.0, white_color)
        .block(5.0, 4.4, 0.6, 106.0, 2.4, 56.0, 18.0, glass_color)
        .block(5.0, 6.7, 0.6, 109.0, 1.15, 58.6, 15.0, white_color)
        .solid(9.5, 3.0, 112.0, 58.0);
    for i in 0..13 {
        mesh.block(-47.0 + i as f64 * 9.4, 0.0, 38.3, 0.7, 3.3, 0.7, 15.0, grey_color);
    }
    for step in 0..14 {
        mesh.block(24.0, 0.0 + step as f64 * 0.32, 48.0 - step as f64 * 0.62, 7.0, 0.33, 0.7, 2.0, [150.0, 148.0, 142.0]);
    }
    mesh.block_with_alpha(0.0, 7.8, 0.0, tower_width - 7.0, 17.0, tower_depth - 7.0, 18.0, glass_color, 191.0);
    for [side_angle, side_width, side_offset] in [
        [0.0, tower_width - 6.0, tower_depth / 2.0],
        [180.0, tower_width - 6.0, tower_depth / 2.0],
        [90.0, tower_depth - 6.0, tower_width / 2.0],
        [270.0, tower_depth - 6.0, tower_width / 2.0],
    ] {
        let angle = side_angle * (PI / 180.0);
        let heading = -30.9;
        mesh.at(-4516.5, -1440.0, heading);
        let side_center = mesh.to_scene(js::sin(angle) * side_offset, js::cos(angle) * side_offset);
        mesh.at(side_center[0], -side_center[1], heading + side_angle);
        for floor in 0..4 {
            let floor_y = 14.0 + floor as f64 * 2.75;
            mesh.block(0.0, floor_y, -0.9, side_width + 2.0, 1.1, 2.0, 15.0, white_color).block(
                0.0,
                floor_y + 2.62,
                -1.1,
                side_width + 2.0,
                0.14,
                1.5,
                15.0,
                grey_color,
            );
            let bays = js::round(side_width / 3.9);
            let bay_width = side_width / bays;
            for bay in 0..=bays as usize {
                let x = -side_width / 2.0 + bay as f64 * bay_width;
                mesh.block(x, floor_y + 1.1, -1.1, 0.22, 1.55, 1.3, 15.0, grey_color);
                if (bay as f64) < bays {
                    mesh.face(
                        [
                            [x + 0.1, floor_y + 2.7, -0.1],
                            [x + bay_width - 0.1, floor_y + 2.7, -0.1],
                            [x + bay_width - 0.55, floor_y + 1.75, 0.45],
                            [x + 0.55, floor_y + 1.75, 0.45],
                        ],
                        [0.0, 0.5, 1.0],
                        15.0,
                        white_color,
                    )
                    .face(
                        [
                            [x + 0.1, floor_y + 2.7, -0.1],
                            [x + bay_width - 0.1, floor_y + 2.7, -0.1],
                            [x + bay_width - 0.55, floor_y + 1.75, 0.45],
                            [x + 0.55, floor_y + 1.75, 0.45],
                        ],
                        [0.0, -0.5, -1.0],
                        15.0,
                        [92.0, 96.0, 98.0],
                    );
                }
            }
        }
        mesh.block(0.0, 25.0, -1.2, side_width + 2.0, 0.9, 2.6, 15.0, white_color);
        let sails = js::round(side_width / 7.8);
        let sail_width = side_width / sails;
        for i in 0..sails as usize {
            let sail_x = -side_width / 2.0 + (i as f64 + 0.5) * sail_width;
            let rows: [[[f64; 3]; 5]; 6] = std::array::from_fn(|k| {
                let t = k as f64 / 5.0;
                let half_width = sail_width * (0.27 + 0.23 * js::pow(t, 0.6));
                let bulge = -1.9 + 2.5 * js::pow(t, 1.7);
                std::array::from_fn(|j| {
                    let u = j as f64 / 2.0 - 1.0;
                    [sail_x + u * half_width, 9.4 + t * 4.7, bulge + (1.0 - u * u) * (0.35 + 0.5 * t)]
                })
            });
            for k in 0..5 {
                for j in 0..4 {
                    mesh.face(
                        [rows[k][j], rows[k][j + 1], rows[k + 1][j + 1], rows[k + 1][j]],
                        [0.0, -0.2, 1.0],
                        15.0,
                        if k % 2 != 0 { white_color } else { [170.0, 173.0, 170.0] },
                    );
                }
            }
        }
    }
    mesh.at(-4516.5, -1440.0, -30.9).block(0.0, 25.0, 0.0, tower_width - 5.0, 0.8, tower_depth - 5.0, 15.0, [120.0, 122.0, 120.0]);
    let spire_x = -11.6;
    let spire_z = 24.3;
    mesh.block(spire_x, 7.8, spire_z, 6.4, 30.4, 7.6, 15.0, [188.0, 188.0, 182.0]).block(
        spire_x,
        38.2,
        spire_z,
        5.0,
        1.8,
        6.0,
        18.0,
        glass_color,
    );
    for side in [1.0, -1.0] {
        for side2 in [1.0, -1.0] {
            mesh.beam(
                [spire_x + side * 2.2, 37.8, spire_z + side2 * 2.8],
                [spire_x + side * 3.0, 42.2, spire_z + side2 * 3.6],
                [0.7, 0.5],
                [0.28, 0.2],
                15.0,
                [188.0, 188.0, 182.0],
            );
        }
    }
    for side in [1.0, -1.0] {
        mesh.beam(
            [spire_x + side * 0.95, 39.0, spire_z],
            [spire_x + side * 0.55, 76.0, spire_z],
            [0.38, 1.0],
            [0.2, 0.4],
            17.0,
            [52.0, 56.0, 60.0],
        );
    }
    for rung_y in (44..76).step_by(5) {
        mesh.block(spire_x, rung_y as f64, spire_z, 1.6, 0.3, 0.7, 17.0, [52.0, 56.0, 60.0]);
    }
    let gold_color = [255.0, 190.0, 70.0];
    let ship_y = 78.0;
    mesh.ball(spire_x, ship_y, spire_z, [0.95, 0.95, 0.95], 11.0, gold_color, 12);
    for (ring_radius, is_upright) in [(1.45, false), (1.45, true)] {
        let mut previous = None;
        for k in 0..=16 {
            let angle = k as f64 / 8.0 * PI;
            let point = if is_upright {
                [
                    spire_x + js::cos(angle) * ring_radius * 0.5,
                    ship_y + js::sin(angle) * ring_radius,
                    spire_z + js::cos(angle) * ring_radius * 0.85,
                ]
            } else {
                [
                    spire_x + js::cos(angle) * ring_radius,
                    ship_y + js::sin(angle) * ring_radius * 0.35,
                    spire_z + js::sin(angle) * ring_radius * 0.95,
                ]
            };
            if let Some(previous) = previous {
                mesh.bar(previous, point, 0.1, 11.0, gold_color);
            }
            previous = Some(point);
        }
    }
    mesh.beam([spire_x, ship_y + 1.7, spire_z], [spire_x, ship_y + 2.3, spire_z], [0.8, 0.18], [1.1, 0.3], 11.0, gold_color);
    for offset_x in [-0.7, 0.0, 0.7] {
        mesh.bar(
            [spire_x + offset_x, ship_y + 2.3, spire_z],
            [spire_x + offset_x, ship_y + 4.0 - offset_x.abs() * 0.5, spire_z],
            0.04,
            11.0,
            gold_color,
        )
        .block(spire_x + offset_x, ship_y + 2.6, spire_z, 0.08, 1.0, 0.8, 11.0, gold_color);
    }
    mesh.block(-13.0, 25.8, -19.0, 6.2, 9.2, 15.0, 15.0, white_color)
        .block(-13.0, 30.5, -19.0, 6.4, 1.6, 12.0, 18.0, glass_color)
        .block(-13.0, 35.0, -19.0, 7.0, 0.5, 16.0, 15.0, grey_color);
    add_stroke_text(mesh, "МОРСКОЙ ВОКЗАЛ", 22.0, 26.3, -26.2, 2.3, 2.75, 0.15, 19.0, [232.0, 236.0, 240.0], -1.0);
    mesh.block(22.0, 26.0, -25.9, 40.0, 0.2, 0.2, 23.0, [70.0, 74.0, 78.0]);
}
