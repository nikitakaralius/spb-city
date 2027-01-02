//! Биржа на Стрелке.

use crate::landmarks::carved_door::add_carved_door;
use crate::landmarks::facade_kit::arch_outline;
use shared::geometry::{LatheOptions, MeshBuilder, Polygon, Rgb, SlabFaces, TubeOptions, WallSlab, add_flat_polygon, add_wall_slab};
use shared::js::{cos, sin};
use shared::landmarks::statues::{ArmPose, FigureOptions, HorseOptions, RoofFigure, add_horse, add_roof_figure, add_statue};
use shared::math::length2;
use std::f64::consts::PI;

const EXCHANGE_X: f64 = -624.3;
const EXCHANGE_Y: f64 = 494.2;
const EXCHANGE_TURN: f64 = 31.0;
const LIMESTONE_TRIM: Rgb = [226.0, 220.0, 204.0];
const EXCHANGE_WALL: Rgb = [255.0, 247.0, 226.0];
const EXCHANGE_GRANITE: Rgb = [158.0, 150.0, 138.0];
const EXCHANGE_GLASS: Rgb = [46.0, 52.0, 60.0];
const EXCHANGE_ROOF: Rgb = [128.0, 140.0, 146.0];
const SCULPTURE_STONE: Rgb = [222.0, 216.0, 202.0];
/// Выдавливает плоский контур в объём с боковыми гранями.
fn add_extruded_outline(mesh: &mut MeshBuilder, outline: &[[f64; 2]], back_z: f64, front_z: f64, color: Rgb, material: f64) {
    add_flat_polygon(mesh, Polygon::new(outline, front_z, color).of(material));
    for i in 0..outline.len() {
        let [x, y] = outline[i];
        let [next_x, next_y] = outline[(i + 1) % outline.len()];
        let normal_x = next_y - y;
        let normal_y = x - next_x;
        let edge_length = length2(normal_x, normal_y);
        if edge_length < 0.01 {
            continue;
        }
        let side_vertex = |mesh: &mut MeshBuilder, x: f64, y: f64, z: f64, u: f64| {
            mesh.add_vertex([x, y, z], [normal_x, normal_y, 0.0], material, color, [u, z])
        };
        let corners = [
            side_vertex(mesh, x, y, front_z, 0.0),
            side_vertex(mesh, x, y, back_z, 0.0),
            side_vertex(mesh, next_x, next_y, back_z, edge_length),
            side_vertex(mesh, next_x, next_y, front_z, edge_length),
        ];
        mesh.add_quad(corners);
    }
}

/// Полукруглое окно с клинчатыми камнями вокруг.
#[allow(clippy::too_many_arguments)]
fn add_thermal_window(
    mesh: &mut MeshBuilder,
    center_x: f64,
    base_y: f64,
    face_z: f64,
    radius: f64,
    stone_count: u32,
    even_radius: f64,
    odd_radius: f64,
    depth: f64,
) {
    let arc_point = |distance: f64, angle: f64| [center_x + cos(angle) * distance, base_y + sin(angle) * distance];
    let mut glass_outline = Vec::new();
    for i in 0..=20 {
        glass_outline.push(arc_point(radius, (f64::from(i) / 20.0) * PI));
    }
    add_flat_polygon(
        mesh,
        Polygon::new(&glass_outline, face_z + 0.06, EXCHANGE_GLASS)
            .of(18.0)
            .tiled([if radius > 4.0 { 14.0 } else { 4.0 }, if radius > 4.0 { 7.0 } else { 2.0 }]),
    );
    for mullion_share in [-0.36, 0.36] {
        add_wall_slab(
            mesh,
            WallSlab::new(
                center_x + mullion_share * radius,
                base_y,
                radius * 0.1,
                (1.0 - mullion_share * mullion_share).sqrt() * radius,
                face_z,
                face_z + depth * 0.55,
                LIMESTONE_TRIM,
            ),
        );
    }
    add_wall_slab(
        mesh,
        WallSlab::new(center_x, base_y + radius * 0.42, radius * 1.8, radius * 0.06, face_z, face_z + depth * 0.45, LIMESTONE_TRIM),
    );
    for i in 0..stone_count {
        let from_angle = (f64::from(i) / f64::from(stone_count)) * PI + 0.006;
        let to_angle = ((f64::from(i) + 1.0) / f64::from(stone_count)) * PI - 0.006;
        let outer_radius = if i & 1 == 1 { odd_radius } else { even_radius };
        let mut stone = vec![
            arc_point(radius, from_angle),
            arc_point(outer_radius, from_angle),
            arc_point(outer_radius, (from_angle + to_angle) / 2.0),
            arc_point(outer_radius, to_angle),
            arc_point(radius, to_angle),
        ];
        if stone_count < 14 {
            stone.push(arc_point(radius, (from_angle + to_angle) / 2.0));
        }
        add_extruded_outline(
            mesh,
            &stone,
            face_z,
            face_z + (if i & 1 == 1 { depth } else { depth * 0.86 }) + (if i == stone_count / 2 { depth * 0.25 } else { 0.0 }),
            LIMESTONE_TRIM,
            15.0,
        );
    }
}

