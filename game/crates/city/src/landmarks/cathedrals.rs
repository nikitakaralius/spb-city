//! Смольный, Троицкий и другие соборы центра.

use crate::landmarks::facade_kit::{
    ColumnStyle, FacadeBelt, FacadeSpec, FloorRow, WindowBay, WindowOrnament, WindowStyle, add_balustrade, add_column, add_pediment,
    add_roof_statue, add_urn, add_window, arch_outline, build_facade,
};
use crate::landmarks::octagon;
use shared::geometry::{
    LatheOptions, LatheUv, Medallion, MeshBuilder, OnionOptions, Polygon, Rgb, SlabFaces, WallSlab, add_flat_polygon, add_medallion,
    add_wall_slab,
};
use shared::js::{atan2, cos, round, sin};
use shared::math::length2;
use std::f64::consts::PI;

const MARBLE_WHITE: Rgb = [222.0, 220.0, 210.0];
const DOME_GOLD: Rgb = [255.0, 190.0, 70.0];
const PORCH_GRANITE: Rgb = [150.0, 132.0, 122.0];
const CATHEDRAL_WINDOW: Rgb = [44.0, 50.0, 58.0];
const GILDED_OCHRE: Rgb = [202.0, 146.0, 46.0];
fn to_world_points(origin_x: f64, origin_y: f64, degrees: f64, points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points
        .iter()
        .map(|[x, y]| {
            [
                origin_x + x * cos(degrees * (PI / 180.0)) - y * sin(degrees * (PI / 180.0)),
                origin_y + x * sin(degrees * (PI / 180.0)) + y * cos(degrees * (PI / 180.0)),
            ]
        })
        .collect()
}

fn add_column_tiers(mesh: &mut MeshBuilder, x: f64, z: f64, radius: f64, tiers: &[[f64; 3]]) {
    for &[y, column_height, cornice_height] in tiers {
        add_wall_slab(
            mesh,
            WallSlab::new(x, y - 1.2, radius * 2.9, 1.2, z - radius, z + radius * 1.4, MARBLE_WHITE)
                .showing(SlabFaces::SIDES | SlabFaces::TOP),
        );
        add_column(mesh, x, y, z, radius, column_height, ColumnStyle::plain(MARBLE_WHITE, 6));
        add_wall_slab(
            mesh,
            WallSlab::new(x, y + column_height, radius * 2.9, cornice_height, z - radius * 1.2, z + radius * 1.5, MARBLE_WHITE)
                .showing(SlabFaces::SIDES | SlabFaces::BOTTOM),
        );
        add_wall_slab(
            mesh,
            WallSlab::new(
                x,
                y + column_height + cornice_height * 0.65,
                radius * 3.6,
                cornice_height * 0.35,
                z - radius * 1.2,
                z + radius * 2.0,
                MARBLE_WHITE,
            ),
        );
    }
}

fn add_lantern_drum(mesh: &mut MeshBuilder, x: f64, y: f64, z: f64, radius: f64, color: Rgb, window_count: u32) {
    mesh.lathe(
        x,
        y,
        z,
        &[
            [radius * 1.15, 0.0],
            [radius * 1.15, radius * 0.2],
            [radius, radius * 0.3],
            [radius, radius * 2.0],
            [radius * 1.25, radius * 2.15],
            [radius * 1.2, radius * 2.35],
        ],
        15.0,
        color,
        LatheOptions::segments(12),
    );
    for i in 0..window_count {
        mesh.lathe(
            x,
            y + radius * 0.55,
            z,
            &[[radius * 1.03, 0.0], [radius * 1.03, radius * 1.15]],
            18.0,
            CATHEDRAL_WINDOW,
            LatheOptions {
                start_angle: (f64::from(i) * 6.2832) / f64::from(window_count) - 0.18,
                arc: Some(0.36),
                ..LatheOptions::segments(1)
            },
        );
    }
}

