use std::f64::consts::PI;

use shared::geometry::{LatheOptions, MeshBuilder, Rgb, TubeOptions, WallSlab, add_wall_slab};
use shared::js;
use shared::math::length2;

const SCHOOL_FRONT_START: [f64; 2] = [1165.8, 1806.7];

const SCHOOL_FRONT_END: [f64; 2] = [1122.9, 1897.9];

const SCHOOL_BLUE: Rgb = [142.0, 192.0, 222.0];

const SCHOOL_STONE: Rgb = [208.0, 206.0, 198.0];

const SCHOOL_WHITE: Rgb = [232.0, 232.0, 226.0];

const SCHOOL_ROOF: Rgb = [92.0, 74.0, 68.0];

const SCHOOL_GLASS: Rgb = [44.0, 50.0, 58.0];

const SCHOOL_DARK_METAL: Rgb = [52.0, 46.0, 44.0];

/// Мансардная крыша над прямоугольником
#[allow(clippy::too_many_arguments)]
fn add_mansard_roof(mesh: &mut MeshBuilder, x0: f64, x1: f64, z0: f64, z1: f64, y: f64, rise: f64, inset_x: f64, inset_z: f64, color: Rgb) {
    let base = [[x0, z1], [x1, z1], [x1, z0], [x0, z0]];
    let ridge = [[x0 + inset_x, z1 - inset_z], [x1 - inset_x, z1 - inset_z], [x1 - inset_x, z0 + inset_z], [x0 + inset_x, z0 + inset_z]];
    let slope_normals = [[0.0, 1.0], [1.0, 0.0], [0.0, -1.0], [-1.0, 0.0]];
    for i in 0..4 {
        let next = (i + 1) % 4;
        mesh.face(
            [
                [base[i][0], y, base[i][1]],
                [base[next][0], y, base[next][1]],
                [ridge[next][0], y + rise, ridge[next][1]],
                [ridge[i][0], y + rise, ridge[i][1]],
            ],
            [slope_normals[i][0], 0.4, slope_normals[i][1]],
            3.0,
            color,
        );
    }
    mesh.face(
        [
            [ridge[0][0], y + rise, ridge[0][1]],
            [ridge[1][0], y + rise, ridge[1][1]],
            [ridge[2][0], y + rise, ridge[2][1]],
            [ridge[3][0], y + rise, ridge[3][1]],
        ],
        [0.0, 1.0, 0.0],
        3.0,
        color,
    );
}

const SCHOOL_WINGS: [[f64; 4]; 6] = [
    [-50.4, -34.5, -42.7, 0.0],
    [-35.0, -19.6, -15.2, -4.0],
    [-19.6, 50.4, -15.8, 0.0],
    [25.0, 40.0, -41.5, -15.8],
    [39.0, 50.4, -20.0, -15.0],
    [39.0, 51.5, -41.5, -36.4],
];

