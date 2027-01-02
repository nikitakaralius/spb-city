use crate::landmarks::add_clock_face;
use crate::landmarks::facade_kit::{WindowStyle, add_pediment, add_window};
use shared::geometry::{LatheOptions, MeshBuilder, Rgb, SlabFaces, WallSlab, add_wall_slab};
use shared::js;

use super::kit::for_each_tower_face;

const STONE_TRIM: Rgb = [230.0, 222.0, 206.0];

/// Пятигранная башня Городской думы с сигнальной мачтой
pub fn add_duma_tower(mesh: &mut MeshBuilder) {
    let brick_red = [168.0, 58.0, 44.0];
    let rotation = -0.42;
    let add_belt = |mesh: &mut MeshBuilder, radius: f64, y: f64, profile: &[[f64; 2]]| {
        mesh.lathe(
            0.0,
            y,
            0.0,
            &profile.iter().map(|&[out, rise]| [radius + out, rise]).collect::<Vec<_>>(),
            15.0,
            STONE_TRIM,
            LatheOptions { flat: true, start_angle: rotation, ..LatheOptions::segments(5) },
        );
    };
    mesh.at(769.1, -484.1, 0.0);
    let mut tier_y = 0.0;
    for [tier_radius, tier_height, tier] in [[6.0, 14.5, 0.0], [5.6, 9.0, 1.0], [5.2, 8.2, 2.0], [3.7, 6.6, 3.0]] {
        mesh.at(769.1, -484.1, 0.0);
        mesh.lathe(
            0.0,
            tier_y,
            0.0,
            &[[tier_radius, 0.0], [tier_radius, tier_height]],
            15.0,
            brick_red,
            LatheOptions { flat: true, start_angle: rotation, ..LatheOptions::segments(5) },
        );
        add_belt(
            mesh,
            tier_radius,
            tier_y + tier_height - 0.9,
            &[[0.02, 0.0], [0.3, 0.25], [0.3, 0.5], [0.85, 0.75], [0.85, 1.05], [0.0, 1.1]],
        );
        add_belt(mesh, tier_radius, tier_y, &[[0.28, 0.0], [0.28, 0.8], [0.05, 0.95]]);
        for_each_tower_face(mesh, 769.1, -484.1, 5, tier_radius, rotation, |mesh, face_width, _| {
            for side in [1.0, -1.0] {
                add_wall_slab(
                    mesh,
                    WallSlab::new(side * (face_width / 2.0 - 0.38), tier_y + 0.8, 0.76, tier_height - 1.7, -0.05, 0.17, STONE_TRIM)
                        .showing(SlabFaces::SIDES),
                );
            }
            let level_y = |offset: f64| tier_y + offset;
            if tier == 0.0 {
                for height in [1.2, 6.0, 10.2] {
                    for x in [-1.35, 1.35] {
                        add_window(
                            mesh,
                            x,
                            level_y(height),
                            1.25,
                            if height > 9.0 { 2.2 } else { 2.9 },
                            0.0,
                            WindowStyle {
                                frame_color: STONE_TRIM,
                                panes: [2.0, 4.0],
                                arch_rise: if height > 9.0 { 0.6 } else { 0.0 },
                                frame_width: 0.22,
                                ..WindowStyle::default()
                            },
                        );
                    }
                }
                add_wall_slab(mesh, WallSlab::new(0.0, level_y(4.9), face_width, 0.4, 0.0, 0.25, STONE_TRIM));
            }
            if tier == 1.0 {
                for x in [-1.25, 1.25] {
                    add_window(
                        mesh,
                        x,
                        level_y(2.0),
                        1.2,
                        3.6,
                        0.0,
                        WindowStyle {
                            frame_color: STONE_TRIM,
                            panes: [2.0, 5.0],
                            arch_rise: 0.6,
                            frame_width: 0.24,
                            ..WindowStyle::default()
                        },
                    );
                }
                add_pediment(mesh, 0.0, level_y(6.5), 3.4, 0.9, 0.0, 0.3, STONE_TRIM, false);
            }
            if tier == 2.0 {
                add_clock_face(mesh, 0.0, level_y(4.9), 0.06, 1.5);
                for x in [-1.1, 1.1] {
                    add_window(
                        mesh,
                        x,
                        level_y(0.9),
                        0.8,
                        1.7,
                        0.0,
                        WindowStyle { frame_color: STONE_TRIM, panes: [2.0, 3.0], frame_width: 0.16, ..WindowStyle::default() },
                    );
                }
            }
            if tier == 3.0 {
                add_window(
                    mesh,
                    0.0,
                    level_y(1.2),
                    1.8,
                    3.4,
                    0.0,
                    WindowStyle { frame_color: STONE_TRIM, panes: [2.0, 4.0], arch_rise: 0.9, frame_width: 0.25, ..WindowStyle::default() },
                );
            }
            if tier == 2.0 {
                for i in 0..9 {
                    add_wall_slab(
                        mesh,
                        WallSlab::new(
                            (i as f64 - 4.0) * face_width / 8.4,
                            level_y(tier_height + 0.15),
                            0.07,
                            1.0,
                            0.8,
                            0.87,
                            [40.0, 42.0, 44.0],
                        )
                        .of(17.0)
                        .showing(SlabFaces::SIDES),
                    );
                }
                add_wall_slab(
                    mesh,
                    WallSlab::new(0.0, level_y(tier_height + 1.1), face_width + 1.0, 0.09, 0.78, 0.88, [40.0, 42.0, 44.0]).of(17.0),
                );
                add_wall_slab(
                    mesh,
                    WallSlab::new(0.0, level_y(tier_height + 0.6), face_width + 1.0, 0.05, 0.78, 0.86, [40.0, 42.0, 44.0]).of(17.0),
                );
            }
        });
        tier_y += tier_height + 0.1;
    }
    mesh.at(769.1, -484.1, 0.0);
    let iron_color = [42.0, 44.0, 46.0];
    mesh.lathe(
        0.0,
        tier_y,
        0.0,
        &[[3.9, 0.0], [3.5, 0.5], [0.2, 1.1]],
        3.0,
        [92.0, 98.0, 100.0],
        LatheOptions { flat: true, start_angle: rotation, ..LatheOptions::segments(5) },
    );
    for i in 0..5 {
        let angle = rotation + i as f64 * 1.2566;
        let cos = js::cos(angle);
        let sin = js::sin(angle);
        mesh.bar([cos * 2.4, tier_y + 0.4, sin * 2.4], [cos * 0.35, tier_y + 9.4, sin * 0.35], 0.1, 23.0, iron_color);
    }
    for [ring_y, ring_radius] in [[3.0, 1.75], [6.0, 1.05], [9.2, 0.4]] {
        for i in 0..5 {
            let angle = rotation + i as f64 * 1.2566;
            let next_angle = angle + 1.2566;
            mesh.bar(
                [js::cos(angle) * ring_radius, tier_y + ring_y, js::sin(angle) * ring_radius],
                [js::cos(next_angle) * ring_radius, tier_y + ring_y, js::sin(next_angle) * ring_radius],
                0.06,
                23.0,
                iron_color,
            );
        }
    }
    mesh.lathe(0.0, tier_y + 9.4, 0.0, &[[1.1, 0.0], [1.1, 0.12], [0.05, 0.14]], 23.0, iron_color, LatheOptions::segments(10))
        .bar([0.0, tier_y + 9.4, 0.0], [0.0, tier_y + 14.0, 0.0], 0.07, 23.0, iron_color)
        .round(0.0, 0.0, 6.0);
}