/// Смольный собор: голубые стены, белые колонны, пять глав.
pub fn add_smolny_cathedral(mesh: &mut MeshBuilder) {
    const FACADE_BLUE: Rgb = [122.0, 172.0, 200.0];
    const DOME_SILVER: Rgb = [196.0, 202.0, 204.0];
    let local_plan = [
        [30.0, 0.0],
        [30.0, 15.0],
        [22.0, 15.0],
        [22.0, 22.0],
        [15.0, 22.0],
        [15.0, 28.0],
        [-15.0, 28.0],
        [-15.0, 22.0],
        [-22.0, 22.0],
        [-22.0, 15.0],
        [-30.0, 15.0],
        [-30.0, -15.0],
        [-22.0, -15.0],
        [-22.0, -22.0],
        [-15.0, -22.0],
        [-15.0, -28.0],
        [15.0, -28.0],
        [15.0, -22.0],
        [22.0, -22.0],
        [22.0, -15.0],
        [30.0, -15.0],
        [30.0, 0.0],
    ];
    let world_plan = to_world_points(4438.3, 1097.9, -1.7, &local_plan);
    mesh.at(4438.3, 1097.9, -1.7);
    for [block_width, block_depth] in [[60.0, 30.0], [44.0, 44.0], [30.0, 56.0]] {
        mesh.block(0.0, 0.0, 0.0, block_width, 33.0, block_depth, 15.0, FACADE_BLUE);
        mesh.block(0.0, 33.0, 0.0, block_width, 0.15, block_depth, 3.0, [150.0, 156.0, 158.0]);
        mesh.solid(0.0, 0.0, block_width, block_depth);
    }
    build_facade(
        mesh,
        &world_plan,
        &FacadeSpec {
            wall_height: 33.0,
            depth: 0.4,
            wall_color: FACADE_BLUE,
            bay_width: 4.6,
            start_margin: 5.6,
            end_margin: 5.6,
            trim: MARBLE_WHITE,
            panes: Some([3.0, 6.0]),
            plinth: Some((1.6, [166.0, 150.0, 140.0])),
            floor_rows: &[
                FloorRow::new(4.6, 2.2, 7.6).arched(1.1).under(WindowOrnament::Shelf),
                FloorRow::new(21.0, 2.0, 6.0).arched(1.0).under(WindowOrnament::RoundPediment),
            ],
            belts: &[
                FacadeBelt::new(1.6, 0.5, 0.2),
                FacadeBelt::new(15.6, 1.0, 0.2),
                FacadeBelt::new(16.6, 0.5, 0.8),
                FacadeBelt::new(17.1, 0.6, 1.2),
                FacadeBelt::new(29.6, 1.3, 0.2),
                FacadeBelt::new(30.9, 0.6, 0.9),
                FacadeBelt::new(31.5, 0.6, 1.4),
                FacadeBelt::new(32.1, 1.4, 0.3),
            ],
            skip: Some(&|bay: WindowBay| bay.count == 6),
            ..FacadeSpec::default()
        },
    );
    for i in 1..(local_plan.len() - 2) {
        let from = world_plan[i];
        let to = world_plan[i + 1];
        let wall_length = length2(to[0] - from[0], to[1] - from[1]);
        mesh.at((from[0] + to[0]) / 2.0, (from[1] + to[1]) / 2.0, atan2(to[1] - from[1], to[0] - from[0]) / (PI / 180.0));
        let column_tiers = [[3.0, 12.6, 2.1], [19.4, 10.2, 2.5]];
        let column_offsets = if wall_length > 20.0 { &[14.3, 12.6, 7.0, 5.4][..] } else { &[wall_length / 2.0 - 0.7] };
        for &offset in column_offsets {
            for side in [1.0, -1.0] {
                add_column_tiers(mesh, side * offset, 1.1, 0.56, &column_tiers);
            }
        }
        add_balustrade(mesh, -wall_length / 2.0, wall_length / 2.0, 33.5, 0.4, MARBLE_WHITE, 1.3, 0.7);
        let post_offsets = if wall_length > 20.0 { &[13.4, 6.4][..] } else { &[wall_length / 2.0 - 0.7] };
        for &offset in post_offsets {
            for side in [1.0, -1.0] {
                mesh.block(side * offset, 33.5, 0.6, 1.3, 1.6, 1.3, 15.0, MARBLE_WHITE);
            }
        }
    }
    for i in 0..4 {
        let arm_depth = if i & 1 == 1 { 30.0 } else { 28.0 };
        mesh.at(4438.3, 1097.9, -1.7 + f64::from(i) * 90.0);
        if i == 1 {
            for side in [1.0, -1.0] {
                for offset in [14.3, 12.6, 7.0, 5.4] {
                    add_column_tiers(mesh, side * offset, arm_depth + 1.1, 0.56, &[[3.0, 12.6, 2.1], [19.4, 10.2, 2.5]]);
                }
            }
        }
        let face_z = arm_depth + 0.4;
        if i != 1 {
            for side in [1.0, -1.0] {
                add_window(
                    mesh,
                    side * 9.8,
                    4.6,
                    2.2,
                    7.6,
                    face_z,
                    WindowStyle { arch_rise: 1.1, panes: [3.0, 6.0], has_sill: true, ..WindowStyle::default() },
                );
                add_window(
                    mesh,
                    side * 9.8,
                    21.0,
                    2.0,
                    6.0,
                    face_z,
                    WindowStyle { arch_rise: 1.0, panes: [3.0, 6.0], has_sill: true, ..WindowStyle::default() },
                );
                add_wall_slab(mesh, WallSlab::new(side * 9.8, 12.6, 3.2, 0.3, face_z, face_z + 0.4, MARBLE_WHITE));
                add_wall_slab(mesh, WallSlab::new(side * 9.8, 27.3, 3.0, 0.22, face_z, face_z + 0.32, MARBLE_WHITE));
                add_pediment(mesh, side * 9.8, 27.5, 3.1, 0.7, face_z, face_z + 0.3, MARBLE_WHITE, true);
            }
        }
        if i == 3 {
            mesh.block(0.0, 0.0, face_z + 1.2, 9.0, 1.6, 4.0, 2.0, PORCH_GRANITE);
            add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 1.6, 4.6, 10.0, 2.3, 8), face_z + 0.5, MARBLE_WHITE));
            add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 1.6, 3.6, 9.3, 1.8, 8), face_z + 0.55, [92.0, 62.0, 34.0]));
            add_wall_slab(mesh, WallSlab::new(0.0, 1.6, 0.14, 7.5, face_z, face_z + 0.62, GILDED_OCHRE));
            add_medallion(mesh, [0.0, 12.6, face_z + 0.5], [1.4, 0.9], Medallion::Oval(MARBLE_WHITE), 0.4, 10);
        } else {
            add_window(
                mesh,
                0.0,
                4.4,
                3.2,
                8.8,
                face_z,
                WindowStyle {
                    arch_rise: 1.6,
                    panes: [4.0, 7.0],
                    frame_color: MARBLE_WHITE,
                    has_sill: true,
                    segments: 7,
                    ..WindowStyle::default()
                },
            );
        }
        add_pediment(mesh, 0.0, 18.1, 12.6, 3.2, face_z, face_z + 2.5, MARBLE_WHITE, true);
        add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 18.5, 9.6, 2.2, 2.2, 7), face_z + 2.54, FACADE_BLUE));
        add_medallion(mesh, [0.0, 19.4, face_z + 2.55], [1.3, 0.8], Medallion::Oval(MARBLE_WHITE), 0.3, 10);
        add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 22.9, 5.4, 5.4, 2.7, 10)[2..], face_z + 0.1, MARBLE_WHITE));
        {
            let mut outer_oval = Vec::new();
            let mut inner_oval = Vec::new();
            for i in 0..16 {
                let angle = (f64::from(i) / 16.0) * 6.2832;
                outer_oval.push([cos(angle) * 2.7, 25.6 + sin(angle) * 2.9]);
                inner_oval.push([cos(angle) * 2.0, 25.6 + sin(angle) * 2.2]);
            }
            add_flat_polygon(mesh, Polygon::new(&outer_oval, face_z + 0.14, MARBLE_WHITE));
            add_flat_polygon(mesh, Polygon::new(&inner_oval, face_z + 0.18, CATHEDRAL_WINDOW).of(18.0).tiled([5.0, 5.0]));
        }
        add_pediment(mesh, 0.0, 33.5, 15.4, 4.6, face_z - 3.0, face_z + 2.4, MARBLE_WHITE, true);
        add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 34.0, 12.0, 3.4, 3.4, 7), face_z + 2.44, FACADE_BLUE));
        add_medallion(mesh, [0.0, 35.4, face_z + 2.45], [1.8, 1.1], Medallion::Oval(MARBLE_WHITE), 0.3, 10);
        add_medallion(mesh, [0.0, 36.0, face_z + 2.6], [0.7, 0.6], Medallion::Oval(GILDED_OCHRE), 0.2, 10);
    }
    mesh.at(4438.3, 1097.9, -1.7);
    mesh.lathe(
        0.0,
        33.0,
        0.0,
        &[[13.0, 0.0], [13.0, 1.6], [11.6, 1.8], [11.6, 14.4], [12.6, 14.8], [12.9, 15.8], [12.0, 16.0], [12.0, 17.0]],
        15.0,
        MARBLE_WHITE,
        LatheOptions::segments(32),
    );
    mesh.lathe(0.0, 36.0, 0.0, &[[11.68, 0.0], [11.68, 10.0]], 15.0, FACADE_BLUE, LatheOptions::segments(32));
    for i in 0..8 {
        mesh.at(4438.3, 1097.9, -1.7 + 22.5 + f64::from(i) * 45.0);
        add_window(
            mesh,
            0.0,
            37.0,
            2.6,
            7.4,
            11.6,
            WindowStyle {
                arch_rise: 1.3,
                panes: [3.0, 6.0],
                frame_color: MARBLE_WHITE,
                frame_width: 0.45,
                depth: 0.2,
                segments: 6,
                ..WindowStyle::default()
            },
        );
        add_pediment(mesh, 0.0, 45.0, 4.4, 1.3, 11.2, 12.6, MARBLE_WHITE, true);
        for side in [1.0, -1.0] {
            add_column(mesh, side * 3.0, 36.0, 11.6, 0.5, 11.0, ColumnStyle::plain(MARBLE_WHITE, 6));
        }
        add_window(
            mesh,
            0.0,
            51.4,
            2.2,
            5.0,
            11.4,
            WindowStyle {
                arch_rise: 1.1,
                panes: [3.0, 5.0],
                frame_color: MARBLE_WHITE,
                frame_width: 0.4,
                depth: 0.5,
                segments: 6,
                ..WindowStyle::default()
            },
        );
        add_pediment(mesh, 0.0, 56.8, 3.6, 1.4, 9.8, 12.3, MARBLE_WHITE, true);
        let rib_reach = |angle: f64| cos(angle) * 12.05;
        for i2 in 0..5 {
            let angle = f64::from(i2) * 0.24;
            let next_angle = angle + 0.24;
            mesh.at(4438.3, 1097.9, -1.7 + f64::from(i) * 45.0);
            mesh.bar(
                [0.0, 50.0 + sin(angle) * 20.0, rib_reach(angle)],
                [0.0, 50.0 + sin(next_angle) * 20.0, rib_reach(next_angle)],
                0.2,
                15.0,
                MARBLE_WHITE,
            );
        }
    }
    mesh.at(4438.3, 1097.9, -1.7);
    {
        let mut dome_profile = Vec::new();
        for i in 0..=10 {
            let angle = (f64::from(i) / 10.0) * 1.24;
            dome_profile.push([cos(angle) * 12.0, sin(angle) * 20.0]);
        }
        mesh.lathe(0.0, 50.0, 0.0, &dome_profile, 15.0, DOME_SILVER, LatheOptions::segments(32));
    }
    add_lantern_drum(mesh, 0.0, 68.6, 0.0, 3.0, MARBLE_WHITE, 8);
    for i in 0..8 {
        mesh.column(cos(f64::from(i) * 0.7854) * 3.3, 69.4, sin(f64::from(i) * 0.7854) * 3.3, 0.28, 5.6, 15.0, MARBLE_WHITE);
    }
    mesh.lathe(0.0, 75.6, 0.0, &[[3.4, 0.0], [3.0, 0.6], [2.4, 1.0]], 15.0, MARBLE_WHITE, LatheOptions::segments(16))
        .onion(0.0, 76.4, 0.0, 3.3, 9.6, 15.0, DOME_SILVER, OnionOptions { lathe: LatheOptions::segments(20), without_cross: true })
        .lathe(0.0, 82.6, 0.0, &[[0.6, 0.0], [0.75, 0.4], [0.5, 2.4]], 11.0, DOME_GOLD, LatheOptions::segments(10))
        .ball(0.0, 86.0, 0.0, [1.15, 1.15, 1.15], 11.0, DOME_GOLD, 12)
        .cross(0.0, 87.0, 0.0, 2.8);
    for i in 0..8 {
        mesh.ball(cos(f64::from(i) * 0.7854) * 3.35, 79.0, sin(f64::from(i) * 0.7854) * 3.35, [0.3, 0.9, 0.3], 11.0, DOME_GOLD, 6);
    }
    for side_x in [1.0, -1.0] {
        for side_z in [1.0, -1.0] {
            let tower_spot = to_world_points(4438.3, 1097.9, -1.7, &[[side_x * 14.0, side_z * 14.0]])[0];
            mesh.at(tower_spot[0], tower_spot[1], -1.7);
            mesh.block(0.0, 33.0, 0.0, 9.6, 15.4, 9.6, 15.0, MARBLE_WHITE).block(0.0, 48.6, 0.0, 8.2, 13.0, 8.2, 15.0, MARBLE_WHITE);
            for i in 0..4 {
                mesh.at(tower_spot[0], tower_spot[1], -1.7 + f64::from(i) * 90.0);
                for [base_y, column_height, face_distance, half_span] in [[34.6, 11.4, 4.8, 3.7], [50.0, 9.4, 4.1, 3.2]] {
                    add_window(
                        mesh,
                        0.0,
                        base_y + 1.4,
                        2.2,
                        column_height - 3.6,
                        face_distance,
                        WindowStyle {
                            arch_rise: 1.1,
                            panes: [3.0, 5.0],
                            frame_color: MARBLE_WHITE,
                            frame_width: 0.4,
                            depth: 0.12,
                            segments: 6,
                            ..WindowStyle::default()
                        },
                    );
                    for side in [1.0, -1.0] {
                        add_column(
                            mesh,
                            side * half_span,
                            base_y,
                            face_distance + 0.5,
                            0.46,
                            column_height,
                            ColumnStyle::plain(MARBLE_WHITE, 6),
                        );
                        add_column(
                            mesh,
                            side * (half_span - 1.5),
                            base_y,
                            face_distance + 0.4,
                            0.4,
                            column_height,
                            ColumnStyle::plain(MARBLE_WHITE, 6),
                        );
                        add_flat_polygon(
                            mesh,
                            Polygon::new(
                                &[
                                    [side * (half_span - 0.72) - 0.3, base_y + 1.0],
                                    [side * (half_span - 0.72) + 0.3, base_y + 1.0],
                                    [side * (half_span - 0.72) + 0.3, base_y + column_height - 1.0],
                                    [side * (half_span - 0.72) - 0.3, base_y + column_height - 1.0],
                                ],
                                face_distance + 0.06,
                                FACADE_BLUE,
                            ),
                        );
                    }
                    add_wall_slab(
                        mesh,
                        WallSlab::new(
                            0.0,
                            base_y + column_height,
                            face_distance * 2.0 + 1.2,
                            1.0,
                            face_distance - 0.5,
                            face_distance + 1.0,
                            MARBLE_WHITE,
                        ),
                    );
                    add_wall_slab(
                        mesh,
                        WallSlab::new(
                            0.0,
                            base_y + column_height + 1.0,
                            face_distance * 2.0 + 2.2,
                            0.55,
                            face_distance - 0.5,
                            face_distance + 1.5,
                            MARBLE_WHITE,
                        ),
                    );
                    add_pediment(
                        mesh,
                        0.0,
                        base_y + column_height + 1.5,
                        4.6,
                        1.5,
                        face_distance - 0.6,
                        face_distance + 1.4,
                        MARBLE_WHITE,
                        true,
                    );
                }
            }
            mesh.at(tower_spot[0], tower_spot[1], -1.7);
            mesh.lathe(
                0.0,
                61.9,
                0.0,
                &[[5.0, 0.0], [3.6, 1.2], [2.2, 2.6], [1.5, 4.2], [1.7, 4.8]],
                15.0,
                DOME_SILVER,
                LatheOptions::segments(16),
            )
            .onion(0.0, 66.3, 0.0, 2.9, 8.6, 15.0, DOME_SILVER, OnionOptions { lathe: LatheOptions::segments(18), without_cross: true })
            .ball(0.0, 75.6, 0.0, [0.95, 0.95, 0.95], 11.0, DOME_GOLD, 10)
            .cross(0.0, 76.4, 0.0, 2.2);
            for i in 0..8 {
                mesh.ball(
                    cos(f64::from(i) * 0.7854) * 2.95,
                    68.6,
                    sin(f64::from(i) * 0.7854) * 2.95,
                    [0.24, 0.75, 0.24],
                    11.0,
                    DOME_GOLD,
                    6,
                );
            }
        }
    }
    mesh.at(4438.3, 1097.9, -1.7);
}

