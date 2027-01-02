use crate::landmarks::facade_kit::arch_outline;
use shared::geometry::{
    LatheOptions, Medallion, MeshBuilder, Polygon, TubeOptions, WallSlab, add_flat_polygon, add_medallion, add_wall_slab,
};
use shared::js;

use super::kit::{DARK_GLASS, GILDING_COLOR};

/// Буддийский дацан: наклонные стены, фризы и портик
pub fn add_buddhist_datsan(mesh: &mut MeshBuilder) {
    let base_stone = [122.0, 106.0, 96.0];
    let red_band = [116.0, 58.0, 50.0];
    let dark_roof = [52.0, 52.0, 60.0];
    let blue_trim = [44.0, 84.0, 104.0];
    let ochre_band = [226.0, 190.0, 112.0];
    let white_dot = [232.0, 230.0, 220.0];
    let move_to_local = |mesh: &mut MeshBuilder, x: f64, z: f64| {
        mesh.at(-3336.2, 4953.3, 1.5);
        let point = mesh.to_scene(x, z);
        mesh.at(point[0], -point[1], 1.5);
    };
    let add_sloped_wall = |mesh: &mut MeshBuilder, x: f64, z: f64, width: f64, depth: f64, y: f64, height: f64, inset: f64| {
        move_to_local(mesh, x, z);
        let corners = [[-1.0, 1.0], [1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]];
        for i in 0..4 {
            let [ax, az] = corners[i];
            let [bx, bz] = corners[(i + 1) % 4];
            let normal = [(ax + bx) / 2.0, 0.05, (az + bz) / 2.0];
            let corner_vertex = |mesh: &mut MeshBuilder, sign_x: f64, sign_z: f64, y: f64, shrink: f64| {
                let u = if i % 2 != 0 { sign_z * (depth / 2.0 - shrink) } else { sign_x * (width / 2.0 - shrink) };
                mesh.add_vertex([sign_x * (width / 2.0 - shrink), y, sign_z * (depth / 2.0 - shrink)], normal, 2.0, base_stone, [u, y])
            };
            let quad = [
                corner_vertex(mesh, ax, az, y, 0.0),
                corner_vertex(mesh, bx, bz, y, 0.0),
                corner_vertex(mesh, bx, bz, y + height, inset),
                corner_vertex(mesh, ax, az, y + height, inset),
            ];
            mesh.add_quad(quad);
        }
    };
    let add_temple_frieze = |mesh: &mut MeshBuilder, x: f64, z: f64, width: f64, depth: f64, y: f64, height: f64, hidden_sides: f64| {
        move_to_local(mesh, x, z);
        mesh.block(0.0, y, 0.0, width, 0.7, depth, 15.0, ochre_band)
            .block(0.0, y + 0.7, 0.0, width + 0.5, 0.55, depth + 0.5, 15.0, blue_trim)
            .block(0.0, y + 1.25, 0.0, width + 0.1, height, depth + 0.1, 15.0, red_band)
            .block(0.0, y + 1.25 + height, 0.0, width + 0.5, 0.5, depth + 0.5, 15.0, blue_trim)
            .block(0.0, y + 1.75 + height, 0.0, width + 1.0, 0.3, depth + 1.0, 15.0, dark_roof);
        let center = mesh.to_scene(0.0, 0.0);
        for side in 0..4 {
            mesh.at(center[0], -center[1], 1.5 + side as f64 * 90.0);
            let side_length = if side % 2 != 0 { depth } else { width };
            let half_depth = (if side % 2 != 0 { width } else { depth }) / 2.0;
            let dot_count = js::round(side_length / 1.1);
            if (hidden_sides as usize & 1 << side) as f64 != 0.0 {
                continue;
            }
            for i in 0..dot_count as usize {
                for dot_y in [y + 0.97, y + 1.5 + height] {
                    add_flat_polygon(
                        mesh,
                        Polygon::new(
                            &(0..6)
                                .map(|k| {
                                    [
                                        (i as f64 + 0.5 - dot_count / 2.0) * side_length / dot_count + js::cos(k as f64 * 1.047) * 0.17,
                                        dot_y + js::sin(k as f64 * 1.047) * 0.17,
                                    ]
                                })
                                .collect::<Vec<_>>(),
                            half_depth + 0.28,
                            white_dot,
                        ),
                    );
                }
            }
            let medallion_count = js::max(2.0, js::round(side_length / 4.0));
            for i in 0..medallion_count as usize {
                add_medallion(
                    mesh,
                    [(i as f64 + 0.5 - medallion_count / 2.0) * side_length / medallion_count, y + 1.25 + height / 2.0, half_depth + 0.06],
                    [height * 0.3, height * 0.3],
                    Medallion::Oval([214.0, 162.0, 62.0]),
                    0.08,
                    12,
                );
            }
        }
        move_to_local(mesh, x, z);
    };
    let add_temple_window = |mesh: &mut MeshBuilder, x: f64, y: f64, width: f64, height: f64, z: f64| {
        let surround = [
            [x - width / 2.0 - 0.45, y - 0.4],
            [x + width / 2.0 + 0.45, y - 0.4],
            [x + width / 2.0 + 0.3, y + height + 0.3],
            [x - width / 2.0 - 0.3, y + height + 0.3],
        ];
        add_flat_polygon(mesh, Polygon::new(&surround, z + 0.1, dark_roof));
        add_flat_polygon(mesh, Polygon::new(&arch_outline(x, y, width, height, 0.0, 6), z + 0.14, DARK_GLASS).of(18.0).tiled([2.0, 4.0]));
        add_wall_slab(mesh, WallSlab::new(x, y + height + 0.3, width + 1.1, 0.32, z - 0.1, z + 0.4, red_band));
        add_wall_slab(mesh, WallSlab::new(x, y + height + 0.62, width + 1.4, 0.14, z - 0.1, z + 0.55, dark_roof));
    };
    add_sloped_wall(mesh, 0.0, 0.0, 21.4, 19.6, 0.0, 12.6, 0.5);
    add_temple_frieze(mesh, 0.0, 0.0, 20.8, 19.0, 12.4, 1.7, 0.0);
    add_sloped_wall(mesh, 0.0, -9.4, 16.0, 11.0, 0.0, 18.0, 0.6);
    add_temple_frieze(mesh, 0.0, -9.4, 15.4, 10.4, 17.8, 1.9, 0.0);
    move_to_local(mesh, 0.0, -9.4);
    mesh.block(0.0, 21.9, 0.0, 9.0, 1.7, 7.0, 15.0, red_band)
        .block(0.0, 23.6, 0.0, 9.6, 0.4, 7.6, 15.0, blue_trim)
        .block(0.0, 24.0, 0.0, 10.2, 0.25, 8.2, 15.0, dark_roof)
        .lathe(
            0.0,
            24.2,
            0.0,
            &[[0.7, 0.0], [1.1, 0.5], [1.15, 1.0], [0.6, 1.5], [0.45, 2.0], [0.75, 2.3], [0.35, 2.9], [0.4, 3.4], [0.08, 4.6]],
            11.0,
            GILDING_COLOR,
            LatheOptions::segments(12),
        );
    for side in 0..4 {
        mesh.at(-3336.2, 4953.3, 1.5 + side as f64 * 90.0);
        let face_z = if side % 2 != 0 { 10.5 } else { if side != 0 { 14.7 } else { 9.65 } };
        if side % 2 != 0 {
            for x in [-6.6, -2.2, 2.2, 6.6] {
                add_temple_window(mesh, x, 1.6, 1.0, 2.0, face_z);
                add_temple_window(mesh, x, 7.0, 1.1, 3.0, face_z - 0.12);
            }
        } else if side != 0 {
            for x in [-5.6, 0.0, 5.6] {
                add_temple_window(mesh, x, 2.0, 1.0, 2.0, face_z);
                add_temple_window(mesh, x, 8.4, 1.2, 3.6, face_z - 0.15);
                add_temple_window(mesh, x, 14.4, 1.0, 2.0, face_z - 0.3);
            }
        } else {
            for side in [1.0, -1.0] {
                add_temple_window(mesh, side * 8.6, 1.6, 1.0, 2.2, face_z);
                add_temple_window(mesh, side * 8.6, 7.0, 1.1, 3.0, face_z - 0.1);
            }
        }
    }
    move_to_local(mesh, 0.0, 0.0);
    for step in 0..5 {
        mesh.block(
            0.0,
            0.0,
            12.6,
            16.6 - step as f64 * 0.7,
            0.28 + step as f64 * 0.28,
            8.4 - step as f64 * 1.1,
            2.0,
            [150.0, 130.0, 122.0],
        );
    }
    let porch_z = 14.4;
    for x in [-5.4, -1.8, 1.8, 5.4] {
        mesh.block(x, 1.4, porch_z, 0.85, 5.2, 0.85, 16.0, [150.0, 124.0, 116.0])
            .block(x, 1.4, porch_z, 1.05, 0.5, 1.05, 16.0, [150.0, 124.0, 116.0])
            .block(x, 1.9, porch_z, 0.98, 0.16, 0.98, 11.0, GILDING_COLOR)
            .block(x, 6.6, porch_z, 1.15, 0.35, 1.15, 11.0, GILDING_COLOR)
            .block(x, 6.95, porch_z, 1.9, 0.4, 1.1, 15.0, blue_trim)
            .block(x, 7.35, porch_z, 2.8, 0.35, 1.1, 11.0, GILDING_COLOR)
            .solid(x, porch_z, 1.0, 1.0);
    }
    add_temple_frieze(mesh, 0.0, 12.1, 13.0, 5.2, 7.7, 1.3, 4.0);
    move_to_local(mesh, 0.0, 0.0);
    for x in [-3.6, 0.0, 3.6] {
        add_wall_slab(mesh, WallSlab::new(x, 1.4, 2.3, 4.9, 9.4, 9.75, dark_roof));
        add_flat_polygon(mesh, Polygon::new(&arch_outline(x, 1.4, 1.8, 4.4, 0.0, 6), 9.8, red_band));
        for side in [1.0, -1.0] {
            for i in 0..3 {
                add_medallion(
                    mesh,
                    [x + side * 0.45, 2.2 + i as f64 * 1.3, 9.82],
                    [0.2, 0.2],
                    Medallion::Oval([214.0, 162.0, 62.0]),
                    0.05,
                    6,
                );
            }
        }
    }
    mesh.tube(
        &(0..17)
            .map(|i| [js::cos(i as f64 * 0.3927) * 0.95, 12.6 + js::sin(i as f64 * 0.3927) * 0.95, 14.2, 0.13, 0.13])
            .collect::<Vec<_>>(),
        11.0,
        GILDING_COLOR,
        TubeOptions { segments: Some(5), steps: Some(1), ..TubeOptions::default() },
    );
    for i in 0..4 {
        let offset_x = js::cos(i as f64 * 0.785) * 0.95;
        let offset_y = js::sin(i as f64 * 0.785) * 0.95;
        mesh.bar([-offset_x, 12.6 - offset_y, 14.2], [offset_x, 12.6 + offset_y, 14.2], 0.06, 11.0, GILDING_COLOR);
    }
    mesh.lathe(0.0, 11.2, 14.2, &[[0.8, 0.0], [0.3, 0.45]], 11.0, GILDING_COLOR, LatheOptions::segments(8));
    for side in [1.0, -1.0] {
        mesh.ball(side * 2.2, 11.75, 14.2, [0.62, 0.34, 0.3], 11.0, GILDING_COLOR, 6)
            .bar([side * 1.75, 11.9, 14.2], [side * 1.5, 12.6, 14.2], 0.13, 11.0, GILDING_COLOR)
            .ball(side * 1.42, 12.7, 14.2, [0.24, 0.15, 0.13], 11.0, GILDING_COLOR, 6);
    }
    for x in [-9.4, 9.4] {
        for z in [9.0, -1.0] {
            mesh.lathe(
                x,
                16.1,
                z - 1.0,
                &[[0.5, 0.0], [0.62, 1.2], [0.3, 1.7], [0.35, 2.0], [0.05, 2.6]],
                11.0,
                GILDING_COLOR,
                LatheOptions::segments(10),
            );
        }
    }
    move_to_local(mesh, 0.0, 0.0);
    mesh.solid(0.0, -2.4, 21.0, 24.0);
}
