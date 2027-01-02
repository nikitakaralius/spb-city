use std::f64::consts::PI;

use crate::landmarks::city_landmarks::kit::add_stroke_text;
use shared::geometry::{LatheOptions, MeshBuilder, Rgb};
use shared::js::{atan2, cos, round, sin};
use shared::math::length2;

const PAVILION_GLASS: Rgb = [40.0, 52.0, 64.0];

const PAVILION_FRAME: Rgb = [50.0, 54.0, 60.0];

const PAVILION_STEEL: Rgb = [196.0, 200.0, 204.0];

const METRO_BLUE: Rgb = [60.0, 120.0, 255.0];

const METRO_LIGHT: Rgb = [236.0, 240.0, 250.0];

pub const CONSTRUCTION_BOUNDS: [f64; 4] = [-8475.0, 5206.0, -8300.0, 5338.0];

fn add_metro_emblem(mesh: &mut MeshBuilder, x: f64, y: f64, z: f64, size: f64, material: f64, color: Rgb) {
    let stroke = size * 0.075;
    for side in [-1.0, 1.0] {
        let mut previous: Option<[f64; 2]> = None;
        for i in (0..=7).map(f64::from) {
            let angle = ((-62.0 + i * 18.6) * PI) / 180.0;
            let point = [x + side * cos(angle) * size * 0.62, y + sin(angle) * size * 0.62];
            if let Some(previous) = previous {
                mesh.bar([previous[0], previous[1], z], [point[0], point[1], z], stroke * 1.25, material, color);
            }
            previous = Some(point);
        }
        mesh.bar([x + side * size * 0.3, y + size * 0.54, z], [x, y - size * 0.42, z], stroke * 1.1, material, color);
    }
}