/// Троицкий собор: белый крест с синими звёздными куполами.
pub fn add_trinity_cathedral(mesh: &mut MeshBuilder) {
    const STUCCO_WHITE: Rgb = [226.0, 223.0, 212.0];
    const DOME_BLUE: Rgb = [52.0, 140.0, 178.0];
    const ROOF_PALE: Rgb = [176.0, 196.0, 206.0];
    const SHADED_STONE: Rgb = [206.0, 203.0, 192.0];
    mesh.at(-554.9, -2516.1, 45.7);
    let add_star_dome = |target: &mut MeshBuilder, x: f64, y: f64, z: f64, radius: f64| {
        let mut profile = Vec::new();
        for i in 0..=10 {
            let angle = (f64::from(i) / 10.0) * 1.42;
            profile.push([cos(angle) * radius, sin(angle) * radius * 1.02]);
        }
        target.lathe(
            x,
            y,
            z,
            &profile,
            20.0,
            DOME_BLUE,
            LatheOptions {
                uv: LatheUv::Turn { u_repeats: round(radius * 0.95), v_repeats: if radius > 9.0 { 3.0 } else { 2.0 } },
                ..LatheOptions::segments(32)
            },
        );
    };
    mesh.block(0.0, 0.0, 0.0, 70.0, 1.4, 24.4, 2.0, PORCH_GRANITE)
        .block(0.0, 0.0, 0.0, 24.4, 1.4, 70.0, 2.0, PORCH_GRANITE)
        .block(0.0, 1.4, 0.0, 68.0, 20.6, 23.0, 15.0, STUCCO_WHITE)
        .block(0.0, 1.4, 0.0, 23.0, 20.6, 68.0, 15.0, STUCCO_WHITE)
        .block(0.0, 22.0, 0.0, 34.0, 4.0, 34.0, 15.0, STUCCO_WHITE)
        .solid(0.0, 0.0, 80.0, 23.0)
        .solid(0.0, 0.0, 23.0, 80.0);
    for i in 0..4 {
        mesh.at(-554.9, -2516.1, 45.7 + f64::from(i) * 90.0);
        for side in [1.0, -1.0] {
            mesh.at(-554.9, -2516.1, 45.7 + f64::from(i) * 90.0 + (if side > 0.0 { 0.0 } else { 180.0 }));
            let wing_side = side;
            add_wall_slab(mesh, WallSlab::new(wing_side * 22.8, 17.6, 22.4, 1.9, 11.5, 11.62, SHADED_STONE));
            for i in 0..13 {
                add_medallion(
                    mesh,
                    [wing_side * (12.6 + f64::from(i) * 1.7), 18.5, 11.62],
                    [0.6, 0.72],
                    Medallion::Oval(STUCCO_WHITE),
                    0.24,
                    7,
                );
            }
            add_wall_slab(
                mesh,
                WallSlab::new(wing_side * 22.8, 19.5, 22.4, 2.5, 11.5, 11.8, STUCCO_WHITE).showing(SlabFaces::SIDES | SlabFaces::TOP),
            );
            add_wall_slab(mesh, WallSlab::new(wing_side * 22.8, 21.4, 22.6, 0.7, 11.5, 12.7, STUCCO_WHITE));
            add_wall_slab(mesh, WallSlab::new(wing_side * 22.8, 22.1, 22.6, 0.5, 11.5, 13.1, STUCCO_WHITE));
            for i in 0..22 {
                add_wall_slab(
                    mesh,
                    WallSlab::new(wing_side * (12.2 + f64::from(i) * 1.02), 21.0, 0.45, 0.45, 11.8, 12.4, STUCCO_WHITE)
                        .showing(SlabFaces::SIDES | SlabFaces::BOTTOM),
                );
            }
            add_window(
                mesh,
                wing_side * 20.0,
                4.6,
                2.7,
                8.6,
                11.5,
                WindowStyle {
                    arch_rise: 1.35,
                    panes: [3.0, 7.0],
                    frame_color: STUCCO_WHITE,
                    frame_width: 0.5,
                    depth: 0.2,
                    has_sill: true,
                    segments: 6,
                },
            );
            add_flat_polygon(mesh, Polygon::new(&arch_outline(wing_side * 28.4, 5.0, 2.0, 6.6, 1.0, 6), 11.56, SHADED_STONE));
            for column_x in [31.6, 33.4] {
                add_wall_slab(mesh, WallSlab::new(wing_side * column_x, 1.4, 1.4, 16.2, 11.5, 11.9, STUCCO_WHITE));
            }
        }
        mesh.at(-554.9, -2516.1, 45.7 + f64::from(i) * 90.0);
        mesh.block(0.0, 0.0, 37.6, 25.0, 1.4, 8.0, 2.0, PORCH_GRANITE);
        for i in 0..4 {
            mesh.block(0.0, 0.0, 42.0 + f64::from(i) * 0.5, 24.0, 1.4 - (f64::from(i) + 1.0) * 0.28, 1.0, 2.0, PORCH_GRANITE);
        }
        for i in 0..6 {
            let column_x = -10.4 + f64::from(i) * 4.16;
            mesh.lathe(
                column_x,
                1.4,
                39.6,
                &[[1.15, 0.0], [1.15, 0.4], [0.95, 0.6], [0.93, 5.0], [0.8, 14.0]],
                15.0,
                STUCCO_WHITE,
                LatheOptions::segments(14),
            )
            .lathe(
                column_x,
                15.4,
                39.6,
                &[[0.8, 0.0], [0.95, 0.8], [1.35, 2.0]],
                15.0,
                STUCCO_WHITE,
                LatheOptions::segments(10),
            );
            mesh.block(column_x, 17.2, 39.6, 2.5, 0.5, 2.5, 15.0, STUCCO_WHITE);
        }
        for side in [1.0, -1.0] {
            add_column(mesh, side * 10.4, 1.4, 34.2, 0.85, 16.2, ColumnStyle::plain(STUCCO_WHITE, 6));
        }
        add_wall_slab(mesh, WallSlab::new(0.0, 17.7, 23.4, 3.4, 34.0, 41.0, STUCCO_WHITE));
        add_wall_slab(mesh, WallSlab::new(0.0, 21.1, 25.0, 1.1, 33.0, 42.2, STUCCO_WHITE));
        add_pediment(mesh, 0.0, 22.2, 25.4, 4.6, 12.0, 42.2, STUCCO_WHITE, false);
        {
            let roof_vertex = |mesh: &mut MeshBuilder, x: f64, y: f64, z: f64, slope: f64| {
                mesh.add_vertex([x, y, z], [slope, 0.94, 0.0], 3.0, ROOF_PALE, [z, x])
            };
            for side in [1.0, -1.0] {
                let corners = [
                    roof_vertex(mesh, side * 13.0, 22.26, 42.4, side * 0.34),
                    roof_vertex(mesh, side * 13.0, 22.26, 11.0, side * 0.34),
                    roof_vertex(mesh, 0.0, 26.95, 11.0, side * 0.34),
                    roof_vertex(mesh, 0.0, 26.95, 42.4, side * 0.34),
                ];
                if side > 0.0 {
                    mesh.add_quad(corners);
                } else {
                    mesh.add_quad([corners[1], corners[0], corners[3], corners[2]]);
                }
            }
        }
        add_flat_polygon(mesh, Polygon::new(&[[-10.8, 22.8], [10.8, 22.8], [0.0, 26.4]], 42.24, SHADED_STONE));
        for i in 0..23 {
            add_wall_slab(
                mesh,
                WallSlab::new((f64::from(i) - 11.0) * 1.05, 20.7, 0.45, 0.45, 41.0, 41.7, STUCCO_WHITE)
                    .showing(SlabFaces::SIDES | SlabFaces::BOTTOM),
            );
        }
        add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 1.4, 3.4, 9.0, 1.7, 7), 34.06, [78.0, 58.0, 44.0]));
        for side in [1.0, -1.0] {
            add_flat_polygon(mesh, Polygon::new(&arch_outline(side * 6.2, 3.0, 2.0, 6.0, 1.0, 6), 34.06, SHADED_STONE));
            add_roof_statue(mesh, side * 6.2, 3.0, 34.5, 2.2, [120.0, 118.0, 108.0], 1);
        }
        {
            mesh.block(0.0, 22.0, 25.0, 15.0, 3.4, 15.0, 15.0, STUCCO_WHITE);
            mesh.lathe(
                0.0,
                25.4,
                25.0,
                &[[6.5, 0.0], [6.5, 0.8], [6.1, 1.0], [6.1, 8.2], [6.9, 8.9], [6.7, 9.8], [6.4, 10.0]],
                15.0,
                STUCCO_WHITE,
                LatheOptions::segments(28),
            );
            for i in 0..8 {
                mesh.lathe(
                    0.0,
                    27.2,
                    25.0,
                    &[[6.18, 0.0], [6.18, 5.0]],
                    18.0,
                    CATHEDRAL_WINDOW,
                    LatheOptions { start_angle: (f64::from(i) * PI) / 4.0 + 0.23, arc: Some(0.32), ..LatheOptions::segments(2) },
                )
                .lathe(
                    0.0,
                    32.2,
                    25.0,
                    &[[6.18, 0.0], [6.05, 1.0]],
                    18.0,
                    CATHEDRAL_WINDOW,
                    LatheOptions { start_angle: (f64::from(i) * PI) / 4.0 + 0.29, arc: Some(0.2), ..LatheOptions::segments(2) },
                );
            }
            for i in 0..16 {
                mesh.lathe(
                    0.0,
                    26.6,
                    25.0,
                    &[[6.4, 0.0], [6.4, 6.6]],
                    15.0,
                    STUCCO_WHITE,
                    LatheOptions { start_angle: (f64::from(i) * PI) / 8.0 - 0.045, arc: Some(0.09), ..LatheOptions::segments(1) },
                );
            }
            add_star_dome(mesh, 0.0, 35.4, 25.0, 6.3);
            add_lantern_drum(mesh, 0.0, 41.4, 25.0, 0.95, STUCCO_WHITE, 6);
            mesh.dome(0.0, 43.6, 25.0, 1.15, 1.5, 11.0, DOME_GOLD, LatheOptions::segments(14))
                .lathe(0.0, 45.0, 25.0, &[[0.35, 0.0], [0.12, 1.0]], 11.0, DOME_GOLD, LatheOptions::segments(8))
                .cross(0.0, 46.0, 25.0, 1.7);
            for side in [1.0, -1.0] {
                add_urn(mesh, side * 6.8, 25.4, 25.0 + 6.8, 1.2, [70.0, 72.0, 72.0]);
                add_urn(mesh, side * 2.4, 25.4, 32.0, 1.2, [70.0, 72.0, 72.0]);
            }
        }
    }
    mesh.at(-554.9, -2516.1, 45.7);
    mesh.lathe(
        0.0,
        26.0,
        0.0,
        &[
            [14.0, 0.0],
            [14.0, 2.6],
            [11.4, 2.8],
            [11.4, 19.0],
            [13.4, 19.6],
            [13.8, 20.6],
            [12.9, 20.9],
            [12.9, 23.4],
            [13.5, 23.8],
            [13.2, 24.2],
        ],
        15.0,
        STUCCO_WHITE,
        LatheOptions::segments(40),
    );
    for i in 0..24 {
        let angle = (f64::from(i) / 24.0) * PI * 2.0;
        mesh.lathe(
            cos(angle) * 12.6,
            28.7,
            sin(angle) * 12.6,
            &[[0.75, 0.0], [0.66, 0.6], [0.56, 13.2], [0.7, 14.2], [0.95, 15.9]],
            15.0,
            STUCCO_WHITE,
            LatheOptions::segments(9),
        );
        if i % 2 != 0 {
            mesh.lathe(
                0.0,
                31.4,
                0.0,
                &[[11.52, 0.0], [11.52, 9.0]],
                18.0,
                CATHEDRAL_WINDOW,
                LatheOptions { start_angle: angle + 0.05, arc: Some(0.16), ..LatheOptions::segments(2) },
            );
        }
    }
    add_star_dome(mesh, 0.0, 50.0, 0.0, 12.9);
    add_lantern_drum(mesh, 0.0, 62.5, 0.0, 2.1, MARBLE_WHITE, 8);
    mesh.dome(0.0, 67.2, 0.0, 2.5, 2.9, 11.0, DOME_GOLD, LatheOptions::segments(18))
        .lathe(0.0, 70.0, 0.0, &[[0.8, 0.0], [0.3, 1.6]], 11.0, DOME_GOLD, LatheOptions::segments(10))
        .cross(0.0, 71.6, 0.0, 3.6);
}

