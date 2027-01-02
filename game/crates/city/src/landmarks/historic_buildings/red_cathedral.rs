use std::f64::consts::PI;

use crate::landmarks::align_to_edge;
use crate::landmarks::facade_kit::{WindowStyle, add_pediment, add_window};
use shared::geometry::{LatheOptions, MeshBuilder};
use shared::js;

use super::kit::{DARK_GLASS, GILDING_COLOR};

/// Красный храм с белыми куполами, какой именно не ясно
pub fn add_red_cathedral(mesh: &mut MeshBuilder) {
    let red_wall = [126.0, 78.0, 64.0];
    let red_shade = [100.0, 60.0, 50.0];
    let dome_white = [232.0, 232.0, 228.0];
    let front_start = [2684.6, 1583.2];
    let front_end = [2701.0, 1586.4];
    align_to_edge(mesh, front_start, front_end);
    mesh.block(0.0, 0.0, -13.6, 43.0, 13.0, 21.0, 15.0, red_wall)
        .block(0.0, 0.0, -12.0, 18.0, 17.0, 28.6, 15.0, red_wall)
        .block(0.0, 0.0, -13.6, 44.0, 1.0, 22.0, 2.0, [120.0, 108.0, 100.0])
        .block(0.0, 12.6, -13.6, 44.0, 0.7, 22.0, 15.0, red_shade);
    for z in [2.3, -26.3] {
        mesh.pediment(0.0, 17.0, z, 18.6, 5.2, 0.8, 15.0, red_shade, 0.0);
    }
    mesh.pediment(0.0, 17.0, -12.0, 17.0, 4.8, 28.0, 15.0, red_wall, 0.0).pediment(
        0.0,
        17.0,
        -13.6,
        17.0,
        4.8,
        34.0,
        15.0,
        red_wall,
        PI / 2.0,
    );
    let origin = mesh.to_scene(0.0, 0.0);
    let heading = js::atan2(front_end[1] - front_start[1], front_end[0] - front_start[0]) / (PI / 180.0);
    let place_at = |mesh: &mut MeshBuilder, x: f64, z: f64| {
        mesh.at(origin[0], -origin[1], heading);
        let spot = mesh.to_scene(x, z);
        mesh.at(spot[0], -spot[1], heading);
    };
    place_at(mesh, 0.0, 2.3);
    for x in [-5.6, 0.0, 5.6] {
        add_window(
            mesh,
            x,
            3.0,
            2.2,
            5.0,
            0.0,
            WindowStyle { arch_rise: 1.1, frame_color: red_shade, panes: [2.0, 4.0], ..WindowStyle::default() },
        );
        add_window(
            mesh,
            x,
            10.0,
            if x != 0.0 { 1.6 } else { 2.4 },
            if x != 0.0 { 4.0 } else { 6.0 },
            0.0,
            WindowStyle {
                arch_rise: if x != 0.0 { 0.8 } else { 1.2 },
                frame_color: red_shade,
                panes: [2.0, 4.0],
                ..WindowStyle::default()
            },
        );
    }
    for i in 0..9 {
        add_pediment(mesh, (i as f64 - 4.0) * 1.9, 16.2, 1.9, 0.8, 0.0, 0.25, red_shade, true);
    }
    for side in [1.0, -1.0] {
        place_at(mesh, side * 15.2, -3.1);
        for x in [-4.0, 0.0, 4.0] {
            for y in [2.0, 7.4] {
                add_window(
                    mesh,
                    x,
                    y,
                    1.7,
                    3.4,
                    0.0,
                    WindowStyle { arch_rise: 0.85, frame_color: red_shade, panes: [2.0, 3.0], ..WindowStyle::default() },
                );
            }
        }
    }
    let add_domed_tower = |mesh: &mut MeshBuilder, x: f64, z: f64, y: f64, radius: f64, height: f64| {
        place_at(mesh, x, z);
        mesh.lathe(
            0.0,
            y,
            0.0,
            &[[radius, 0.0], [radius, height - 0.5], [radius * 1.12, height - 0.3], [radius * 1.12, height]],
            15.0,
            red_wall,
            LatheOptions::segments(if radius > 3.0 { 24 } else { 12 }),
        )
        .dome(
            0.0,
            y + height,
            0.0,
            radius * 1.06,
            radius * 1.05,
            15.0,
            dome_white,
            LatheOptions::segments(if radius > 3.0 { 28 } else { 14 }),
        )
        .lathe(
            0.0,
            y + height + radius,
            0.0,
            &[[radius * 0.12, 0.0], [radius * 0.18, radius * 0.2], [radius * 0.04, radius * 0.35]],
            11.0,
            GILDING_COLOR,
            LatheOptions::segments(8),
        )
        .cross(0.0, y + height + radius * 1.32, 0.0, radius * 0.3);
        let windows = if radius > 3.0 { 14.0 } else { 6.0 };
        for i in 0..windows as usize {
            let angle = (i as f64 + 0.5) / windows * 6.2832;
            mesh.lathe(
                0.0,
                y + height * 0.18,
                0.0,
                &[[radius + 0.06, 0.0], [radius + 0.06, height * 0.55]],
                18.0,
                DARK_GLASS,
                LatheOptions { start_angle: angle - 1.1 / windows, arc: Some(2.2 / windows), ..LatheOptions::segments(1) },
            );
        }
    };
    add_domed_tower(mesh, 0.0, -13.6, 20.0, 7.2, 9.0);
    for side_x in [1.0, -1.0] {
        for side_z in [1.0, -1.0] {
            add_domed_tower(mesh, side_x * 8.4, -13.6 + side_z * 8.4, 17.0, 2.1, 6.4);
        }
    }
    place_at(mesh, 0.0, -13.6);
    mesh.solid(0.0, 0.0, 43.0, 24.0);
}
