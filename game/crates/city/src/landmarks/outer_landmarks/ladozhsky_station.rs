use std::f64::consts::PI;

use shared::geometry::{LatheOptions, MeshBuilder, Rgb};
use shared::js;
use shared::math::length2;

use crate::landmarks::city_landmarks::kit::add_stroke_text;
use crate::landmarks::outer_landmarks::kit::{Arc, ArcLettering, add_arc_lettering, place_along_arc};

const WINDOW_GLASS: Rgb = [52.0, 64.0, 68.0];

/// Стеклянный четырёхугольник, развёрнутый наружу. Плитка стекла считается от начала координат.
fn add_glazed_quad(mesh: &mut MeshBuilder, [a, b, c, d]: [[f64; 3]; 4], outward: [f64; 3], uv_scale: f64, color: Rgb) {
    let edge = |to: [f64; 3]| [to[0] - a[0], to[1] - a[1], to[2] - a[2]];
    let (u, v) = (edge(b), edge(d));
    let normal = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let looks_inward = normal[0] * outward[0] + normal[1] * outward[1] + normal[2] * outward[2] < 0.0;
    let normal = if looks_inward { normal.map(|component| -component) } else { normal };
    let corners = if looks_inward { [b, a, d, c] } else { [a, b, c, d] };
    let quad = corners.map(|corner| {
        let across = if normal[0].abs() > normal[2].abs() { corner[2] } else { corner[0] };
        mesh.add_vertex(corner, normal, 18.0, color, [across / uv_scale, corner[1] / uv_scale])
    });
    mesh.add_quad(quad);
}