/// Биржа на стрелке: стилобат, колоннада, скульптуры, Нептун.
pub fn add_stock_exchange(mesh: &mut MeshBuilder) {
    let use_exchange_frame = |mesh: &mut MeshBuilder| {
        mesh.at(EXCHANGE_X, EXCHANGE_Y, EXCHANGE_TURN);
    };
    use_exchange_frame(mesh);
    mesh.block(0.0, 0.0, 0.0, 95.4, 3.0, 71.0, 2.0, EXCHANGE_GRANITE);
    for side_x in [1.0, -1.0] {
        for side_z in [1.0, -1.0] {
            mesh.block(side_x * 51.1, 0.0, side_z * 24.6, 6.8, 3.0, 9.0, 2.0, EXCHANGE_GRANITE)
                .block(side_x * 51.1, 3.0, side_z * 24.6, 7.1, 0.28, 9.3, 2.0, EXCHANGE_GRANITE)
                .solid(side_x * 51.1, side_z * 24.6, 6.8, 9.0);
        }
        for i in 0..14 {
            mesh.block(
                side_x * (47.7 + (13.0 - f64::from(i)) * 0.21),
                f64::from(i) * 0.2,
                0.0,
                (13.0 - f64::from(i)) * 0.42 + 0.84,
                0.22,
                40.2,
                16.0,
                if i & 1 == 1 { [150.0, 142.0, 130.0] } else { [158.0, 150.0, 138.0] },
            );
        }
        mesh.block(0.0, 0.0, side_x * 38.9, 21.0, 3.0, 6.8, 2.0, EXCHANGE_GRANITE).solid(0.0, side_x * 38.9, 21.0, 6.8);
        for side in [1.0, -1.0] {
            let top_vertex = |mesh: &mut MeshBuilder, x: f64, y: f64, z: f64| {
                mesh.add_vertex([side * x, y, side_x * z], [0.0, 1.0, 0.0], 2.0, EXCHANGE_GRANITE, [x, z])
            };
            let wall_vertex = |mesh: &mut MeshBuilder, x: f64, y: f64, z: f64| {
                mesh.add_vertex([side * x, y, side_x * z], [0.0, 0.0, side_x], 2.0, EXCHANGE_GRANITE, [x, y])
            };
            let corners = if side * side_x > 0.0 {
                [
                    top_vertex(mesh, 10.5, 3.0, 42.3),
                    top_vertex(mesh, 33.4, 0.05, 42.3),
                    top_vertex(mesh, 33.4, 0.05, 35.5),
                    top_vertex(mesh, 10.5, 3.0, 35.5),
                ]
            } else {
                [
                    top_vertex(mesh, 10.5, 3.0, 35.5),
                    top_vertex(mesh, 33.4, 0.05, 35.5),
                    top_vertex(mesh, 33.4, 0.05, 42.3),
                    top_vertex(mesh, 10.5, 3.0, 42.3),
                ]
            };
            mesh.add_quad(corners);
            let corners = if side * side_x > 0.0 {
                [
                    wall_vertex(mesh, 10.5, 0.0, 42.3),
                    wall_vertex(mesh, 33.4, 0.0, 42.3),
                    wall_vertex(mesh, 33.4, 0.05, 42.3),
                    wall_vertex(mesh, 10.5, 3.0, 42.3),
                ]
            } else {
                [
                    wall_vertex(mesh, 33.4, 0.0, 42.3),
                    wall_vertex(mesh, 10.5, 0.0, 42.3),
                    wall_vertex(mesh, 10.5, 3.0, 42.3),
                    wall_vertex(mesh, 33.4, 0.05, 42.3),
                ]
            };
            mesh.add_quad(corners);
        }
    }
    mesh.solid(0.0, 0.0, 95.4, 71.0);
    mesh.block(0.0, 3.0, 0.0, 81.6, 0.35, 57.4, 2.0, [176.0, 170.0, 160.0])
        .block(0.0, 3.35, 0.0, 68.6, 11.0, 44.4, 2.0, EXCHANGE_WALL)
        .block(0.0, 3.35, 0.0, 69.2, 1.1, 45.0, 2.0, [166.0, 158.0, 144.0])
        .block(0.0, 13.3, 0.0, 69.0, 1.05, 44.8, 15.0, LIMESTONE_TRIM);
    mesh.block(0.0, 14.35, 0.0, 80.4, 0.62, 56.2, 15.0, LIMESTONE_TRIM)
        .block(0.0, 14.97, 0.0, 80.6, 0.72, 56.4, 15.0, LIMESTONE_TRIM)
        .block(0.0, 15.69, 0.0, 80.9, 0.16, 56.7, 15.0, LIMESTONE_TRIM)
        .block(0.0, 15.85, 0.0, 79.8, 1.35, 55.6, 15.0, [214.0, 206.0, 188.0])
        .block(0.0, 17.2, 0.0, 81.4, 0.2, 57.2, 15.0, LIMESTONE_TRIM)
        .block(0.0, 17.4, 0.0, 83.2, 0.42, 59.0, 15.0, LIMESTONE_TRIM)
        .block(0.0, 17.82, 0.0, 83.6, 0.2, 59.4, 15.0, LIMESTONE_TRIM)
        .block(0.0, 18.02, 0.0, 80.2, 0.9, 56.0, 15.0, LIMESTONE_TRIM);
    let row_z = [-27.1, -21.15, -15.1, -9.0, -3.1, 2.9, 8.95, 14.95, 21.1, 27.1];
    let row_x = [-39.2, -33.4, -27.2, -21.2, -15.1, -9.1, -3.1, 2.9, 8.9, 14.95, 21.1, 27.1, 33.4, 39.2];
    let add_column = |mesh: &mut MeshBuilder, x: f64, z: f64| {
        mesh.block(x, 3.35, z, 2.6, 0.28, 2.6, 15.0, LIMESTONE_TRIM)
            .lathe(
                x,
                3.63,
                z,
                &[
                    [1.22, 0.0],
                    [1.26, 0.12],
                    [1.2, 0.24],
                    [1.06, 0.3],
                    [1.04, 0.4],
                    [1.04, 3.4],
                    [1.0, 4.6],
                    [0.86, 9.0],
                    [0.85, 9.2],
                    [0.92, 9.24],
                    [0.92, 9.34],
                    [0.87, 9.38],
                    [0.87, 9.62],
                    [0.94, 9.66],
                    [1.18, 10.0],
                    [1.24, 10.12],
                    [1.22, 10.22],
                ],
                15.0,
                LIMESTONE_TRIM,
                LatheOptions::segments(20),
            )
            .block(x, 13.85, z, 2.6, 0.5, 2.6, 15.0, LIMESTONE_TRIM);
    };
    for x in row_x {
        for side in [1.0, -1.0] {
            add_column(mesh, x, side * 27.1);
        }
    }
    for &z in &row_z[1..row_z.len() - 1] {
        for side in [1.0, -1.0] {
            add_column(mesh, side * 39.2, z);
        }
    }
    for side in [1.0, -1.0] {
        for &x in &row_x[1..row_x.len() - 1] {
            mesh.block(x, 13.75, side * 24.2, 1.3, 0.62, 4.0, 15.0, LIMESTONE_TRIM);
        }
        for &z in &row_z[1..row_z.len() - 1] {
            mesh.block(side * 36.6, 13.75, z, 4.6, 0.62, 1.3, 15.0, LIMESTONE_TRIM);
        }
    }
    {
        let outer_roof = [[40.0, 28.0], [-40.0, 28.0], [-40.0, -28.0], [40.0, -28.0]];
        let inner_roof = [[34.2, 22.2], [-34.2, 22.2], [-34.2, -22.2], [34.2, -22.2]];
        for i in 0..4 {
            let next = (i + 1) % 4;
            let slope_normal = [
                ((outer_roof[i as usize][0] + outer_roof[next as usize][0]) / 2.0) * 0.1,
                6.0,
                ((outer_roof[i as usize][1] + outer_roof[next as usize][1]) / 2.0) * 0.1,
            ];
            let roof_vertex = |mesh: &mut MeshBuilder, spot: [f64; 2], y: f64, u: f64, v: f64| {
                mesh.add_vertex([spot[0], y, spot[1]], slope_normal, 3.0, EXCHANGE_ROOF, [u, v])
            };
            let corners = [
                roof_vertex(mesh, outer_roof[next as usize], 18.5, 0.0, 0.0),
                roof_vertex(mesh, outer_roof[i as usize], 18.5, 80.0, 0.0),
                roof_vertex(mesh, inner_roof[i as usize], 20.2, 74.0, 6.0),
                roof_vertex(mesh, inner_roof[next as usize], 20.2, 6.0, 6.0),
            ];
            mesh.add_quad(corners);
        }
    }
    mesh.block(0.0, 18.0, 0.0, 68.4, 7.2, 44.2, 2.0, EXCHANGE_WALL)
        .pediment(0.0, 25.2, 0.0, 45.4, 5.4, 68.4, 2.0, EXCHANGE_WALL, PI / 2.0)
        .block(0.0, 28.6, 0.0, 18.0, 2.4, 8.6, 18.0, [96.0, 110.0, 120.0])
        .pediment(0.0, 31.0, 0.0, 9.4, 1.6, 19.0, 15.0, EXCHANGE_ROOF, PI / 2.0);
    for face in 0..4 {
        let is_long_side = face % 2 == 1;
        let half_length = if is_long_side { 40.2 } else { 28.1 };
        let attic_distance = if is_long_side { 34.3 } else { 22.2 };
        let front_sign = if face > 1 { -1.0 } else { 1.0 };
        mesh.at(EXCHANGE_X, EXCHANGE_Y, EXCHANGE_TURN + f64::from(face) * 90.0);
        let frieze_count = if is_long_side { 19 } else { 27 };
        let frieze_step = if is_long_side { 3.01 } else { 3.02 };
        for i in 0..frieze_count {
            let x = (f64::from(i) - (f64::from(frieze_count) - 1.0) / 2.0) * frieze_step;
            for offset in [-0.34, 0.0, 0.34] {
                add_wall_slab(mesh, WallSlab::new(x + offset, 15.85, 0.25, 1.27, half_length - 0.32, half_length + 0.02, LIMESTONE_TRIM));
            }
            add_wall_slab(mesh, WallSlab::new(x, 17.06, 1.06, 0.14, half_length - 0.32, half_length + 0.06, LIMESTONE_TRIM));
            add_wall_slab(
                mesh,
                WallSlab::new(x, 15.52, 1.0, 0.17, half_length + 0.2, half_length + 0.33, LIMESTONE_TRIM)
                    .showing(SlabFaces::SIDES | SlabFaces::BOTTOM),
            );
            add_wall_slab(
                mesh,
                WallSlab::new(x, 17.24, 1.05, 0.17, half_length + 0.4, half_length + 1.25, LIMESTONE_TRIM)
                    .showing(SlabFaces::SIDES | SlabFaces::BOTTOM),
            );
        }
        let add_window_bay = |mesh: &mut MeshBuilder, x: f64| {
            for [y, height] in [[4.75, 4.0], [10.3, 2.3]] {
                for side in [1.0, -1.0] {
                    add_wall_slab(
                        mesh,
                        WallSlab::new(
                            x + side * 1.32,
                            y - 0.1,
                            0.42,
                            height + 0.2,
                            attic_distance - 0.1,
                            attic_distance + 0.24,
                            LIMESTONE_TRIM,
                        ),
                    );
                }
                add_wall_slab(mesh, WallSlab::new(x, y + height, 3.06, 0.42, attic_distance - 0.1, attic_distance + 0.26, LIMESTONE_TRIM));
                add_wall_slab(mesh, WallSlab::new(x, y - 0.4, 3.3, 0.32, attic_distance - 0.1, attic_distance + 0.4, LIMESTONE_TRIM));
                add_flat_polygon(
                    mesh,
                    Polygon::new(&arch_outline(x, y, 2.3, height, 0.0, 6), attic_distance + 0.05, EXCHANGE_GLASS)
                        .of(18.0)
                        .tiled([2.0, if height > 3.0 { 4.0 } else { 2.0 }]),
                );
            }
            add_wall_slab(mesh, WallSlab::new(x, 9.35, 3.6, 0.26, attic_distance - 0.1, attic_distance + 0.62, LIMESTONE_TRIM));
        };
        if is_long_side {
            for x in [-18.0, -12.0, -6.0, 6.0, 12.0, 18.0] {
                add_window_bay(mesh, x);
            }
            add_carved_door(mesh, 0.0, 3.35, 3.3, 6.4, attic_distance, 4, LIMESTONE_TRIM);
        } else {
            for i in 0..11 {
                add_window_bay(mesh, (f64::from(i) - 5.0) * 6.02);
            }
        }
        if !(is_long_side) {
            for i in 0..9 {
                add_thermal_window(mesh, (f64::from(i) - 4.0) * 7.0, 20.5, 22.1, 1.9, 9, 2.5, 2.75, 0.34);
            }
            add_wall_slab(mesh, WallSlab::new(0.0, 24.55, 69.0, 0.3, 22.0, 22.5, LIMESTONE_TRIM));
            add_wall_slab(mesh, WallSlab::new(0.0, 24.85, 69.4, 0.45, 22.0, 22.85, LIMESTONE_TRIM));
            continue;
        }
        add_thermal_window(mesh, 0.0, 18.7, 34.2, 6.3, 17, 8.75, 9.5, 0.62);
        for side in [1.0, -1.0] {
            for [beam_depth, beam_height, drop] in [[35.12, 0.42, 0.0], [34.8, 0.4, 0.42], [34.5, 0.3, 0.82]] {
                let mut rake =
                    [[23.1, 25.33 - drop - beam_height], [23.1, 25.33 - drop], [0.0, 30.72 - drop], [0.0, 30.72 - drop - beam_height]]
                        .map(|[x, y]| [x * side, y]);
                if side < 0.0 {
                    rake.reverse();
                }
                add_extruded_outline(mesh, &rake, 34.2, beam_depth, LIMESTONE_TRIM, 15.0);
            }
        }
        for side in [1.0, -1.0] {
            add_wall_slab(mesh, WallSlab::new(side * 21.2, 24.2, 2.8, 0.3, 34.2, 34.6, LIMESTONE_TRIM));
            add_wall_slab(mesh, WallSlab::new(side * 21.3, 24.5, 3.2, 0.42, 34.2, 34.95, LIMESTONE_TRIM));
            for i in 0..5 {
                add_wall_slab(
                    mesh,
                    WallSlab::new(
                        side * (if i & 1 == 1 { 21.45 } else { 21.1 }),
                        18.95 + f64::from(i) * 1.05,
                        if i & 1 == 1 { 1.5 } else { 2.2 },
                        0.96,
                        34.2,
                        34.42,
                        LIMESTONE_TRIM,
                    ),
                );
            }
        }
        mesh.block(0.0, 18.0, 37.3, 15.0, 1.7, 4.4, 2.0, [255.0, 248.0, 230.0]).block(
            0.0,
            19.7,
            37.3,
            15.5,
            0.3,
            4.9,
            15.0,
            LIMESTONE_TRIM,
        );
        const GROUP_Y: f64 = 20.0;
        const GROUP_Z: f64 = 37.5;
        const MATERIAL: f64 = 15.0;
        add_statue(
            mesh,
            [0.0, GROUP_Y + (if front_sign > 0.0 { 0.72 } else { 1.05 }), GROUP_Z - 0.4],
            2.75,
            PI / 2.0,
            MATERIAL,
            SCULPTURE_STONE,
            FigureOptions {
                right_arm: ArmPose::Up,
                has_beard: front_sign > 0.0,
                has_wreath: true,
                has_loincloth: true,
                has_cloak: true,
                is_low_detail: Some(false),
                ..FigureOptions::default()
            },
        );
        if front_sign > 0.0 {
            mesh.lathe(
                0.0,
                GROUP_Y,
                GROUP_Z - 0.2,
                &[[0.5, 0.0], [1.25, 0.25], [1.75, 0.8], [1.95, 1.45], [1.8, 1.45], [1.5, 0.85], [0.01, 0.7]],
                MATERIAL,
                SCULPTURE_STONE,
                LatheOptions { scale_z: 0.62, ..LatheOptions::segments(18) },
            );
            mesh.block(0.0, GROUP_Y, GROUP_Z - 0.9, 1.6, 0.75, 1.0, MATERIAL, SCULPTURE_STONE);
            let mast_top = [-0.93, GROUP_Y + 6.35, GROUP_Z + 0.02];
            mesh.bar([-0.93, GROUP_Y + 0.6, GROUP_Z + 0.5], mast_top, 0.075, MATERIAL, SCULPTURE_STONE);
            mesh.bar(
                [mast_top[0] - 0.42, mast_top[1], mast_top[2]],
                [mast_top[0] + 0.42, mast_top[1], mast_top[2]],
                0.07,
                MATERIAL,
                SCULPTURE_STONE,
            );
            for prong in [-0.42, 0.0, 0.42] {
                mesh.tapered_bar(
                    [mast_top[0] + prong, mast_top[1], mast_top[2]],
                    [mast_top[0] + prong, mast_top[1] + 0.85, mast_top[2]],
                    [0.07, 0.02],
                    MATERIAL,
                    SCULPTURE_STONE,
                );
            }
            for side in [1.0, -1.0] {
                mesh.placed(side * 2.7, GROUP_Z + 0.1, PI / 2.0 - side * 0.5, |mesh| {
                    add_horse(
                        mesh,
                        [-0.2, GROUP_Y - 0.25, 0.0],
                        1.45,
                        MATERIAL,
                        SCULPTURE_STONE,
                        HorseOptions { rear_angle: 0.42, is_low_detail: Some(false), ..HorseOptions::default() },
                    );
                });
            }
        } else {
            mesh.block(0.0, GROUP_Y, GROUP_Z - 0.4, 2.6, 1.05, 2.2, MATERIAL, SCULPTURE_STONE);
            mesh.bar([1.9, GROUP_Y + 0.2, GROUP_Z + 0.6], [1.2, GROUP_Y + 3.6, GROUP_Z - 0.1], 0.13, MATERIAL, SCULPTURE_STONE)
                .tube(
                    &[
                        [0.9, GROUP_Y + 0.95, GROUP_Z + 1.0, 0.05],
                        [1.3, GROUP_Y + 0.45, GROUP_Z + 0.9, 0.16],
                        [1.95, GROUP_Y + 0.25, GROUP_Z + 0.7, 0.2],
                        [2.6, GROUP_Y + 0.55, GROUP_Z + 0.5, 0.16],
                        [2.95, GROUP_Y + 1.1, GROUP_Z + 0.4, 0.05],
                    ],
                    MATERIAL,
                    SCULPTURE_STONE,
                    TubeOptions { segments: Some(7), ..TubeOptions::default() },
                )
                .lathe(
                    -2.1,
                    GROUP_Y,
                    GROUP_Z + 0.5,
                    &[[0.5, 0.0], [0.62, 0.5], [0.5, 1.0], [0.0, 1.0]],
                    MATERIAL,
                    SCULPTURE_STONE,
                    LatheOptions::segments(12),
                );
            for side in [1.0, -1.0] {
                add_roof_figure(
                    mesh,
                    [side * 2.9, GROUP_Y, GROUP_Z - 0.7],
                    2.2,
                    MATERIAL,
                    SCULPTURE_STONE,
                    RoofFigure { variant: if side > 0.0 { 1 } else { 2 }, is_low_detail: Some(false), ..RoofFigure::default() },
                );
            }
        }
        for side in [1.0, -1.0] {
            mesh.block(side * 5.6, GROUP_Y, GROUP_Z - 0.3, 2.5, 0.95, 2.0, 37.0, SCULPTURE_STONE);
            add_statue(
                mesh,
                [side * 5.5, GROUP_Y + 1.05, GROUP_Z - 0.2],
                2.0,
                PI / 2.0 - side * 0.75,
                MATERIAL,
                SCULPTURE_STONE,
                FigureOptions {
                    is_seated: true,
                    has_beard: side < 0.0,
                    has_robe: side > 0.0,
                    has_cloak: true,
                    right_arm: if side > 0.0 { ArmPose::Down } else { ArmPose::Up },
                    has_loincloth: true,
                    is_low_detail: Some(false),
                    ..FigureOptions::default()
                },
            );
            mesh.placed(side * 6.7, GROUP_Z + 0.5, 0.0, |mesh| {
                mesh.lathe(
                    0.0,
                    GROUP_Y,
                    0.0,
                    &[[0.2, 0.0], [0.42, 0.35], [0.36, 0.75], [0.16, 0.9], [0.26, 1.05]],
                    MATERIAL,
                    SCULPTURE_STONE,
                    LatheOptions::segments(10),
                );
            });
        }
    }
    use_exchange_frame(mesh);
}
