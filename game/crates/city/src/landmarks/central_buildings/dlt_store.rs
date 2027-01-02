use super::kit::BRONZE_DARK;
use crate::landmarks::facade_kit::{FacadeBelt, FacadeSpec, WindowStyle, add_pediment, add_window, build_facade};
use shared::geometry::{LatheOptions, Medallion, MeshBuilder, Rgb, WallSlab, add_medallion, add_wall_slab};
use shared::js::{cos, sin};
use std::f64::consts::PI;

/// Универмаг ДЛТ: витражные арки и башня со шпилем.
pub fn add_dlt_store(mesh: &mut MeshBuilder) {
    const STONE_GREY: Rgb = [186.0, 183.0, 175.0];
    const COPPER_GREEN: Rgb = [88.0, 108.0, 100.0];
    const TERRACOTTA: Rgb = [112.0, 74.0, 52.0];
    const WALL_DEPTH: f64 = 0.5;
    let facade_style = FacadeSpec {
        wall_height: 26.0,
        depth: WALL_DEPTH,
        wall_color: STONE_GREY,
        trim: STONE_GREY,
        floor_rows: &[],
        plinth: Some((0.6, [96.0, 80.0, 76.0])),
        belts: &[
            FacadeBelt::new(5.2, 0.35, 0.25),
            FacadeBelt::new(16.3, 0.35, 0.3),
            FacadeBelt::new(23.6, 0.4, 0.7),
            FacadeBelt::new(25.6, 0.4, 0.35),
        ],
        ..FacadeSpec::default()
    };
    let add_wide_bay = |mesh: &mut MeshBuilder, x: f64| {
        add_window(
            mesh,
            x,
            0.7,
            7.4,
            4.1,
            WALL_DEPTH,
            WindowStyle { frame_color: BRONZE_DARK, frame_width: 0.2, panes: [4.0, 2.0], ..WindowStyle::default() },
        );
        add_window(
            mesh,
            x,
            6.0,
            7.4,
            9.8,
            WALL_DEPTH,
            WindowStyle { arch_rise: 1.1, frame_color: COPPER_GREEN, frame_width: 0.35, panes: [6.0, 6.0], ..WindowStyle::default() },
        );
        add_wall_slab(mesh, WallSlab::new(x, 10.7, 7.4, 0.6, WALL_DEPTH, WALL_DEPTH + 0.3, COPPER_GREEN));
        for i in -2..=2 {
            add_window(
                mesh,
                x + f64::from(i) * 1.6,
                17.3,
                0.95,
                5.6,
                WALL_DEPTH,
                WindowStyle { frame_color: COPPER_GREEN, frame_width: 0.1, panes: [1.0, 4.0], ..WindowStyle::default() },
            );
        }
        for i in 0..4 {
            let pier_x = x - 2.4 + f64::from(i) * 1.6;
            add_wall_slab(mesh, WallSlab::new(pier_x, 17.0, 0.6, 4.6, WALL_DEPTH, WALL_DEPTH + 0.35, STONE_GREY));
            add_wall_slab(mesh, WallSlab::new(pier_x, 21.6, 0.75, 1.5, WALL_DEPTH, WALL_DEPTH + 0.55, TERRACOTTA));
        }
    };
    let add_narrow_bay = |mesh: &mut MeshBuilder, x: f64| {
        add_window(
            mesh,
            x,
            0.7,
            2.1,
            4.1,
            WALL_DEPTH,
            WindowStyle { frame_color: BRONZE_DARK, frame_width: 0.2, panes: [2.0, 2.0], ..WindowStyle::default() },
        );
        for [y, window_height] in [[6.0, 9.8], [17.1, 6.0]] {
            add_window(
                mesh,
                x,
                y,
                1.9,
                window_height,
                WALL_DEPTH,
                WindowStyle {
                    frame_color: COPPER_GREEN,
                    frame_width: 0.25,
                    panes: [2.0, if window_height > 8.0 { 6.0 } else { 4.0 }],
                    ..WindowStyle::default()
                },
            );
            add_wall_slab(mesh, WallSlab::new(x, y + window_height * 0.46, 1.9, 0.8, WALL_DEPTH, WALL_DEPTH + 0.25, COPPER_GREEN));
        }
    };
    let mut facade = build_facade(mesh, &[[384.2, -159.4], [402.8, -80.6]], &facade_style);
    for i in 0..6 {
        facade.go(mesh, 3.4 + f64::from(i) * 12.4);
        add_wide_bay(mesh, 1.7);
        add_narrow_bay(mesh, 8.0);
        if i == 3 {
            add_pediment(mesh, 1.7, 26.0, 9.4, 2.6, 0.0, 1.1, STONE_GREY, false);
            add_medallion(mesh, [1.7, 27.1, 1.6], [0.7, 1.2], Medallion::Oval(TERRACOTTA), 0.2, 8);
        }
    }
    facade = build_facade(mesh, &[[397.0, -74.6], [371.5, -79.6]], &facade_style);
    facade.go(mesh, 7.0);
    add_narrow_bay(mesh, 0.0);
    facade.go(mesh, 13.4);
    add_wide_bay(mesh, 0.0);
    facade.go(mesh, 20.4);
    add_narrow_bay(mesh, 0.0);
    const TOWER_X: f64 = 396.4;
    const TOWER_Z: f64 = -81.2;
    mesh.at(TOWER_X, TOWER_Z, 0.0)
        .lathe(
            0.0,
            0.0,
            0.0,
            &[[7.2, 0.0], [7.2, 26.0], [7.8, 26.1], [7.8, 26.6], [7.1, 26.7], [7.1, 28.9], [7.4, 29.0], [7.4, 29.4], [3.4, 29.6]],
            15.0,
            STONE_GREY,
            LatheOptions::segments(32),
        )
        .lathe(0.0, 16.3, 0.0, &[[7.2, 0.0], [7.6, 0.1], [7.6, 0.4], [7.2, 0.5]], 15.0, STONE_GREY, LatheOptions::segments(32));
    for [turn, window_width] in [[135.0, 4.6], [82.0, 2.0], [188.0, 2.0]] {
        mesh.at(TOWER_X, TOWER_Z, turn);
        for [y, window_height, arch_radius, uv_rows] in
            [[0.7, 4.2, 0.0, 2.0], [6.0, 4.4, 0.0, 3.0], [11.0, 4.8, 0.9, 3.0], [17.4, 2.4, 0.0, 2.0], [20.8, 2.4, 0.0, 2.0]]
        {
            add_wall_slab(mesh, WallSlab::new(0.0, y - 0.2, window_width + 0.7, window_height + 0.4, 6.4, 7.25, STONE_GREY));
            add_window(
                mesh,
                0.0,
                y,
                window_width,
                window_height,
                7.25,
                WindowStyle {
                    arch_rise: arch_radius,
                    frame_color: if y < 1.0 { BRONZE_DARK } else { COPPER_GREEN },
                    frame_width: 0.2,
                    panes: [if window_width > 3.0 { 4.0 } else { 2.0 }, uv_rows],
                    ..WindowStyle::default()
                },
            );
        }
    }
    for (letter, turn) in [("Д", 113.0), ("Л", 135.0), ("Т", 157.0)] {
        mesh.at(TOWER_X, TOWER_Z, turn);
        mesh.inscription(letter, [0.0, 27.0, 7.2], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 1.5, 11.0, [210.0, 160.0, 70.0]);
    }
    mesh.at(TOWER_X, TOWER_Z, 0.0)
        .lathe(0.0, 29.4, 0.0, &[[3.5, 0.0], [3.5, 1.6], [2.0, 1.7], [2.0, 6.0]], 15.0, STONE_GREY, LatheOptions::segments(20))
        .lathe(
            0.0,
            34.8,
            0.0,
            &[
                [2.0, 0.0],
                [3.3, 0.0],
                [3.3, 0.6],
                [3.6, 0.8],
                [3.6, 1.1],
                [2.6, 1.5],
                [2.6, 2.1],
                [2.2, 2.3],
                [1.0, 3.6],
                [0.55, 4.6],
                [0.1, 14.5],
            ],
            15.0,
            [190.0, 188.0, 182.0],
            LatheOptions::segments(20),
        );
    for i in 0..10 {
        let angle = (f64::from(i) * PI) / 5.0;
        mesh.lathe(cos(angle) * 2.9, 31.0, sin(angle) * 2.9, &[[0.3, 0.0], [0.3, 2.7]], 15.0, STONE_GREY, LatheOptions::segments(7)).block(
            cos(angle) * 2.9,
            33.6,
            sin(angle) * 2.9,
            0.7,
            1.2,
            0.7,
            15.0,
            TERRACOTTA,
        );
    }
}