/// Нахимовское училище с фронтоном, часами и башней
pub fn add_nakhimov_school(mesh: &mut MeshBuilder) {
    let heading = js::atan2(SCHOOL_FRONT_END[1] - SCHOOL_FRONT_START[1], SCHOOL_FRONT_END[0] - SCHOOL_FRONT_START[0]) * 180.0 / PI;
    let place_school = |mesh: &mut MeshBuilder| {
        mesh.at((SCHOOL_FRONT_START[0] + SCHOOL_FRONT_END[0]) / 2.0, (SCHOOL_FRONT_START[1] + SCHOOL_FRONT_END[1]) / 2.0, heading);
    };
    let photo_to_x = |photo_x: f64| (photo_x - 70.0) / 14.29 - 50.4;
    place_school(mesh);
    for [x0, x1, z0, z1] in SCHOOL_WINGS {
        let mid_x = (x0 + x1) / 2.0;
        let mid_z = (z0 + z1) / 2.0;
        let width = x1 - x0;
        let depth = z1 - z0;
        mesh.block(mid_x, 0.0, mid_z, width, 9.4, depth, 2.0, SCHOOL_STONE)
            .block(mid_x, 9.4, mid_z, width, 14.0, depth, 15.0, SCHOOL_BLUE)
            .block(mid_x, 9.2, mid_z, width + 0.5, 0.4, depth + 0.5, 15.0, SCHOOL_WHITE)
            .block(mid_x, 18.7, mid_z, width + 0.5, 0.35, depth + 0.5, 15.0, SCHOOL_WHITE)
            .block(mid_x, 23.2, mid_z, width + 1.0, 0.5, depth + 1.0, 15.0, SCHOOL_WHITE)
            .solid(mid_x, mid_z, width, depth);
        if width > 9.0 && depth > 9.0 {
            add_mansard_roof(mesh, x0 - 0.3, x1 + 0.3, z0 - 0.3, z1 + 0.3, 23.7, 2.8, 1.6, 1.6, SCHOOL_ROOF);
        }
    }
    add_mansard_roof(mesh, -48.8, -36.0, -41.0, -1.6, 26.5, 2.0, 5.0, 5.0, SCHOOL_ROOF);
    add_mansard_roof(mesh, -19.8, -9.8, -15.4, 0.35, 23.7, 4.0, 1.4, 1.4, SCHOOL_ROOF);
    add_mansard_roof(mesh, -18.4, -11.2, -14.0, -1.0, 27.7, 1.4, 3.0, 3.0, SCHOOL_ROOF);
    let add_window = |mesh: &mut MeshBuilder, x: f64, y: f64, half_width: f64, height: f64, z: f64, alpha: f64| {
        let quad = [[-1.0, 0.0], [1.0, 0.0], [1.0, 1.0], [-1.0, 1.0]].map(|[across, up]| {
            mesh.add_vertex_with_alpha(
                [x + across * half_width / 2.0, y + up * height, z],
                [0.0, 0.0, 1.0],
                18.0,
                SCHOOL_GLASS,
                [x + across * half_width / 2.0, y + up * height],
                alpha,
            )
        });
        mesh.add_quad(quad);
    };
    let add_window_column = |mesh: &mut MeshBuilder, photo_x: f64, z: f64, width: f64, rows: &[[f64; 2]]| {
        for &[row_y, row_height] in rows {
            add_wall_slab(
                mesh,
                WallSlab::new(photo_to_x(photo_x), row_y - 0.12, width + 0.4, row_height + 0.3, z - 0.1, z + 0.1, SCHOOL_WHITE),
            );
            add_window(mesh, photo_to_x(photo_x), row_y, width, row_height, z + 0.12, 191.0);
        }
    };
    let three_rows = [[2.1, 2.4], [6.3, 2.1], [10.7, 2.6], [15.0, 2.7]];
    let four_rows = [[2.1, 2.4], [6.3, 2.1], [10.7, 2.6], [15.0, 2.7], [19.9, 2.4]];
    for photo_x in [120.0, 165.0, 211.0] {
        add_window_column(mesh, photo_x, 0.0, 1.7, &four_rows);
    }
    for photo_x in [310.0, 349.0, 388.0, 428.0, 466.0] {
        add_window_column(mesh, photo_x, -4.0, 1.4, &three_rows);
        mesh.block(photo_to_x(photo_x), 24.0, -3.6, 1.5, 1.7, 1.6, 15.0, SCHOOL_DARK_METAL);
    }
    for photo_x in [515.0, 545.0, 577.0, 607.0] {
        add_window_column(mesh, photo_x, 0.0, 1.3, &three_rows);
    }
    for photo_x in [517.0, 561.0, 605.0] {
        add_window_column(mesh, photo_x, 0.0, 1.1, &[[19.9, 1.6]]);
    }
    for photo_x in [665.0, 702.0, 740.0, 802.0, 841.0, 880.0, 942.0, 981.0, 1021.0] {
        add_window_column(mesh, photo_x, 0.0, 1.7, &three_rows);
        let x = photo_to_x(photo_x);
        for (radius, z, material, color, alpha) in [(1.18, 0.08, 15.0, SCHOOL_WHITE, 255.0), (0.95, 0.12, 18.0, SCHOOL_GLASS, 191.0)] {
            let center_vertex = mesh.add_vertex_with_alpha([x, 20.9, z], [0.0, 0.0, 1.0], material, color, [0.0, 0.0], alpha);
            let mut previous = None;
            for i in 0..=10 {
                let angle = i as f64 * PI / 5.0;
                let point = mesh.add_vertex_with_alpha(
                    [x + js::cos(angle) * radius * 0.62, 20.9 + js::sin(angle) * radius, z],
                    [0.0, 0.0, 1.0],
                    material,
                    color,
                    [js::cos(angle), js::sin(angle)],
                    alpha,
                );
                if let Some(previous) = previous {
                    mesh.add_indices(&[center_vertex, previous, point]);
                }
                previous = Some(point);
            }
        }
    }
    for photo_x in [1078.0, 1107.0, 1345.0, 1375.0, 1431.0, 1461.0] {
        add_window_column(mesh, photo_x, 0.0, 1.3, if photo_x == 1431.0 || photo_x == 1461.0 { &three_rows } else { &four_rows });
    }
    for photo_x in [1168.0, 1282.0] {
        add_window_column(mesh, photo_x, 0.0, 2.1, &four_rows);
    }
    add_window_column(mesh, 1225.0, 0.0, 2.1, &[three_rows[0], three_rows[1], three_rows[3]]);
    for photo_x in [80.0, 250.0, 275.0, 490.0, 640.0, 770.0, 912.0, 1050.0, 1137.0, 1314.0, 1413.0, 1500.0] {
        mesh.block(photo_to_x(photo_x), 9.6, 0.12, 1.0, 13.6, 0.5, 15.0, SCHOOL_WHITE).block(
            photo_to_x(photo_x),
            0.0,
            0.1,
            1.2,
            9.3,
            0.4,
            2.0,
            SCHOOL_STONE,
        );
    }
    mesh.block(photo_to_x(561.0), 23.7, -0.5, 6.6, 2.6, 1.6, 15.0, SCHOOL_BLUE).block(
        photo_to_x(561.0),
        26.2,
        -0.5,
        5.0,
        0.6,
        1.7,
        15.0,
        SCHOOL_WHITE,
    );
    for photo_x in [540.0, 561.0, 582.0] {
        add_window_column(mesh, photo_x, 0.3, 0.9, &[[24.2, 1.5]]);
    }
    let center_x = photo_to_x(1228.0);
    {
        let gable_center = mesh.add_vertex([center_x, 23.6, 0.62], [0.0, 0.0, 1.0], 15.0, SCHOOL_WHITE, [0.0, 0.0]);
        let mut previous = None;
        for i in 0..=16 {
            let angle = i as f64 * PI / 16.0;
            let point = mesh.add_vertex(
                [center_x + js::cos(angle) * 6.7, 23.6 + js::sin(angle) * 5.0, 0.62],
                [0.0, 0.0, 1.0],
                15.0,
                SCHOOL_WHITE,
                [js::cos(angle) * 6.0, js::sin(angle) * 6.0],
            );
            if let Some(previous) = previous {
                mesh.add_indices(&[gable_center, previous, point]);
            }
            previous = Some(point);
        }
        for i in 0..14 {
            let angle = i as f64 * PI / 14.0;
            let next_angle = angle + PI / 14.0;
            for [scale, thickness] in [[1.0, 0.55], [0.9, 0.2]] {
                mesh.bar(
                    [center_x + js::cos(angle) * 6.8 * scale, 23.6 + js::sin(angle) * 5.1 * scale, 0.6],
                    [center_x + js::cos(next_angle) * 6.8 * scale, 23.6 + js::sin(next_angle) * 5.1 * scale, 0.6],
                    thickness,
                    15.0,
                    SCHOOL_WHITE,
                );
            }
        }
        for i in 0..9 {
            let angle = 0.25 + i as f64 * 0.33;
            mesh.tube(
                &[
                    [center_x + js::cos(angle) * 1.7, 24.0 + js::sin(angle) * 1.4, 0.8, 0.2],
                    [center_x + js::cos(angle + 0.15) * 3.2, 24.0 + js::sin(angle + 0.15) * 2.6, 0.95, 0.28],
                    [center_x + js::cos(angle - 0.12) * 4.6, 24.0 + js::sin(angle - 0.12) * 3.5, 0.85, 0.2],
                    [center_x + js::cos(angle - 0.3) * 4.2, 24.0 + js::sin(angle - 0.3) * 3.2, 0.8, 0.09],
                ],
                15.0,
                SCHOOL_WHITE,
                TubeOptions { segments: Some(5), steps: Some(2), ..TubeOptions::default() },
            );
        }
    }
    let add_disc = |mesh: &mut MeshBuilder, [x, y, z]: [f64; 3], radius: f64, color: Rgb, material: f64, stretch: f64| {
        let center_vertex = mesh.add_vertex([x, y, z], [0.0, 0.0, 1.0], material, color, [0.0, 0.0]);
        let mut previous = None;
        for i in 0..=20 {
            let angle = i as f64 * PI / 10.0;
            let point = mesh.add_vertex(
                [x + js::cos(angle) * radius * stretch, y + js::sin(angle) * radius, z],
                [0.0, 0.0, 1.0],
                material,
                color,
                [js::cos(angle), js::sin(angle)],
            );
            if let Some(previous) = previous {
                mesh.add_indices(&[center_vertex, previous, point]);
            }
            previous = Some(point);
        }
    };
    add_disc(mesh, [center_x, 21.2, 0.66], 2.3, SCHOOL_WHITE, 15.0, 1.0);
    add_disc(mesh, [center_x, 21.2, 0.72], 1.75, [214.0, 206.0, 184.0], 15.0, 1.0);
    for i in 0..12 {
        let angle = i as f64 * PI / 6.0;
        mesh.block(center_x + js::sin(angle) * 1.45, 21.1 + js::cos(angle) * 1.45, 0.74, 0.16, 0.2, 0.06, 15.0, SCHOOL_DARK_METAL);
    }
    mesh.bar([center_x, 21.2, 0.8], [center_x + 0.55, 21.7, 0.8], 0.13, 15.0, SCHOOL_DARK_METAL).bar(
        [center_x, 21.2, 0.8],
        [center_x - 0.2, 22.5, 0.8],
        0.1,
        15.0,
        SCHOOL_DARK_METAL,
    );
    add_disc(mesh, [center_x, 13.2, 0.5], 2.1, SCHOOL_WHITE, 15.0, 0.9);
    add_disc(mesh, [center_x, 13.2, 0.58], 1.6, [74.0, 88.0, 104.0], 15.0, 0.85);
    mesh.lathe(
        center_x,
        12.1,
        0.7,
        &[[0.7, 0.0], [0.62, 0.5], [0.25, 0.75], [0.24, 0.95], [0.42, 1.15], [0.44, 1.6], [0.2, 1.95], [0.0, 2.0]],
        23.0,
        [60.0, 66.0, 62.0],
        LatheOptions::segments(10),
    );
    for side in [1.0, -1.0] {
        mesh.tube(
            &[
                [center_x + side * 1.9, 11.4, 0.6, 0.2],
                [center_x + side * 2.3, 12.8, 0.7, 0.28],
                [center_x + side * 2.0, 14.6, 0.65, 0.2],
                [center_x + side * 0.8, 15.4, 0.6, 0.12],
            ],
            15.0,
            SCHOOL_WHITE,
            TubeOptions { segments: Some(5), steps: Some(2), ..TubeOptions::default() },
        );
    }
    let tower_base = [center_x - 9.6, center_x + 9.6, -16.2, 0.3];
    add_mansard_roof(mesh, tower_base[0], tower_base[1], tower_base[2], tower_base[3], 23.7, 3.4, 1.2, 1.2, SCHOOL_ROOF);
    add_mansard_roof(
        mesh,
        tower_base[0] + 1.2,
        tower_base[1] - 1.2,
        tower_base[2] + 1.2,
        tower_base[3] - 1.2,
        27.1,
        3.3,
        2.6,
        2.0,
        SCHOOL_ROOF,
    );
    add_mansard_roof(
        mesh,
        tower_base[0] + 3.8,
        tower_base[1] - 3.8,
        tower_base[2] + 3.2,
        tower_base[3] - 3.2,
        30.4,
        2.2,
        2.8,
        1.9,
        SCHOOL_ROOF,
    );
    mesh.block(center_x, 32.4, -7.9, 6.2, 1.8, 6.2, 15.0, SCHOOL_BLUE)
        .block(center_x, 34.1, -7.9, 6.6, 0.3, 6.6, 15.0, SCHOOL_WHITE)
        .block(center_x, 34.4, -7.9, 3.6, 0.6, 3.6, 15.0, SCHOOL_BLUE);
    for side in [1.0, -1.0] {
        mesh.block(center_x + side * 3.1, 34.9, -7.9, 0.08, 0.08, 6.2, 17.0, SCHOOL_DARK_METAL).block(
            center_x,
            34.9,
            -7.9 + side * 3.1,
            6.2,
            0.08,
            0.08,
            17.0,
            SCHOOL_DARK_METAL,
        );
    }
    mesh.lathe(
        center_x,
        35.0,
        -7.9,
        &[[1.25, 0.0], [1.25, 3.3]],
        18.0,
        [40.0, 46.0, 54.0],
        LatheOptions { flat: true, start_angle: PI / 8.0, ..LatheOptions::segments(8) },
    );
    for i in 0..8 {
        let angle = i as f64 * PI / 4.0 + PI / 8.0;
        mesh.block(
            center_x + js::cos(angle) * 1.65,
            35.0,
            -7.9 + js::sin(angle) * 1.65,
            0.55,
            3.3,
            0.55,
            15.0,
            if i & 1 != 0 { SCHOOL_WHITE } else { SCHOOL_BLUE },
        );
    }
    mesh.lathe(
        center_x,
        38.2,
        -7.9,
        &[
            [2.0, 0.0],
            [2.25, 0.25],
            [2.25, 0.5],
            [1.5, 1.1],
            [1.2, 1.8],
            [0.7, 2.5],
            [0.42, 3.1],
            [0.5, 3.4],
            [0.36, 3.7],
            [0.08, 20.0],
            [0.0, 20.1],
        ],
        3.0,
        SCHOOL_ROOF,
        LatheOptions::segments(12),
    )
    .ball(center_x, 58.3, -7.9, [0.3, 0.3, 0.3], 11.0, [255.0, 190.0, 70.0], 8);
    for [photo_x, y, z] in [[668.0, 25.5, -8.0], [1122.0, 27.0, -13.0], [1357.0, 27.0, -13.0], [268.0, 26.5, -6.0], [318.0, 26.5, -14.0]] {
        let x = photo_to_x(photo_x);
        mesh.block(x, y, z, 2.2, 1.6, 2.2, 15.0, SCHOOL_BLUE)
            .block(x, y + 1.6, z, 1.6, 3.4, 1.6, 15.0, SCHOOL_BLUE)
            .block(x, y + 5.0, z, 2.0, 0.25, 2.0, 15.0, SCHOOL_WHITE)
            .lathe(
                x,
                y + 5.25,
                z,
                &[[0.6, 0.0], [0.6, 0.7], [1.05, 0.8], [0.5, 1.4], [0.12, 1.7], [0.35, 2.1], [0.05, 2.5], [0.03, 3.4]],
                17.0,
                SCHOOL_DARK_METAL,
                LatheOptions::segments(8),
            );
    }
    let add_wing_windows = |mesh: &mut MeshBuilder, ax: f64, az: f64, bx: f64, bz: f64, normal_x: f64, normal_z: f64| {
        let wall_length = length2(bx - ax, bz - az);
        let count = js::round(wall_length / 3.7);
        for i in 0..count as usize {
            let t = (i as f64 + 0.5) / count;
            let x = ax + (bx - ax) * t + normal_x * 0.06;
            let z = az + (bz - az) * t + normal_z * 0.06;
            let tangent_x = normal_z;
            let tangent_z = -normal_x;
            for &[row_y, row_height] in &four_rows {
                let quad = [[-1.0, 0.0], [1.0, 0.0], [1.0, 1.0], [-1.0, 1.0]].map(|[across, up]| {
                    mesh.add_vertex_with_alpha(
                        [x + tangent_x * across * 0.85, row_y + up * row_height, z + tangent_z * across * 0.85],
                        [normal_x, 0.0, normal_z],
                        18.0,
                        SCHOOL_GLASS,
                        [across * 0.85 + i as f64 * 3.0, row_y + up * row_height],
                        191.0,
                    )
                });
                mesh.add_quad(quad);
            }
        }
    };
    add_wing_windows(mesh, -50.4, -42.7, -50.4, 0.0, -1.0, 0.0);
    add_wing_windows(mesh, -50.4, -42.7, -34.5, -42.7, 0.0, -1.0);
    add_wing_windows(mesh, -34.5, -42.0, -34.5, -15.8, 1.0, 0.0);
    add_wing_windows(mesh, -19.0, -15.8, 25.0, -15.8, 0.0, -1.0);
    add_wing_windows(mesh, 25.0, -41.5, 25.0, -16.5, -1.0, 0.0);
    add_wing_windows(mesh, 25.0, -41.5, 51.0, -41.5, 0.0, -1.0);
    add_wing_windows(mesh, 50.4, -19.5, 50.4, 0.0, 1.0, 0.0);
}
