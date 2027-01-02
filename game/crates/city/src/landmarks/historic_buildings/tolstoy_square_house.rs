use crate::landmarks::align_to_edge_with_offset;
use crate::landmarks::facade_kit::{WindowStyle, add_balustrade, add_pediment, add_window, arch_outline};
use shared::geometry::{LatheOptions, MeshBuilder, Polygon, Rgb, SlabFaces, WallSlab, add_flat_polygon, add_wall_slab};

use super::kit::{DARK_GLASS, add_round_panel, for_each_tower_face};

/// Дом с двумя башнями и аркой на площади Льва Толстого
pub fn add_tolstoy_square_house(mesh: &mut MeshBuilder) {
    let wall_color = [222.0, 208.0, 176.0];
    let stone_grey = [112.0, 106.0, 98.0];
    let left_end = [-231.6, 3009.0];
    let right_end = [-195.2, 3003.0];
    let height = 25.6;
    let add_tower_belt = |mesh: &mut MeshBuilder, radius: f64, y: f64, profile: &[[f64; 2]], color: Rgb| {
        mesh.lathe(
            0.0,
            y,
            0.0,
            &profile.iter().map(|&[out, rise]| [radius + out, rise]).collect::<Vec<_>>(),
            15.0,
            color,
            LatheOptions { flat: true, start_angle: 0.3, ..LatheOptions::segments(6) },
        );
    };
    let front_width = align_to_edge_with_offset(mesh, left_end, right_end, 1.6);
    mesh.block(0.0, 0.0, -4.0, front_width - 6.0, height, 8.0, 15.0, wall_color);
    add_wall_slab(mesh, WallSlab::new(0.0, 0.0, front_width - 6.0, 5.6, 0.0, 0.3, stone_grey).of(16.0));
    add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 0.0, 7.0, 7.0, 3.5, 12), 0.4, stone_grey));
    add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 0.0, 5.6, 6.0, 2.8, 12), 0.45, DARK_GLASS).of(18.0).tiled([5.0, 4.0]));
    let bay_width = (front_width - 9.0) / 5.0;
    for column in 0..5 {
        let x = (column as f64 - 2.0) * bay_width;
        if column != 2 {
            add_window(
                mesh,
                x,
                0.9,
                2.6,
                3.6,
                0.3,
                WindowStyle { arch_rise: 1.3, frame_color: stone_grey, panes: [3.0, 3.0], ..WindowStyle::default() },
            );
        }
        for [floor, floor_y] in [[0.0, 8.3], [1.0, 12.2], [2.0, 16.1], [3.0, 20.2]] {
            if floor != 0.0 || column != 2 {
                add_window(
                    mesh,
                    x,
                    floor_y,
                    1.7,
                    if floor == 3.0 { 2.6 } else { 2.5 },
                    0.0,
                    WindowStyle {
                        frame_color: stone_grey,
                        frame_width: 0.42,
                        arch_rise: if floor == 3.0 { 0.85 } else { 0.0 },
                        panes: [2.0, 3.0],
                        ..WindowStyle::default()
                    },
                );
                if (column == 2 || column == 1 && floor == 3.0) && floor != 0.0 {
                    add_wall_slab(mesh, WallSlab::new(x, floor_y - 0.6, 3.4, 0.35, 0.0, 1.3, stone_grey));
                    add_balustrade(mesh, x - 1.6, x + 1.6, floor_y - 0.3, 1.15, stone_grey, 0.95, 0.4);
                }
            }
        }
    }
    add_wall_slab(mesh, WallSlab::new(0.0, 7.4, front_width - 7.0, 0.4, 0.0, 0.35, stone_grey));
    add_wall_slab(mesh, WallSlab::new(0.0, 23.6, front_width - 7.0, 0.5, 0.0, 0.7, stone_grey));
    add_wall_slab(mesh, WallSlab::new(0.0, 25.2, front_width - 7.0, 0.4, 0.0, 1.0, stone_grey));
    add_balustrade(mesh, -front_width / 2.0 + 4.0, front_width / 2.0 - 4.0, 25.6, 0.6, stone_grey, 1.4, 0.6);
    for [end_x, end_y] in [left_end, right_end] {
        let tower_x = end_x + (if end_x == left_end[0] { 2.2 } else { -2.2 });
        let tower_y = end_y + 0.9;
        mesh.at(tower_x, tower_y, 0.0);
        mesh.lathe(
            0.0,
            0.0,
            0.0,
            &[[5.2, 0.0], [5.2, 34.0]],
            15.0,
            wall_color,
            LatheOptions { flat: true, start_angle: 0.3, ..LatheOptions::segments(6) },
        );
        add_tower_belt(mesh, 5.2, 0.0, &[[0.35, 0.0], [0.35, 5.4], [0.1, 5.8]], stone_grey);
        add_tower_belt(mesh, 5.2, 7.2, &[[0.1, 0.0], [0.5, 0.3], [0.5, 0.7], [0.05, 0.9]], stone_grey);
        add_tower_belt(mesh, 5.2, 24.8, &[[0.05, 0.0], [0.4, 0.25], [0.4, 0.6], [0.05, 0.8]], stone_grey);
        add_tower_belt(mesh, 5.2, 31.6, &[[0.05, 0.0], [0.4, 0.4], [0.4, 0.8], [1.1, 1.5], [1.1, 2.4], [0.2, 2.5]], stone_grey);
        for_each_tower_face(mesh, tower_x, tower_y, 6, 5.2, 0.3, |mesh, face_width, _| {
            for side in [1.0, -1.0] {
                for i in 0..17 {
                    add_wall_slab(
                        mesh,
                        WallSlab::new(
                            side * (face_width / 2.0 - (if i % 2 != 0 { 0.35 } else { 0.5 })),
                            8.2 + i as f64 * 1.38,
                            if i % 2 != 0 { 0.7 } else { 1.0 },
                            0.72,
                            -0.05,
                            0.13,
                            stone_grey,
                        )
                        .showing(SlabFaces::SIDES),
                    );
                }
            }
            add_window(
                mesh,
                0.0,
                1.2,
                1.7,
                3.2,
                0.35,
                WindowStyle { frame_color: stone_grey, arch_rise: 0.85, panes: [2.0, 3.0], ..WindowStyle::default() },
            );
            for window_y in [8.8, 12.7, 16.6] {
                add_window(
                    mesh,
                    0.0,
                    window_y,
                    1.6,
                    2.4,
                    0.0,
                    WindowStyle { frame_color: stone_grey, frame_width: 0.4, panes: [2.0, 3.0], ..WindowStyle::default() },
                );
            }
            add_window(
                mesh,
                0.0,
                21.0,
                1.8,
                3.0,
                0.0,
                WindowStyle { frame_color: stone_grey, arch_rise: 0.9, frame_width: 0.45, panes: [2.0, 4.0], ..WindowStyle::default() },
            );
            add_pediment(mesh, 0.0, 24.4, 2.8, 1.0, 0.0, 0.3, stone_grey, false);
            add_round_panel(mesh, [0.0, 28.8, 0.1], 1.45, stone_grey);
            add_round_panel(mesh, [0.0, 28.8, 0.14], 1.05, wall_color);
            add_round_panel(mesh, [0.0, 28.8, 0.18], 0.75, stone_grey);
            add_wall_slab(mesh, WallSlab::new(0.0, 34.1, face_width + 0.9, 0.3, 0.55, 1.0, stone_grey));
            for i in -2..=2 {
                let i = f64::from(i);
                mesh.lathe(
                    i * 0.95,
                    34.4,
                    0.75,
                    &[[0.1, 0.0], [0.2, 0.4], [0.1, 1.0], [0.14, 1.5]],
                    15.0,
                    [150.0, 122.0, 108.0],
                    LatheOptions::segments(5),
                );
            }
            mesh.block(0.0, 35.9, 0.75, face_width + 1.1, 0.35, 0.5, 15.0, [150.0, 122.0, 108.0]);
            mesh.block(-face_width / 2.0 - 0.4, 34.0, 0.7, 0.7, 2.8, 0.7, 15.0, [150.0, 122.0, 108.0]).ball(
                -face_width / 2.0 - 0.4,
                37.0,
                0.7,
                [0.35, 0.4, 0.35],
                15.0,
                stone_grey,
                6,
            );
        });
        mesh.at(tower_x, tower_y, 0.0);
        mesh.round(0.0, 0.0, 5.3);
    }
}