/// Павильоны Горного и Путиловской, стеклянная башня и стройка
pub fn add_new_metro_sites(mesh: &mut MeshBuilder) {
    for (x, y, dir_x, dir_y, has_emblem) in [(-3061.9, -757.5, -0.51, 0.86, true), (-3026.0, -709.2, -0.87, -0.5, false)] {
        let heading = (atan2(dir_x, -dir_y) * 180.0) / PI;
        let rust_color = [202.0, 112.0, 48.0];
        let roof_height_at = |z: f64| 3.5 + (z + 8.4) * 0.215;
        mesh.at(x, y, heading);
        mesh.block(0.0, 0.0, 0.0, 8.6, 0.32, 16.6, 2.0, [150.0, 146.0, 140.0]);
        let roof_point = |[x, z]: [f64; 2], lift: f64| [x, roof_height_at(z) + lift, z];
        let roof_corners = [[-5.1, -8.6], [5.1, -8.6], [5.1, 9.6], [-5.1, 9.6]];
        mesh.face(roof_corners.map(|corner| roof_point(corner, 0.5)), [0.0, 1.0, 0.0], 15.0, rust_color).face(
            roof_corners.map(|corner| roof_point(corner, 0.0)),
            [0.0, -1.0, 0.0],
            15.0,
            [150.0, 92.0, 48.0],
        );
        for (i, &corner) in roof_corners.iter().enumerate() {
            let next_corner = roof_corners[(i + 1) % 4];
            mesh.face(
                [roof_point(corner, 0.0), roof_point(next_corner, 0.0), roof_point(next_corner, 0.5), roof_point(corner, 0.5)],
                [[0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]][i],
                15.0,
                rust_color,
            );
        }
        for side in [-1.0, 1.0] {
            mesh.face(
                [
                    [side * 3.7, 0.9, -7.6],
                    [side * 3.7, 0.9, 7.2],
                    [side * 3.7, roof_height_at(7.2), 7.2],
                    [side * 3.7, roof_height_at(-7.6), -7.6],
                ],
                [side, 0.0, 0.0],
                18.0,
                PAVILION_GLASS,
            )
            .block(side * 3.7, 0.3, -0.2, 0.3, 0.7, 15.0, 2.0, [128.0, 124.0, 120.0]);
            for i in (0..=7).map(f64::from) {
                let z = -7.6 + i * 2.11;
                mesh.block(side * 3.74, 0.9, z, 0.1, roof_height_at(z) - 0.9, 0.09, 23.0, PAVILION_FRAME);
            }
            for rail_y in [2.4, 3.6] {
                mesh.block(
                    side * 3.75,
                    rail_y,
                    if rail_y < 3.0 { 0.0 } else { 1.2 },
                    0.07,
                    0.07,
                    if rail_y < 3.0 { 14.8 } else { 12.2 },
                    23.0,
                    PAVILION_FRAME,
                );
            }
            for i in (0..3).map(f64::from) {
                let z = -5.4 + i * 4.7;
                mesh.bar([side * 4.5, 0.3, z], [side * 3.95, roof_height_at(z - 1.6), z - 1.6], 0.13, 23.0, PAVILION_STEEL).bar(
                    [side * 4.5, 0.3, z],
                    [side * 3.95, roof_height_at(z + 1.6), z + 1.6],
                    0.13,
                    23.0,
                    PAVILION_STEEL,
                );
            }
            mesh.beam(
                [side * 3.55, 0.3, 7.9],
                [side * 4.1, roof_height_at(8.5), 8.6],
                [0.45, 0.3],
                [0.75, 0.35],
                23.0,
                [146.0, 150.0, 154.0],
            );
        }
        mesh.block(0.0, 0.32, 7.3, 6.5, 2.5, 0.12, 18.0, PAVILION_GLASS).block(0.0, 2.8, 7.45, 6.6, 0.22, 0.5, 23.0, PAVILION_STEEL);
        for i in (0..=5).map(f64::from) {
            mesh.block(-3.2 + i * 1.28, 0.32, 7.42, 0.1, 2.5, 0.1, 23.0, PAVILION_FRAME);
        }
        mesh.block(0.0, 1.35, 7.4, 6.3, 0.1, 0.05, 15.0, [226.0, 186.0, 40.0]);
        mesh.block(0.0, 3.0, 7.3, 6.9, 1.75, 0.16, 15.0, [150.0, 78.0, 36.0]);
        for i in (0..9).map(f64::from) {
            mesh.block(0.0, 3.05 + i * 0.19, 7.42, 6.9, 0.08, 0.12, 15.0, rust_color);
        }
        mesh.block(0.0, 4.75, 7.25, 6.9, roof_height_at(7.3) - 4.75, 0.1, 18.0, PAVILION_GLASS);
        if has_emblem {
            add_metro_emblem(mesh, 0.0, 3.9, 7.75, 1.5, 19.0, METRO_LIGHT);
        } else {
            add_stroke_text(mesh, "ГОРНЫЙ ИНСТИТУТ", 0.0, 5.15, 7.5, 0.58, 0.445, 0.036, 19.0, [255.0, 176.0, 84.0], 1.0);
        }
        mesh.block(0.0, 0.3, -7.7, 7.4, roof_height_at(-7.7) - 0.3, 0.2, 15.0, [150.0, 154.0, 156.0]).block(
            0.0,
            0.3,
            9.2,
            8.0,
            0.02,
            2.0,
            15.0,
            [60.0, 62.0, 66.0],
        );
    }
    {
        let tower_corners =
            [[-4801.0, -8898.2], [-4787.6, -8925.0], [-4755.8, -8927.6], [-4740.0, -8902.2], [-4753.6, -8874.2], [-4784.4, -8872.0]];
        let tower_x = -4770.4;
        let tower_y = -8899.9;
        let wall_heights = [21.5, 21.5, 24.6, 21.5, 21.5, 21.5];
        let add_tower_cap = |mesh: &mut MeshBuilder, scale: f64, cap_y: f64, material: f64, color: Rgb| {
            mesh.at(tower_x, tower_y, 0.0);
            let cap_ring = tower_corners.map(|[px, py]| [(px - tower_x) * scale, -(py - tower_y) * scale]);
            for i in [0, 2, 4] {
                let [first, second, third] = [i, i + 1, i + 2].map(|corner| cap_ring[corner % 6]);
                mesh.face(
                    [[0.0, cap_y, 0.0], [first[0], cap_y, first[1]], [second[0], cap_y, second[1]], [third[0], cap_y, third[1]]],
                    [0.0, 1.0, 0.0],
                    material,
                    color,
                );
            }
        };
        add_tower_cap(mesh, 1.1, 0.5, 2.0, [142.0, 138.0, 134.0]);
        add_tower_cap(mesh, 1.0, 21.4, 15.0, [120.0, 122.0, 126.0]);
        for (wall, from) in tower_corners.into_iter().enumerate() {
            let to = tower_corners[(wall + 1) % 6];
            let wall_length = length2(to[0] - from[0], to[1] - from[1]);
            let normal_x = -((to[1] - from[1]) / wall_length);
            let normal_y = (to[0] - from[0]) / wall_length;
            let mid_x = (from[0] + to[0]) / 2.0 - tower_x;
            let mid_y = (from[1] + to[1]) / 2.0 - tower_y;
            let outward = if normal_x * mid_x + normal_y * mid_y > 0.0 { 1.0 } else { -1.0 };
            let heading = (atan2(normal_x * outward, -normal_y * outward) * 180.0) / PI;
            let wall_height = wall_heights[wall];
            let is_entrance = wall == 1 || wall == 2;
            mesh.at((from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0, heading);
            mesh.block(0.0, 0.0, 2.3, wall_length * 1.09, 0.5, 4.6, 2.0, [142.0, 138.0, 134.0]).block(
                0.0,
                0.0,
                5.0,
                wall_length * 1.12,
                0.25,
                1.2,
                2.0,
                [150.0, 146.0, 142.0],
            );
            mesh.block(0.0, 0.5, -1.9, wall_length - 3.0, 3.6, 0.12, 18.0, PAVILION_GLASS).block(
                0.0,
                4.1,
                -0.6,
                wall_length,
                0.5,
                3.2,
                15.0,
                PAVILION_FRAME,
            );
            for i in (0..=round(wall_length / 5.2) as i32).map(f64::from) {
                mesh.block(
                    (i / round(wall_length / 5.2) - 0.5) * (wall_length - 1.6),
                    0.5,
                    -0.3,
                    1.0,
                    3.6,
                    1.0,
                    2.0,
                    [118.0, 114.0, 112.0],
                );
            }
            mesh.face(
                [
                    [-wall_length / 2.0, 4.6, 0.0],
                    [wall_length / 2.0, 4.6, 0.0],
                    [wall_length / 2.0, wall_height, 0.0],
                    [-wall_length / 2.0, wall_height, 0.0],
                ],
                [0.0, 0.0, 1.0],
                18.0,
                PAVILION_GLASS,
            );
            let mullions = round(wall_length / 2.6);
            for i in (0..=mullions as i32).map(f64::from) {
                mesh.block((i / mullions - 0.5) * wall_length, 4.6, 0.32, 0.07, wall_height - 4.6, 0.07, 15.0, PAVILION_STEEL);
            }
            for floor in (0..=5).map(f64::from) {
                mesh.block(0.0, 4.6 + floor * 3.35, 0.32, wall_length, 0.09, 0.09, 15.0, PAVILION_STEEL);
            }
            mesh.block(0.0, 17.9, 0.42, wall_length, 0.3, 0.16, 19.0, METRO_BLUE);
            if is_entrance {
                mesh.block(0.0, 4.35, 1.0, wall_length * 0.8, 0.22, 0.16, 19.0, METRO_BLUE);
            }
            if wall == 2 {
                for i in (0..24).map(f64::from) {
                    mesh.block(0.0, 5.2 + i * 0.8, 0.5, wall_length, 0.12, 0.24, 15.0, PAVILION_STEEL);
                }
            }
            if wall == 1 {
                let shaft_x = wall_length / 2.0 - 6.2;
                mesh.block(shaft_x, 4.6, 0.35, 12.4, 20.0, 1.1, 18.0, PAVILION_GLASS);
                for i in (0..25).map(f64::from) {
                    mesh.block(shaft_x, 5.0 + i * 0.8, 0.95, 12.5, 0.12, 0.24, 15.0, PAVILION_STEEL);
                }
                mesh.block(shaft_x, 24.4, -5.0, 12.6, 0.3, 11.8, 15.0, PAVILION_STEEL);
                add_metro_emblem(mesh, shaft_x + 2.2, 21.6, 1.3, 3.6, 19.0, METRO_LIGHT);
            }
            if wall == 2 {
                mesh.block(0.0, 24.5, -5.0, wall_length, 0.3, 10.6, 15.0, PAVILION_STEEL)
                    .block(0.0, 21.4, -10.2, wall_length, 3.2, 0.2, 15.0, PAVILION_FRAME)
                    .block(wall_length / 2.0 - 3.0, 4.6, 0.8, 5.6, 21.6, 2.4, 15.0, PAVILION_FRAME);
                for i in (0..27).map(f64::from) {
                    mesh.block(wall_length / 2.0 - 3.0, 4.9 + i * 0.8, 2.05, 5.8, 0.12, 0.24, 15.0, PAVILION_STEEL);
                }
            }
            if is_entrance {
                mesh.block(0.0, 4.2, 1.9, 9.0, 0.28, 3.6, 15.0, PAVILION_FRAME);
                for i in (0..6).map(f64::from) {
                    mesh.block((i - 2.5) * 1.4, 0.5, -1.75, 0.12, 2.7, 0.12, 15.0, PAVILION_STEEL);
                }
                mesh.block(0.0, 3.3, -1.7, 9.0, 0.4, 0.1, 19.0, METRO_LIGHT);
            }
        }
        for i in (0..9).map(f64::from) {
            mesh.at(-4758.0 + i * 3.1, -8936.0 + i * 3.6, 0.0).ball(0.0, 0.1, 0.0, [0.32, 0.3, 0.32], 2.0, [190.0, 186.0, 180.0], 8);
        }
    }
    {
        let limestone = [214.0, 184.0, 142.0];
        let column_color = [190.0, 160.0, 120.0];
        let front_start = [-2842.8, -6659.2];
        let front_end = [-2797.0, -6682.4];
        let front_length = 51.3;
        let heading = (atan2(0.452, -0.892) * 180.0) / PI;
        mesh.at((front_start[0] + front_end[0]) / 2.0, (front_start[1] + front_end[1]) / 2.0, heading);
        let pavilion_height = 9.4;
        let left_x = -front_length / 2.0;
        let right_x = front_length / 2.0;
        let porch_left = -14.5;
        let porch_right = 19.5;
        let porch_width = porch_right - porch_left;
        let porch_center = (porch_left + porch_right) / 2.0;
        mesh.block((left_x + porch_left) / 2.0, 0.9, -6.6, porch_left - left_x, pavilion_height - 0.9, 13.2, 15.0, limestone)
            .block((porch_right + right_x) / 2.0, 0.9, -6.6, right_x - porch_right, pavilion_height - 0.9, 13.2, 15.0, limestone)
            .block(porch_center, 6.4, -6.6, porch_width, pavilion_height - 6.4, 13.2, 15.0, limestone)
            .block(porch_center, 0.9, -8.7, porch_width, 5.5, 9.0, 15.0, limestone)
            .block(0.0, 0.0, -6.6, front_length + 0.5, 0.95, 13.6, 2.0, [150.0, 150.0, 150.0]);
        mesh.block(0.0, pavilion_height, -6.6, front_length - 0.4, 0.12, 12.8, 15.0, [92.0, 94.0, 96.0]);
        for i in (0..7).map(f64::from) {
            mesh.block(
                porch_center - porch_width / 2.0 + 0.6 + (i * (porch_width - 1.2)) / 6.0,
                0.9,
                -0.65,
                1.2,
                5.5,
                1.2,
                15.0,
                column_color,
            );
        }
        mesh.block(porch_center, 1.0, -4.1, porch_width, 4.4, 0.1, 18.0, PAVILION_GLASS);
        for i in (0..=17).map(f64::from) {
            mesh.block(porch_left + i * 2.0, 1.0, -4.0, 0.09, 4.4, 0.12, 15.0, PAVILION_FRAME);
        }
        for [panel_x, mirror] in [[porch_center - porch_width * 0.28, 1.0], [porch_center + porch_width * 0.2, -1.0]] {
            mesh.block(panel_x, 1.2, -3.95, 5.0, 4.9, 0.12, 15.0, [70.0, 92.0, 128.0]);
            for (patch_x, patch_y, patch_width, patch_height, patch_color) in [
                (-1.4, 0.2, 1.4, 2.0, [214.0, 72.0, 38.0]),
                (0.6, 2.4, 1.7, 1.7, [206.0, 60.0, 34.0]),
                (1.7, 0.4, 0.8, 3.0, [30.0, 40.0, 66.0]),
                (-1.7, 3.2, 1.0, 1.3, [164.0, 178.0, 190.0]),
                (0.2, 0.5, 0.9, 1.2, [226.0, 120.0, 60.0]),
            ] {
                mesh.block(panel_x + patch_x * mirror, 1.2 + patch_y, -3.86, patch_width, patch_height, 0.06, 15.0, patch_color);
            }
        }
        for step in (0..5).map(f64::from) {
            mesh.block(porch_center, 0.0, 0.35 + step * 0.36, porch_width - 1.0, 0.9 - step * 0.18, 0.36, 2.0, [156.0, 152.0, 148.0]);
        }
        for rail_x in [porch_left + 6.0, porch_center, porch_right - 6.0] {
            mesh.bar([rail_x, 1.8, 0.0], [rail_x, 0.95, 2.1], 0.04, 23.0, PAVILION_STEEL);
        }
        for i in (0..9).map(f64::from) {
            mesh.block(porch_left + 2.0 + i * 3.8, 6.33, -2.0, 0.16, 0.08, 3.4, 19.0, [255.0, 236.0, 200.0]);
        }
        add_stroke_text(mesh, "МЕТРОПОЛИТЕН", porch_center - 6.0, 8.15, 0.04, 0.75, 0.85, 0.05, 15.0, [120.0, 96.0, 66.0], 1.0);
        add_stroke_text(mesh, "СТАНЦИЯ ПУТИЛОВСКАЯ", porch_center + 1.0, 7.0, 0.04, 0.75, 0.85, 0.05, 15.0, [120.0, 96.0, 66.0], 1.0);
        mesh.bar([porch_left - 1.0, pavilion_height, -0.8], [porch_left - 1.0, pavilion_height + 0.6, -0.8], 0.05, 23.0, PAVILION_FRAME);
        add_metro_emblem(mesh, porch_left - 1.0, pavilion_height + 1.3, -0.8, 1.5, 19.0, [90.0, 140.0, 255.0]);
    }
    {
        let [min_x, min_y, max_x, max_y] = CONSTRUCTION_BOUNDS;
        let fence_color = [186.0, 190.0, 192.0];
        let excavator_yellow = [226.0, 170.0, 30.0];
        let crane_green = [70.0, 170.0, 70.0];
        let pit_edge_color = [168.0, 164.0, 156.0];
        for [fence_x, fence_y, fence_length, fence_heading] in [
            [(min_x + max_x) / 2.0, min_y, max_x - min_x, 0.0],
            [(min_x + max_x) / 2.0, max_y, max_x - min_x, 0.0],
            [min_x, (min_y + max_y) / 2.0, max_y - min_y, 90.0],
            [max_x, (min_y + max_y) / 2.0, max_y - min_y, 90.0],
        ] {
            mesh.at(fence_x, fence_y, fence_heading);
            let gate_width = if fence_y == max_y { 9.0 } else { 0.0 };
            for side in if gate_width != 0.0 { &[-1.0, 1.0][..] } else { &[0.0] } {
                let section_length = if gate_width != 0.0 { (fence_length - gate_width) / 2.0 } else { fence_length };
                let section_center = (side * (section_length + gate_width)) / 2.0;
                mesh.block(section_center, 0.05, 0.0, section_length, 2.9, 0.06, 15.0, fence_color).solid(
                    section_center,
                    0.0,
                    section_length,
                    0.4,
                );
                let panels = round(section_length / 6.0);
                for i in (0..=panels as i32).map(f64::from) {
                    mesh.block(section_center + (i / panels - 0.5) * section_length, 0.0, 0.0, 0.14, 3.1, 0.2, 15.0, [128.0, 132.0, 136.0]);
                }
            }
        }
        mesh.at(-8392.0, 5268.0, 0.0);
        let pit_segments = 44.0;
        let pit_radius = 43.0;
        for i in (0..pit_segments as i32).map(f64::from) {
            let angle = ((i + 0.5) / pit_segments) * PI * 2.0;
            for radius in [pit_radius, pit_radius + 1.6] {
                let spot = mesh.to_scene(cos(angle) * radius, sin(angle) * radius);
                let origin = [mesh.origin_x, mesh.origin_y];
                mesh.at(spot[0], -spot[1], 90.0 - (angle * 180.0) / PI)
                    .block(0.0, -0.1, 0.0, (2.0 * PI * radius) / pit_segments + 0.1, 0.75, 0.35, 2.0, pit_edge_color)
                    .at(origin[0], origin[1], 0.0);
            }
        }
        for i in 0..5 {
            for j in 0..4 {
                for k in 0..4 {
                    mesh.bar(
                        [
                            -8.0 + f64::from(i) * 2.6 + (f64::from(k % 2)) * 0.8,
                            0.0,
                            -6.0 + f64::from(j) * 2.6 + (if k > 1 { 0.8 } else { 0.0 }),
                        ],
                        [
                            -8.0 + f64::from(i) * 2.6 + (f64::from(k % 2)) * 0.8,
                            2.2 + (f64::from((i * 7 + j) % 3)) * 0.5,
                            -6.0 + f64::from(j) * 2.6 + (if k > 1 { 0.8 } else { 0.0 }),
                        ],
                        0.045,
                        15.0,
                        [120.0, 72.0, 46.0],
                    );
                }
            }
        }
        for (x, z, radius, height, color) in [
            (-58.0, 38.0, 8.0, 4.0, [150.0, 122.0, 86.0]),
            (-66.0, 20.0, 6.0, 3.0, [92.0, 90.0, 88.0]),
            (62.0, 46.0, 9.0, 4.4, [158.0, 128.0, 88.0]),
            (24.0, 14.0, 5.0, 1.8, [108.0, 94.0, 76.0]),
            (-22.0, 22.0, 6.0, 1.6, [112.0, 98.0, 80.0]),
            (72.0, 20.0, 5.0, 2.4, [128.0, 126.0, 122.0]),
        ] {
            mesh.lathe(
                x,
                0.0,
                z,
                &[[radius, 0.0], [radius * 0.62, height * 0.55], [radius * 0.2, height * 0.95], [0.05, height]],
                15.0,
                color,
                LatheOptions { scale_z: 0.8, ..LatheOptions::segments(14) },
            );
        }
        let place_crawler = |mesh: &mut MeshBuilder, x: f64, z: f64, heading: f64, color: Rgb| {
            let spot = mesh.to_scene(x, z);
            mesh.at(spot[0], -spot[1], heading);
            for side in [-1.0, 1.0] {
                mesh.block(0.0, 0.05, side * 1.7, 6.0, 1.1, 0.9, 15.0, [44.0, 44.0, 46.0]);
            }
            mesh.block(-0.6, 1.25, 0.0, 6.4, 2.0, 3.2, 15.0, color).block(1.9, 1.25, 1.1, 1.6, 2.4, 1.2, 18.0, PAVILION_GLASS);
        };
        let reset_site = |mesh: &mut MeshBuilder| {
            mesh.at(-8392.0, 5268.0, 0.0);
        };
        for [x, z, heading] in [[6.0, -10.0, 20.0], [-26.0, -20.0, 200.0]] {
            place_crawler(mesh, x, z, heading, excavator_yellow);
            mesh.block(3.9, 0.6, 0.0, 0.9, 25.0, 0.9, 15.0, excavator_yellow)
                .block(5.0, 0.2, 0.0, 0.5, 21.0, 0.5, 23.0, [150.0, 152.0, 156.0])
                .bar([-1.0, 3.2, 0.0], [3.8, 17.0, 0.0], 0.16, 15.0, excavator_yellow)
                .block(4.4, 24.6, 0.0, 2.2, 0.8, 1.1, 15.0, [60.0, 60.0, 62.0])
                .block(5.0, 5.0 + (x % 5.0), 0.0, 1.3, 1.7, 1.3, 15.0, [60.0, 60.0, 62.0]);
            reset_site(mesh);
        }
        for [x, z, heading, boom_length] in [[26.0, -34.0, 140.0, 38.0], [-52.0, -30.0, 30.0, 44.0]] {
            place_crawler(mesh, x, z, heading, crane_green);
            let boom_x = |t: f64| 1.6 + t * boom_length * 0.42;
            let boom_y = |t: f64| 2.6 + t * boom_length * 0.9;
            for offset_x in [-0.5, 0.5] {
                for offset_z in [-0.5, 0.5] {
                    mesh.bar(
                        [boom_x(0.0) + offset_x, boom_y(0.0), offset_z],
                        [boom_x(1.0) + offset_x * 0.4, boom_y(1.0), offset_z * 0.4],
                        0.07,
                        15.0,
                        crane_green,
                    );
                }
            }
            for i in 0..16 {
                for side in [-0.5, 0.5] {
                    mesh.bar(
                        [
                            boom_x(f64::from(i) / 16.0) + (if i % 2 != 0 { 0.5 } else { -0.5 }),
                            boom_y(f64::from(i) / 16.0),
                            side * (1.0 - f64::from(i) / 28.0),
                        ],
                        [
                            boom_x((f64::from(i) + 1.0) / 16.0) + (if i % 2 != 0 { -0.4 } else { 0.4 }),
                            boom_y((f64::from(i) + 1.0) / 16.0),
                            side * (1.0 - f64::from(i) / 28.0),
                        ],
                        0.045,
                        15.0,
                        crane_green,
                    );
                }
            }
            mesh.bar([-3.0, 3.2, 0.0], [boom_x(1.0), boom_y(1.0), 0.0], 0.05, 23.0, PAVILION_FRAME)
                .bar([boom_x(1.0), boom_y(1.0), 0.0], [boom_x(1.0) + 0.2, 6.0, 0.0], 0.03, 23.0, PAVILION_FRAME)
                .block(boom_x(1.0) + 0.2, 5.0, 0.0, 0.5, 1.0, 0.4, 15.0, excavator_yellow);
            reset_site(mesh);
        }
        for i in 0..7 {
            for level in (0..2).map(f64::from) {
                mesh.block(
                    -70.0 + f64::from(i) * 6.2,
                    level * 2.6,
                    -60.0,
                    6.0,
                    2.55,
                    2.5,
                    15.0,
                    if i % 3 != 0 { [226.0, 228.0, 228.0] } else { [44.0, 96.0, 170.0] },
                )
                .block(-70.0 + f64::from(i) * 6.2 + 1.4, level * 2.6 + 1.0, -58.72, 1.3, 1.0, 0.06, 18.0, PAVILION_GLASS);
            }
        }
        for [truck_x, truck_z, heading] in [[52.0, 8.0, 70.0], [58.0, -2.0, 64.0], [-60.0, -6.0, 100.0], [40.0, 52.0, 10.0]] {
            let spot = mesh.to_scene(truck_x, truck_z);
            mesh.at(spot[0], -spot[1], heading)
                .block(-1.2, 1.1, 0.0, 5.0, 1.6, 2.4, 15.0, [44.0, 86.0, 150.0])
                .block(2.7, 0.7, 0.0, 1.9, 2.2, 2.3, 15.0, [230.0, 232.0, 232.0])
                .block(3.66, 1.8, 0.0, 0.05, 0.9, 2.0, 18.0, PAVILION_GLASS);
            for wheel_x in [-2.9, -1.5, 2.7] {
                for side in [-1.0, 1.0] {
                    mesh.block(wheel_x, 0.05, side, 1.0, 1.0, 0.35, 15.0, [30.0, 30.0, 32.0]);
                }
            }
            reset_site(mesh);
        }
        for i in 0..6 {
            mesh.block(
                64.0 + (f64::from(i % 2)) * 3.2,
                0.1 + (f64::from(i >> 1)) * 0.42,
                -38.0,
                2.6,
                0.36,
                11.0,
                15.0,
                if i % 2 != 0 { [130.0, 84.0, 56.0] } else { [168.0, 164.0, 156.0] },
            );
        }
    }
}
