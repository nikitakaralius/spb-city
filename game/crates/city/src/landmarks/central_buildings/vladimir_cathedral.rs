use super::kit::{IVORY_WHITE, SPIRE_GOLD, WINDOW_SLATE};
use crate::landmarks::facade_kit::{ColumnStyle, WindowStyle, add_balustrade, add_column, add_pediment, add_window, arch_outline};
use shared::geometry::{
    LatheOptions, Medallion, MeshBuilder, OnionOptions, Polygon, Rgb, WallSlab, add_flat_polygon, add_medallion, add_wall_slab,
};
use shared::js::{cos, sin};
use std::f64::consts::PI;

/// Пятиглавый жёлтый собор с колокольней, вероятно Владимирский.
pub fn add_vladimir_cathedral(mesh: &mut MeshBuilder) {
    const FACADE_YELLOW: Rgb = [236.0, 208.0, 136.0];
    const DOME_DARK: Rgb = [66.0, 62.0, 62.0];
    let cathedral_center = [1813.5, -1208.9];
    const CATHEDRAL_TURN: f64 = 143.3;
    let place_facade = |mesh: &mut MeshBuilder, x: f64, z: f64, turn: f64| {
        mesh.at(cathedral_center[0], cathedral_center[1], CATHEDRAL_TURN);
        let world = mesh.to_scene(x, z);
        mesh.at(world[0], -world[1], CATHEDRAL_TURN + turn);
    };
    place_facade(mesh, 0.0, 0.0, 0.0);
    mesh.block(0.0, 0.0, 0.0, 42.0, 16.0, 18.0, 15.0, FACADE_YELLOW)
        .block(-2.0, 0.0, 0.0, 22.0, 16.0, 30.0, 15.0, FACADE_YELLOW)
        .block(0.0, 16.0, 0.0, 43.2, 1.2, 19.2, 15.0, IVORY_WHITE)
        .block(-2.0, 16.0, 0.0, 23.2, 1.2, 31.2, 15.0, IVORY_WHITE)
        .block(0.0, 5.4, 0.0, 42.4, 0.5, 18.4, 15.0, IVORY_WHITE)
        .block(-2.0, 5.4, 0.0, 22.4, 0.5, 30.4, 15.0, IVORY_WHITE);
    const FACE_DISTANCE: f64 = 15.0;
    for turn in [0.0, 180.0] {
        place_facade(mesh, -2.0, 0.0, turn);
        for i in 0..5 {
            let x = (f64::from(i) - 2.0) * 4.2;
            add_window(
                mesh,
                x,
                1.6,
                1.6,
                3.0,
                FACE_DISTANCE,
                WindowStyle { frame_color: IVORY_WHITE, panes: [2.0, 3.0], ..WindowStyle::default() },
            );
            add_window(
                mesh,
                x,
                7.0,
                1.7,
                4.6,
                FACE_DISTANCE,
                WindowStyle { arch_rise: 0.85, frame_color: IVORY_WHITE, panes: [2.0, 5.0], ..WindowStyle::default() },
            );
            add_medallion(mesh, [x, 13.8, FACE_DISTANCE], [0.7, 0.7], Medallion::Oval(WINDOW_SLATE), 0.05, 12);
        }
        for i in 0..=5 {
            add_column(mesh, (f64::from(i) - 2.5) * 4.2, 5.9, FACE_DISTANCE + 0.4, 0.4, 10.0, ColumnStyle::plain(IVORY_WHITE, 7));
        }
    }
    for arm_x in [-13.2, 10.0] {
        for turn in [0.0, 180.0] {
            place_facade(mesh, arm_x, 0.0, turn);
            for x in [-3.0, 3.0] {
                add_window(
                    mesh,
                    x,
                    1.6,
                    1.5,
                    3.0,
                    9.0,
                    WindowStyle { frame_color: IVORY_WHITE, panes: [2.0, 3.0], ..WindowStyle::default() },
                );
                add_window(
                    mesh,
                    x,
                    7.0,
                    1.6,
                    4.6,
                    9.0,
                    WindowStyle { arch_rise: 0.8, frame_color: IVORY_WHITE, panes: [2.0, 5.0], ..WindowStyle::default() },
                );
            }
        }
    }
    for turn in [90.0, -90.0] {
        place_facade(mesh, 0.0, 0.0, turn);
        const FACE_DISTANCE: f64 = 21.0;
        for x in [-5.6, 0.0, 5.6] {
            add_window(
                mesh,
                x,
                7.0,
                1.9,
                4.4,
                FACE_DISTANCE,
                WindowStyle { arch_rise: 0.95, frame_color: IVORY_WHITE, panes: [3.0, 5.0], ..WindowStyle::default() },
            );
            add_flat_polygon(
                mesh,
                Polygon::new(
                    &arch_outline(x, 0.3, 2.0, 4.2, if x != 0.0 { 0.0 } else { 1.0 }, 6),
                    FACE_DISTANCE + 0.15,
                    if x != 0.0 { [70.0, 74.0, 78.0] } else { [96.0, 60.0, 40.0] },
                ),
            );
            add_medallion(mesh, [x, 13.6, FACE_DISTANCE], [0.8, 0.8], Medallion::Oval(IVORY_WHITE), 0.1, 12);
            add_medallion(mesh, [x, 13.6, FACE_DISTANCE + 0.12], [0.55, 0.55], Medallion::Oval(WINDOW_SLATE), 0.05, 12);
            add_wall_slab(mesh, WallSlab::new(x, 5.5, 3.2, 0.4, FACE_DISTANCE - 0.2, FACE_DISTANCE + 1.0, IVORY_WHITE));
            add_balustrade(mesh, x - 1.4, x + 1.4, 5.9, FACE_DISTANCE + 0.7, [60.0, 62.0, 64.0], 0.9, 0.4);
        }
        for x in [-8.0, -6.9, -3.4, -2.3, 2.3, 3.4, 6.9, 8.0] {
            add_column(mesh, x, 5.9, FACE_DISTANCE + 0.6, 0.42, 10.0, ColumnStyle::plain(IVORY_WHITE, 8));
        }
        mesh.pediment(0.0, 17.2, FACE_DISTANCE - 2.0, 20.4, 4.8, 6.0, 15.0, FACADE_YELLOW, 0.0);
        add_pediment(mesh, 0.0, 17.2, 20.8, 5.0, FACE_DISTANCE + 0.9, FACE_DISTANCE + 1.3, IVORY_WHITE, false);
        for i in -4..=4 {
            add_medallion(
                mesh,
                [f64::from(i) * 1.3, 18.9, FACE_DISTANCE + 1.02],
                [0.7, 1.5 - f64::from(i).abs() * 0.22],
                Medallion::Oval(IVORY_WHITE),
                0.2,
                8,
            );
        }
    }
    let add_drum = |mesh: &mut MeshBuilder, x: f64, z: f64, radius: f64, drum_height: f64, base_y: f64| {
        mesh.lathe(
            x,
            base_y,
            z,
            &[
                [radius * 1.15, 0.0],
                [radius * 1.15, 0.6],
                [radius, 0.8],
                [radius, drum_height],
                [radius * 1.18, drum_height + 0.3],
                [radius * 1.18, drum_height + 0.9],
                [radius * 0.9, drum_height + 1.1],
            ],
            15.0,
            FACADE_YELLOW,
            LatheOptions::segments(16),
        );
        for i in 0..8 {
            let angle = (f64::from(i) / 8.0) * 6.2832;
            let column_angle = angle + 0.3927;
            mesh.lathe(
                x,
                base_y + 1.7,
                z,
                &[[radius * 1.02, 0.0], [radius * 1.02, drum_height - 2.8]],
                18.0,
                WINDOW_SLATE,
                LatheOptions { start_angle: angle - 0.16, arc: Some(0.32), ..LatheOptions::segments(2) },
            );
            mesh.lathe(
                x + cos(column_angle) * radius * 1.04,
                base_y + 0.6,
                z + sin(column_angle) * radius * 1.04,
                &[[radius * 0.13, 0.0], [radius * 0.09, 0.3], [radius * 0.09, drum_height - 0.8], [radius * 0.14, drum_height - 0.4]],
                15.0,
                IVORY_WHITE,
                LatheOptions::segments(6),
            );
        }
    };
    place_facade(mesh, 0.0, 0.0, 0.0);
    for side_x in [1.0, -1.0] {
        for side_z in [1.0, -1.0] {
            add_drum(mesh, -2.0 + side_x * 8.0, side_z * 9.6, 2.7, 6.4, 17.2);
            mesh.onion(-2.0 + side_x * 8.0, 24.5, side_z * 9.6, 3.2, 6.6, 17.0, DOME_DARK, OnionOptions::default());
        }
    }
    add_drum(mesh, -2.0, 0.0, 5.0, 9.6, 17.2);
    mesh.dome(-2.0, 27.6, 0.0, 5.4, 5.0, 17.0, DOME_DARK, LatheOptions::segments(24));
    for i in 0..4 {
        let angle = (f64::from(i) * PI) / 2.0 + 0.785;
        mesh.ball(-2.0 + cos(angle) * 4.6, 30.0, sin(angle) * 4.6, [0.8, 0.8, 0.8], 15.0, IVORY_WHITE, 8);
    }
    add_drum(mesh, -2.0, 0.0, 2.3, 4.4, 32.0);
    mesh.onion(-2.0, 37.2, 0.0, 2.9, 5.6, 17.0, DOME_DARK, OnionOptions::default());
    mesh.solid(0.0, 0.0, 42.0, 18.0).solid(-2.0, 0.0, 22.0, 30.0);
    let belfry_center = [1823.5, -1151.2];
    const BELFRY_TURN: f64 = 24.5;
    mesh.at(belfry_center[0], belfry_center[1], BELFRY_TURN)
        .block(0.0, 0.0, 0.0, 11.0, 14.0, 11.0, 15.0, FACADE_YELLOW)
        .block(0.0, 0.0, 0.0, 11.6, 1.2, 11.6, 2.0, [160.0, 150.0, 140.0])
        .block(0.0, 5.0, 0.0, 11.5, 0.5, 11.5, 15.0, IVORY_WHITE)
        .block(0.0, 13.4, 0.0, 12.6, 0.9, 12.6, 15.0, IVORY_WHITE);
    for i in 0..4 {
        mesh.at(belfry_center[0], belfry_center[1], BELFRY_TURN + f64::from(i) * 90.0);
        add_window(
            mesh,
            0.0,
            6.2,
            2.4,
            5.2,
            5.5,
            WindowStyle { arch_rise: 1.2, frame_color: IVORY_WHITE, panes: [3.0, 5.0], ..WindowStyle::default() },
        );
        add_window(mesh, 0.0, 1.4, 1.4, 2.6, 5.5, WindowStyle { frame_color: IVORY_WHITE, panes: [2.0, 3.0], ..WindowStyle::default() });
        for x in [-4.9, -3.6, 3.6, 4.9] {
            add_column(mesh, x, 5.5, 5.8, 0.36, 7.8, ColumnStyle::plain(IVORY_WHITE, 7));
        }
        add_pediment(mesh, 0.0, 14.3, 6.0, 1.5, 5.0, 6.2, IVORY_WHITE, false);
    }
    mesh.at(belfry_center[0], belfry_center[1], BELFRY_TURN);
    for [base_y, radius, tier_height] in [[14.4, 4.9, 9.6], [24.9, 4.3, 8.6]] {
        mesh.lathe(
            0.0,
            base_y,
            0.0,
            &[
                [radius + 0.5, if base_y > 20.0 { -0.6 } else { 0.0 }],
                [radius + 0.5, 1.2],
                [radius - 1.0, 1.3],
                [radius - 1.0, tier_height - 1.6],
                [radius + 0.5, tier_height - 1.5],
                [radius + 0.5, tier_height - 0.9],
                [radius + 1.0, tier_height - 0.7],
                [radius + 1.0, tier_height],
                [radius, tier_height + 0.5],
            ],
            15.0,
            FACADE_YELLOW,
            LatheOptions::segments(24),
        );
        for i in 0..8 {
            let angle = f64::from(i) * 0.7854;
            mesh.lathe(
                0.0,
                base_y + 1.5,
                0.0,
                &[[radius - 0.95, 0.0], [radius - 0.95, tier_height - 3.6]],
                18.0,
                [30.0, 32.0, 36.0],
                LatheOptions { start_angle: angle - 0.22, arc: Some(0.44), ..LatheOptions::segments(3) },
            );
            for side in [1.0, -1.0] {
                let column_angle = angle + side * 0.3;
                mesh.lathe(
                    cos(column_angle) * radius,
                    base_y + 1.2,
                    sin(column_angle) * radius,
                    &[[0.42, 0.0], [0.32, 0.4], [0.28, tier_height - 3.3], [0.45, tier_height - 2.7]],
                    15.0,
                    IVORY_WHITE,
                    LatheOptions::segments(7),
                );
            }
        }
    }
    mesh.dome(0.0, 33.8, 0.0, 4.7, 4.6, 17.0, DOME_DARK, LatheOptions::segments(24))
        .lathe(0.0, 38.2, 0.0, &[[1.3, 0.0], [1.1, 0.4], [1.1, 2.2], [1.5, 2.5]], 15.0, FACADE_YELLOW, LatheOptions::segments(12))
        .onion(0.0, 40.7, 0.0, 1.3, 2.8, 11.0, SPIRE_GOLD, OnionOptions::default())
        .solid(0.0, 0.0, 13.0, 13.0);
}