/// Ладожский вокзал: эстакада, арки, башни и навесы
pub fn add_ladozhsky_station(mesh: &mut MeshBuilder) {
    let iron_green = [40.0, 58.0, 52.0];
    let roof_grey = [62.0, 68.0, 70.0];
    let stone_color = [172.0, 158.0, 142.0];
    let brick_color = [140.0, 98.0, 84.0];
    let heading = -32.3;
    let hall_length = 84.0;
    mesh.at(6975.0, -796.0, heading);
    mesh.block(hall_length / 2.0, 8.6, 0.0, hall_length + 4.0, 1.5, 32.0, 15.0, [150.0, 146.0, 138.0]).block(
        hall_length / 2.0,
        7.2,
        0.0,
        hall_length,
        1.4,
        3.0,
        15.0,
        [128.0, 124.0, 118.0],
    );
    for column_x in [2.0, 16.0, 45.0, 74.0, 83.0] {
        for column_z in [-13.0, 0.0, 13.0] {
            mesh.block(column_x, 0.0, column_z, 1.5, 8.6, 1.5, 15.0, [158.0, 154.0, 146.0]).solid(column_x, column_z, 1.5, 1.5);
        }
    }
    for side in [1.0, -1.0] {
        let facade_z = side * 13.5;
        let facade_normal = [0.0, 0.0, side];
        for i in 0..4 {
            let x = i as f64 * 28.0;
            mesh.block(x, 10.1, side * 12.4, 5.4, 5.9, 3.0, 2.0, stone_color);
            for band in 0..4 {
                mesh.block(x, 10.9 + band as f64 * 1.35, side * 12.45, 5.5, 0.4, 3.0, 15.0, [120.0, 84.0, 74.0]);
            }
            mesh.lathe(x, 10.1, side * 13.6, &[[3.3, 0.0], [3.3, 4.9]], 18.0, WINDOW_GLASS, LatheOptions::segments(14))
                .lathe(x, 15.0, side * 13.6, &[[3.6, 0.0], [3.6, 0.55], [0.1, 0.7]], 17.0, iron_green, LatheOptions::segments(14))
                .lathe(
                    x,
                    16.0,
                    side * 10.4,
                    &[[2.0, 0.0], [2.0, 8.2], [2.25, 8.2], [2.25, 8.8], [1.7, 8.8], [1.7, 8.3], [0.01, 8.3]],
                    9.0,
                    [128.0, 134.0, 138.0],
                    LatheOptions::segments(16),
                );
        }
        for bay in 0..3 {
            let bay_x = bay as f64 * 28.0 + 14.0;
            let half_span = 12.9;
            let eave_y = 15.6;
            let apex_y = 22.9;
            add_glazed_quad(
                mesh,
                [
                    [bay_x - half_span, 10.1, facade_z],
                    [bay_x + half_span, 10.1, facade_z],
                    [bay_x + half_span, eave_y, facade_z],
                    [bay_x - half_span, eave_y, facade_z],
                ],
                facade_normal,
                1.9,
                WINDOW_GLASS,
            );
            add_glazed_quad(
                mesh,
                [
                    [bay_x - half_span, eave_y, facade_z],
                    [bay_x + half_span, eave_y, facade_z],
                    [bay_x, apex_y, facade_z],
                    [bay_x, apex_y, facade_z],
                ],
                facade_normal,
                1.9,
                WINDOW_GLASS,
            );
            for mirror in [1.0, -1.0] {
                mesh.bar(
                    [bay_x + mirror * (half_span + 0.9), eave_y - 0.5, facade_z + side * 0.5],
                    [bay_x, apex_y + 0.1, facade_z + side * 0.5],
                    0.34,
                    17.0,
                    iron_green,
                );
            }
            mesh.block(bay_x, eave_y - 0.2, facade_z + side * 0.3, 2.0 * half_span, 0.45, 0.5, 17.0, iron_green).block(
                bay_x,
                12.6,
                facade_z + side * 0.25,
                2.0 * half_span,
                0.22,
                0.35,
                17.0,
                iron_green,
            );
            for [radius, thickness] in [[10.4, 0.32], [8.9, 0.16]] {
                let mut previous: Option<[f64; 2]> = None;
                for k in 0..=16 {
                    let angle = PI * k as f64 / 16.0;
                    let point = [bay_x + js::cos(angle) * radius, 11.6 + js::sin(angle) * radius];
                    if let Some(previous) = previous {
                        mesh.bar(
                            [previous[0], previous[1], facade_z + side * 0.55],
                            [point[0], point[1], facade_z + side * 0.55],
                            thickness,
                            17.0,
                            iron_green,
                        );
                    }
                    previous = Some(point);
                }
            }
            for offset_x in [-9.6, -6.4, -3.2, 0.0, 3.2, 6.4, 9.6] {
                mesh.block(
                    bay_x + offset_x,
                    10.1,
                    facade_z + side * 0.2,
                    0.14,
                    apex_y - 10.3 - offset_x.abs() * 0.57,
                    0.16,
                    17.0,
                    iron_green,
                );
            }
        }
    }
    for bay in 0..3 {
        let bay_x = bay as f64 * 28.0 + 14.0;
        for slope in [1.0, -1.0] {
            mesh.face(
                [[bay_x + slope * 14.2, 15.0, 14.8], [bay_x + slope * 14.2, 15.0, -14.8], [bay_x, 23.2, -14.8], [bay_x, 23.2, 14.8]],
                [slope, 1.0, 0.0],
                3.0,
                roof_grey,
            )
            .face(
                [[bay_x + slope * 14.2, 14.8, 14.8], [bay_x + slope * 14.2, 14.8, -14.8], [bay_x, 23.0, -14.8], [bay_x, 23.0, 14.8]],
                [-slope, -1.0, 0.0],
                9.0,
                [150.0, 152.0, 150.0],
            );
        }
    }
    mesh.block(hall_length / 2.0, 10.1, -17.2, 74.0, 0.35, 3.4, 15.0, [150.0, 146.0, 138.0])
        .block(hall_length / 2.0, 13.2, -16.9, 72.0, 0.5, 4.0, 17.0, iron_green)
        .block(hall_length / 2.0, 13.8, -18.7, 24.0, 1.7, 0.15, 15.0, [36.0, 44.0, 42.0]);
    add_stroke_text(mesh, "САНКТ-ПЕТЕРБУРГ", hall_length / 2.0, 14.0, -18.85, 1.25, 1.55, 0.12, 19.0, [70.0, 235.0, 140.0], -1.0);
    for end_x in [-3.0, hall_length + 3.0] {
        mesh.block(end_x, 10.1, 0.0, 8.0, 5.0, 20.0, 22.0, brick_color).block(end_x, 15.1, 0.0, 8.4, 0.5, 20.4, 15.0, stone_color);
    }
    for tower_x in [-12.8, hall_length + 15.0] {
        mesh.at(6975.0, -796.0, heading);
        mesh.lathe(
            tower_x,
            0.0,
            0.0,
            &[[14.7, 0.0], [14.7, 9.9], [14.0, 10.1], [14.0, 23.0], [14.35, 23.1], [14.35, 23.9], [13.5, 23.9], [13.5, 22.9], [0.01, 22.9]],
            22.0,
            brick_color,
            LatheOptions { hard: true, ..LatheOptions::segments(40) },
        );
        for ring in 0..11 {
            mesh.lathe(
                tower_x,
                1.2 + ring as f64 * 2.1,
                0.0,
                &[[if ring < 4 { 14.78 } else { 14.09 }, 0.0], [if ring < 4 { 14.78 } else { 14.09 }, 0.42]],
                15.0,
                stone_color,
                LatheOptions::segments(40),
            );
        }
        mesh.round(tower_x, 0.0, 14.8);
        let tower_spot = mesh.to_scene(tower_x, 0.0);
        let center = [tower_spot[0], -tower_spot[1]];
        for row in 0..5 {
            place_along_arc(mesh, Arc { center, radius: 14.02, from_angle: 0.0, to_angle: PI * 2.0 * 21.0 / 22.0 }, 22, |mesh| {
                mesh.block_with_alpha(0.0, 11.6 + row as f64 * 2.3, 0.0, 1.35, 1.25, 0.14, 18.0, [44.0, 52.0, 58.0], 191.0).block(
                    0.0,
                    11.5 + row as f64 * 2.3,
                    0.02,
                    1.6,
                    0.16,
                    0.22,
                    15.0,
                    stone_color,
                );
            });
        }
        place_along_arc(mesh, Arc { center, radius: 14.75, from_angle: 0.0, to_angle: PI * 2.0 * 15.0 / 16.0 }, 16, |mesh| {
            mesh.lathe(0.0, 7.6, 0.0, &[[0.95, -0.06], [0.95, 0.06], [0.01, 0.07]], 18.0, [44.0, 52.0, 58.0], LatheOptions::segments(12));
        });
        add_arc_lettering(
            mesh,
            "ЛАДОЖСКИЙ ВОКЗАЛ",
            ArcLettering {
                center,
                radius: 13.6,
                mid_angle: (if tower_x < 0.0 { 22.0 } else { 42.0 }) * (PI / 180.0),
                angle_step: 0.108,
                y: 24.4,
                letter_height: 1.9,
                thickness: 0.13,
                material: 19.0,
                color: [226.0, 230.0, 232.0],
            },
        );
    }
    {
        let concourse_outline =
            [[7035.5, -714.0], [7103.0, -757.6], [7094.5, -771.2], [7098.0, -773.0], [7063.8, -827.0], [7057.0, -831.5], [6989.0, -786.5]];
        let corner_count = concourse_outline.len();
        let concourse_center = [7050.0, -775.0];
        mesh.at(0.0, 0.0, 0.0);
        let center_vertex =
            mesh.add_vertex([concourse_center[0], 10.0, -concourse_center[1]], [0.0, 1.0, 0.0], 42.0, [96.0, 96.0, 98.0], [0.0, 0.0]);
        let ring_vertices =
            concourse_outline.map(|[px, py]| mesh.add_vertex([px, 10.0, -py], [0.0, 1.0, 0.0], 42.0, [96.0, 96.0, 98.0], [px, py]));
        for i in 0..corner_count {
            mesh.add_indices(&[
                center_vertex,
                ring_vertices[i],
                ring_vertices[(i + 1) % corner_count],
                center_vertex,
                ring_vertices[(i + 1) % corner_count],
                ring_vertices[i],
            ]);
        }
        for i in 0..corner_count {
            let [ax, ay] = concourse_outline[i];
            let [bx, by] = concourse_outline[(i + 1) % corner_count];
            let wall_length = length2(bx - ax, by - ay);
            if wall_length >= 9.0 && i != 5 {
                mesh.at((ax + bx) / 2.0, (ay + by) / 2.0, js::atan2(by - ay, bx - ax) / (PI / 180.0))
                    .block(0.0, 8.3, 0.0, wall_length, 2.0, 0.6, 15.0, [196.0, 194.0, 186.0])
                    .block(0.0, 0.0, 1.6, wall_length, 8.4, 0.3, 18.0, [36.0, 42.0, 46.0])
                    .rail(&[[-wall_length / 2.0, 0.0], [wall_length / 2.0, 0.0]], 10.3, 1.1, iron_green);
                let columns = js::round(wall_length / 5.6);
                for i in 0..=columns as u32 {
                    let i = f64::from(i);
                    mesh.block(-wall_length / 2.0 + wall_length * i / columns, 0.0, 0.0, 0.9, 8.4, 0.9, 15.0, [204.0, 202.0, 194.0]);
                }
                mesh.solid(0.0, 1.6, wall_length, 0.4);
            }
        }
    }
    mesh.at(6931.0, -768.0, 57.9);
    for [z0, z1, x0, x1, floor_y] in [[-35.5, -11.8, -33.0, 37.0, 4.5], [-11.4, 16.0, -28.0, 28.0, 3.6]] {
        let mid_z = (z0 + z1) / 2.0;
        let half_depth = (z1 - z0) / 2.0;
        let mid_x = (x0 + x1) / 2.0;
        let glass_color = [58.0, 72.0, 78.0];
        mesh.block(mid_x, floor_y, mid_z, x1 - x0, 0.7, z1 - z0, 15.0, [120.0, 118.0, 114.0]);
        for i in 0..=6 {
            for column_z in [z0 + 0.6, z1 - 0.6] {
                mesh.block(x0 + (x1 - x0) * i as f64 / 6.0, 0.0, column_z, 0.7, floor_y, 0.7, 15.0, [128.0, 126.0, 120.0]);
            }
        }
        for side in [1.0, -1.0] {
            let face_z = mid_z + side * half_depth;
            add_glazed_quad(
                mesh,
                [[x0, floor_y + 0.7, face_z], [x1, floor_y + 0.7, face_z], [x1, 10.4, face_z], [x0, 10.4, face_z]],
                [0.0, 0.0, side],
                1.7,
                glass_color,
            );
            for i in 0..=10 {
                mesh.block(
                    x0 + (x1 - x0) * i as f64 / 10.0,
                    floor_y + 0.7,
                    face_z + side * 0.1,
                    0.25,
                    10.4 - floor_y - 0.7,
                    0.25,
                    17.0,
                    iron_green,
                );
            }
            mesh.face(
                [
                    [x0 - 0.8, 10.0, face_z + side * 0.9],
                    [x1 + 0.8, 10.0, face_z + side * 0.9],
                    [x1 + 0.8, 16.6, mid_z],
                    [x0 - 0.8, 16.6, mid_z],
                ],
                [0.0, 1.0, side],
                3.0,
                [74.0, 82.0, 88.0],
            );
            let gable_x = if side > 0.0 { x1 } else { x0 };
            add_glazed_quad(
                mesh,
                [
                    [gable_x, floor_y + 0.7, mid_z - half_depth],
                    [gable_x, floor_y + 0.7, mid_z + half_depth],
                    [gable_x, 10.4, mid_z + half_depth],
                    [gable_x, 10.4, mid_z - half_depth],
                ],
                [side, 0.0, 0.0],
                1.7,
                glass_color,
            );
            add_glazed_quad(
                mesh,
                [[gable_x, 10.4, mid_z - half_depth], [gable_x, 10.4, mid_z + half_depth], [gable_x, 16.4, mid_z], [gable_x, 16.4, mid_z]],
                [side, 0.0, 0.0],
                1.7,
                glass_color,
            );
            mesh.bar([gable_x + side * 0.1, 12.2, mid_z - 1.9], [gable_x + side * 0.1, 12.2, mid_z + 1.9], 0.1, 17.0, iron_green);
            let mut previous: Option<[f64; 2]> = None;
            for k in 0..=14 {
                let angle = k as f64 / 7.0 * PI;
                let point = [12.2 + js::sin(angle) * 2.1, mid_z + js::cos(angle) * 2.1];
                if let Some(previous) = previous {
                    mesh.bar(
                        [gable_x + side * 0.15, previous[0], previous[1]],
                        [gable_x + side * 0.15, point[0], point[1]],
                        0.2,
                        9.0,
                        [196.0, 200.0, 200.0],
                    );
                }
                previous = Some(point);
            }
            for side2 in [1.0, -1.0] {
                mesh.bar(
                    [gable_x + side * 0.3, 10.2, mid_z + side2 * half_depth],
                    [gable_x + side * 0.3, 16.5, mid_z],
                    0.22,
                    17.0,
                    iron_green,
                );
            }
        }
        mesh.solid(mid_x, mid_z, x1 - x0, 0.5);
    }
}