/// Никольский морской собор: голубые стены, колонны, пять золотых глав.
pub fn add_naval_cathedral(mesh: &mut MeshBuilder) {
    const FACADE_BLUE: Rgb = [136.0, 180.0, 204.0];
    const ROOF_GREEN: Rgb = [104.0, 138.0, 124.0];
    const IRON_BLACK: Rgb = [36.0, 38.0, 40.0];
    mesh.at(-875.5, -1843.2, 113.6);
    for [block_width, block_depth, block_height] in [[48.0, 26.0, 19.0], [26.0, 48.0, 19.0], [38.0, 38.0, 18.2]] {
        mesh.block(0.0, 0.0, 0.0, block_width, block_height, block_depth, 15.0, FACADE_BLUE)
            .block(0.0, 0.0, 0.0, block_width + 0.6, 1.0, block_depth + 0.6, 2.0, [164.0, 170.0, 172.0])
            .block(0.0, block_height, 0.0, block_width + 1.2, 0.35, block_depth + 1.2, 3.0, ROOF_GREEN)
            .solid(0.0, 0.0, block_width, block_depth);
    }
    let add_column2 = |mesh: &mut MeshBuilder, x: f64, face_z: f64| {
        add_wall_slab(mesh, WallSlab::new(x, 0.0, 1.5, 4.0, face_z - 0.6, face_z + 0.95, MARBLE_WHITE));
        add_flat_polygon(
            mesh,
            Polygon::new(&[[x - 0.45, 1.4], [x + 0.45, 1.4], [x + 0.45, 3.1], [x - 0.45, 3.1]], face_z + 0.98, FACADE_BLUE),
        );
        add_column(mesh, x, 4.0, face_z + 0.2, 0.5, 10.6, ColumnStyle::plain(MARBLE_WHITE, 8));
        add_wall_slab(
            mesh,
            WallSlab::new(x, 14.6, 1.4, 2.1, face_z - 0.6, face_z + 0.95, MARBLE_WHITE).showing(SlabFaces::SIDES | SlabFaces::BOTTOM),
        );
    };
    let add_entablature = |mesh: &mut MeshBuilder, width: f64, face_z: f64, x: f64| {
        add_wall_slab(mesh, WallSlab::new(x, 14.6, width, 0.4, face_z, face_z + 0.2, MARBLE_WHITE));
        add_wall_slab(mesh, WallSlab::new(x, 16.7, width + 0.6, 0.4, face_z, face_z + 0.7, MARBLE_WHITE));
        add_wall_slab(mesh, WallSlab::new(x, 17.1, width + 1.4, 0.45, face_z, face_z + 1.25, MARBLE_WHITE));
        add_wall_slab(mesh, WallSlab::new(x, 17.55, width, 1.3, face_z, face_z + 0.15, MARBLE_WHITE));
        add_wall_slab(mesh, WallSlab::new(x, 18.7, width + 1.2, 0.4, face_z, face_z + 0.7, MARBLE_WHITE));
    };
    for i in 0..4 {
        mesh.at(-875.5, -1843.2, 113.6 + f64::from(i) * 90.0);
        const FRONT_Z: f64 = 24.0;
        add_entablature(mesh, 26.0, FRONT_Z, 0.0);
        for side in [1.0, -1.0] {
            for offset in [12.2, 10.7, 5.7, 4.4, 3.1] {
                add_column2(mesh, side * offset, FRONT_Z);
            }
        }
        for x in [-8.2, 0.0, 8.2] {
            if x != 0.0 || i % 2 != 0 {
                add_window(
                    mesh,
                    x,
                    2.4,
                    1.9,
                    3.3,
                    FRONT_Z,
                    WindowStyle {
                        arch_rise: 0.4,
                        panes: [3.0, 5.0],
                        frame_color: MARBLE_WHITE,
                        frame_width: 0.4,
                        depth: 0.16,
                        has_sill: true,
                        ..WindowStyle::default()
                    },
                );
            } else {
                add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 0.0, 3.4, 6.6, 1.4, 6), FRONT_Z + 0.1, MARBLE_WHITE));
                add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 0.2, 2.4, 3.6, 0.0, 6), FRONT_Z + 0.16, [150.0, 96.0, 42.0]));
                add_flat_polygon(
                    mesh,
                    Polygon::new(&arch_outline(0.0, 4.1, 2.2, 1.9, 1.0, 5), FRONT_Z + 0.16, CATHEDRAL_WINDOW).of(18.0).tiled([3.0, 2.0]),
                );
            }
            add_window(
                mesh,
                x,
                7.4,
                1.9,
                4.9,
                FRONT_Z,
                WindowStyle {
                    arch_rise: 0.9,
                    panes: [4.0, 6.0],
                    frame_color: MARBLE_WHITE,
                    frame_width: 0.42,
                    depth: 0.18,
                    segments: 6,
                    ..WindowStyle::default()
                },
            );
            add_medallion(mesh, [x, 12.9, FRONT_Z + 0.2], [1.35, 0.6], Medallion::Oval(MARBLE_WHITE), 0.35, 8);
            mesh.block(x, 6.9, FRONT_Z + 0.75, 3.4, 0.2, 1.6, 17.0, IRON_BLACK);
            for i in 0..9 {
                mesh.block(x - 1.6 + f64::from(i) * 0.4, 7.1, FRONT_Z + 1.5, 0.05, 0.95, 0.05, 17.0, IRON_BLACK);
            }
            mesh.block(x, 8.05, FRONT_Z + 1.5, 3.4, 0.09, 0.09, 17.0, IRON_BLACK);
            for side in [1.0, -1.0] {
                mesh.block(x + side * 1.65, 7.1, FRONT_Z + 0.75, 0.05, 0.95, 1.5, 17.0, IRON_BLACK);
                mesh.bar([x + side * 1.4, 5.9, FRONT_Z], [x + side * 1.4, 6.9, FRONT_Z + 1.4], 0.08, 17.0, IRON_BLACK);
            }
            add_medallion(mesh, [x, 15.7, FRONT_Z + 0.1], [1.05, 1.0], Medallion::Oval(MARBLE_WHITE), 0.16, 12);
            add_medallion(mesh, [x, 15.7, FRONT_Z + 0.27], [0.68, 0.68], Medallion::Oval(CATHEDRAL_WINDOW), 0.03, 12);
        }
        add_pediment(mesh, 0.0, 19.1, 11.6, 3.4, FRONT_Z - 3.5, FRONT_Z + 1.7, MARBLE_WHITE, true);
        add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 19.4, 9.2, 2.5, 2.5, 8), FRONT_Z + 1.74, FACADE_BLUE));
        add_medallion(mesh, [0.0, 20.2, FRONT_Z + 1.75], [1.5, 1.0], Medallion::Oval(MARBLE_WHITE), 0.4, 9);
        if i % 2 == 0 {
            for i in 0..13 {
                let angle = ((f64::from(i) + 0.5) / 13.0) * PI;
                let ray_length = 2.9 + (f64::from(i & 1)) * 0.9;
                mesh.bar(
                    [cos(angle) * 1.6, 20.0 + sin(angle) * 1.2, FRONT_Z + 1.95],
                    [cos(angle) * ray_length, 20.0 + sin(angle) * ray_length * 0.95, FRONT_Z + 1.95],
                    0.09,
                    11.0,
                    DOME_GOLD,
                );
            }
        } else {
            for side in [1.0, -1.0] {
                add_medallion(mesh, [side * 2.6, 20.0, FRONT_Z + 1.75], [0.7, 0.5], Medallion::Oval(MARBLE_WHITE), 0.25, 8);
            }
        }
        for side in [1.0, -1.0] {
            mesh.at(-875.5, -1843.2, 113.6 + f64::from(i) * 90.0);
            add_entablature(mesh, 5.0, 13.0, side * 21.5);
            for offset in [23.2, 21.9] {
                add_column2(mesh, side * offset, 13.0);
            }
            add_window(
                mesh,
                side * 20.3,
                2.4,
                1.5,
                3.2,
                13.0,
                WindowStyle { arch_rise: 0.35, panes: [2.0, 5.0], has_sill: true, ..WindowStyle::default() },
            );
            add_window(
                mesh,
                side * 20.3,
                7.6,
                1.5,
                4.3,
                13.0,
                WindowStyle { arch_rise: 0.7, panes: [3.0, 6.0], has_sill: true, ..WindowStyle::default() },
            );
            add_medallion(mesh, [side * 20.3, 12.6, 13.1], [1.0, 0.5], Medallion::Oval(MARBLE_WHITE), 0.3, 8);
            add_entablature(mesh, 6.0, 19.0, side * 16.0);
            add_column2(mesh, side * 18.2, 19.0);
            add_column2(mesh, side * 16.9, 19.0);
            add_window(
                mesh,
                side * 14.8,
                2.4,
                1.4,
                3.2,
                19.0,
                WindowStyle { arch_rise: 0.35, panes: [2.0, 5.0], has_sill: true, ..WindowStyle::default() },
            );
            add_window(
                mesh,
                side * 14.8,
                7.6,
                1.4,
                4.3,
                19.0,
                WindowStyle { arch_rise: 0.7, panes: [3.0, 6.0], has_sill: true, ..WindowStyle::default() },
            );
        }
    }
    let facet_share = cos(PI / 8.0);
    for [drum_x, drum_z, radius, drum_height] in
        [[0.0, 0.0, 6.2, 11.5], [13.2, 13.2, 4.5, 12.5], [-13.2, 13.2, 4.5, 12.5], [13.2, -13.2, 4.5, 12.5], [-13.2, -13.2, 4.5, 12.5]]
    {
        mesh.at(-875.5, -1843.2, 113.6);
        let drum_spot = to_world_points(-875.5, -1843.2, 113.6, &[[drum_x, -drum_z]])[0];
        let face_distance = radius * facet_share;
        mesh.at(drum_spot[0], drum_spot[1], 113.6);
        if drum_x != 0.0 {
            mesh.block(0.0, 17.0, 0.0, 10.6, 3.2, 10.6, 15.0, FACADE_BLUE).block(0.0, 20.2, 0.0, 11.4, 0.5, 11.4, 15.0, MARBLE_WHITE);
        }
        let base_y = if drum_x != 0.0 { 20.7 } else { 19.0 };
        mesh.lathe(
            0.0,
            base_y,
            0.0,
            &[[radius * 1.12, 0.0], [radius * 1.12, 1.0], [radius, 1.1], [radius, drum_height]],
            15.0,
            FACADE_BLUE,
            octagon(),
        )
        .lathe(
            0.0,
            base_y + drum_height - 0.2,
            0.0,
            &[[radius, 0.0], [radius * 1.08, 0.1], [radius * 1.1, 0.8], [radius * 1.26, 1.0], [radius * 1.26, 1.5], [radius * 1.05, 1.9]],
            15.0,
            MARBLE_WHITE,
            octagon(),
        );
        for i in 0..8 {
            mesh.at(drum_spot[0], drum_spot[1], 113.6 + f64::from(i) * 45.0);
            add_window(
                mesh,
                0.0,
                base_y + 2.6,
                radius * 0.36,
                drum_height - 5.0,
                face_distance,
                WindowStyle {
                    arch_rise: radius * 0.18,
                    panes: [4.0, 7.0],
                    frame_color: MARBLE_WHITE,
                    frame_width: 0.34,
                    depth: 0.2,
                    segments: 6,
                    ..WindowStyle::default()
                },
            );
            add_medallion(
                mesh,
                [0.0, base_y + drum_height - 1.6, face_distance + 0.2],
                [radius * 0.24, 0.5],
                Medallion::Oval(MARBLE_WHITE),
                0.3,
                7,
            );
            mesh.at(drum_spot[0], drum_spot[1], 113.6 + f64::from(i) * 45.0 + 22.5);
            add_column(mesh, -0.42, base_y + 1.2, radius - 0.15, 0.3, drum_height - 1.6, ColumnStyle::plain(MARBLE_WHITE, 5));
            add_column(mesh, 0.42, base_y + 1.2, radius - 0.15, 0.3, drum_height - 1.6, ColumnStyle::plain(MARBLE_WHITE, 5));
        }
        mesh.at(drum_spot[0], drum_spot[1], 113.6);
        let dome_y = base_y + drum_height + 1.6;
        let dome_radius = radius * 1.06;
        mesh.lathe(
            0.0,
            dome_y,
            0.0,
            &[
                [dome_radius, 0.0],
                [dome_radius * 0.97, radius * 0.25],
                [dome_radius * 0.84, radius * 0.52],
                [dome_radius * 0.6, radius * 0.78],
                [radius * 0.36, radius * 0.92],
            ],
            11.0,
            DOME_GOLD,
            LatheOptions::segments(16),
        )
        .lathe(
            0.0,
            dome_y + radius * 0.88,
            0.0,
            &[
                [radius * 0.34, 0.0],
                [radius * 0.3, 0.2],
                [radius * 0.3, radius * 0.62],
                [radius * 0.42, radius * 0.72],
                [radius * 0.38, radius * 0.8],
            ],
            15.0,
            FACADE_BLUE,
            LatheOptions { flat: true, ..LatheOptions::segments(8) },
        );
        for i in 0..8 {
            mesh.lathe(
                0.0,
                dome_y + radius * 1.02,
                0.0,
                &[[radius * 0.31, 0.0], [radius * 0.31, radius * 0.4]],
                18.0,
                CATHEDRAL_WINDOW,
                LatheOptions { start_angle: f64::from(i) * 0.7854 - 0.22, arc: Some(0.44), ..LatheOptions::segments(1) },
            );
        }
        mesh.onion(
            0.0,
            dome_y + radius * 1.66,
            0.0,
            radius * 0.46,
            radius * 1.05,
            11.0,
            DOME_GOLD,
            OnionOptions { lathe: LatheOptions::segments(18), without_cross: false },
        );
    }
    mesh.at(-875.5, -1843.2, 113.6);
}
