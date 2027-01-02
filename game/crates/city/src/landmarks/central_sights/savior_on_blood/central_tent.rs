use super::super::kit::ORNAMENT_WHITE;
use super::brick_decor::Kokoshnik;
use super::brick_decor::{MOSAIC_BLUE, RED_BRICK, ROOF_TEAL, add_enamel_tile, add_kokoshnik, add_kokoshnik_ring, place_at};
use crate::landmarks::facade_kit::{WindowStyle, add_window};
use crate::landmarks::octagon;
use shared::geometry::{LatheOptions, LatheUv, MeshBuilder, OnionOptions, WallSlab, add_wall_slab};
use shared::js::{cos, sin};
use std::f64::consts::PI;

/// Восьмигранный барабан под шатром.
fn add_drum(builder: &mut MeshBuilder) {
    builder.lathe(3.0, 24.0, 0.0, &[[7.4, 0.0], [7.4, 21.0]], 27.0, RED_BRICK, octagon()).lathe(
        3.0,
        24.0,
        0.0,
        &[[8.6, 0.0], [8.6, 3.0], [7.4, 4.0]],
        15.0,
        ORNAMENT_WHITE,
        octagon(),
    );
    for i in 0..8 {
        place_at(builder, 3.0, 0.0, f64::from(i) * 45.0);
        const DRUM_Z: f64 = 6.84;
        add_window(
            builder,
            0.0,
            33.4,
            2.2,
            7.4,
            DRUM_Z,
            WindowStyle {
                arch_rise: 1.1,
                frame_color: ORNAMENT_WHITE,
                frame_width: 0.5,
                depth: 0.2,
                panes: [3.0, 8.0],
                ..WindowStyle::default()
            },
        );
        add_kokoshnik(
            builder,
            0.0,
            41.4,
            3.8,
            2.0,
            DRUM_Z,
            0.3,
            Kokoshnik { has_mosaic: true, segments: 8, fill: MOSAIC_BLUE, ..Kokoshnik::default() },
        );
        for x in [-2.55, 2.55] {
            builder.lathe(
                x,
                28.0,
                DRUM_Z + 0.1,
                &[[0.4, 0.0], [0.28, 0.4], [0.28, 15.0], [0.5, 15.6]],
                15.0,
                ORNAMENT_WHITE,
                LatheOptions::segments(6),
            );
        }
        for i in 0..4 {
            add_enamel_tile(
                builder,
                (f64::from(i) - 1.5) * 1.3,
                29.6,
                0.8,
                0.8,
                DRUM_Z + 0.1,
                if i & 1 == 1 { MOSAIC_BLUE } else { [206.0, 168.0, 82.0] },
                i,
            );
        }
        add_wall_slab(builder, WallSlab::new(0.0, 31.6, 5.6, 0.5, DRUM_Z, DRUM_Z + 0.5, ORNAMENT_WHITE));
        add_kokoshnik(
            builder,
            0.0,
            44.4,
            5.6,
            3.8,
            DRUM_Z - 0.3,
            0.8,
            Kokoshnik { has_mosaic: true, fill: MOSAIC_BLUE, ..Kokoshnik::default() },
        );
    }
    place_at(builder, 0.0, 0.0, 0.0);
    builder.lathe(3.0, 43.8, 0.0, &[[7.9, 0.0], [7.9, 0.7], [6.5, 2.4]], 15.0, ORNAMENT_WHITE, octagon());
}

/// Шатёр с рёбрами и слуховыми окнами.
fn add_tent(builder: &mut MeshBuilder) {
    add_kokoshnik_ring(builder, 3.0, 0.0, 5.4, 47.0, 4.2, 3.0, 8, Kokoshnik { fill: ROOF_TEAL, ..Kokoshnik::in_ring() }, 0.5);
    builder.lathe(
        3.0,
        46.0,
        0.0,
        &[[6.6, 0.0], [2.4, 16.0]],
        21.0,
        [96.0, 136.0, 124.0],
        LatheOptions { uv: LatheUv::Turn { u_repeats: 16.0, v_repeats: 7.0 }, alpha: 30.0, ..octagon() },
    );
    for i in 0..8 {
        place_at(builder, 0.0, 0.0, 0.0);
        let angle = PI / 8.0 + f64::from(i) * 0.7854;
        builder.bar(
            [3.0 + cos(angle) * 6.4, 46.6, sin(angle) * 6.4],
            [3.0 + cos(angle) * 2.4, 62.0, sin(angle) * 2.4],
            0.24,
            15.0,
            ORNAMENT_WHITE,
        );
        place_at(builder, 3.0, 0.0, f64::from(i) * 45.0);
        builder.block(0.0, 52.6, 4.2, 1.3, 2.2, 1.4, 15.0, ORNAMENT_WHITE);
        add_window(builder, 0.0, 52.8, 0.7, 1.6, 4.9, WindowStyle { panes: [1.0, 2.0], frame_width: 0.1, ..WindowStyle::default() });
        add_kokoshnik(
            builder,
            0.0,
            54.7,
            1.7,
            1.1,
            4.7,
            0.3,
            Kokoshnik { has_mosaic: true, segments: 6, inner: None, ..Kokoshnik::default() },
        );
    }
}

/// Главка с крестом над шатром.
fn add_tent_dome(builder: &mut MeshBuilder) {
    place_at(builder, 0.0, 0.0, 0.0);
    builder
        .lathe(
            3.0,
            62.0,
            0.0,
            &[[2.9, 0.0], [2.9, 0.6], [2.1, 0.8], [2.1, 4.0], [2.8, 4.6], [2.6, 5.0]],
            15.0,
            ORNAMENT_WHITE,
            LatheOptions::segments(16),
        )
        .lathe(3.0, 64.6, 0.0, &[[2.14, 0.0], [2.14, 0.9]], 15.0, MOSAIC_BLUE, LatheOptions::segments(16))
        .onion(
            3.0,
            67.0,
            0.0,
            3.1,
            8.8,
            21.0,
            [58.0, 150.0, 110.0],
            OnionOptions {
                lathe: LatheOptions { uv: LatheUv::Turn { u_repeats: 6.0, v_repeats: 3.0 }, alpha: 255.0, ..LatheOptions::segments(32) },
                without_cross: false,
            },
        )
        .cross(3.0, 75.4, 0.0, 3.0);
}

/// Центральный шатёр.
pub fn add_central_tent(builder: &mut MeshBuilder) {
    add_drum(builder);
    add_tent(builder);
    add_tent_dome(builder);
}
