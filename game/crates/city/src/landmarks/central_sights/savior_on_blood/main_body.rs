use super::super::kit::{ORNAMENT_WHITE, add_mosaic_icon};
use super::brick_decor::Kokoshnik;
use super::brick_decor::{DOME_GOLD, MOSAIC_BLUE, RED_BRICK, ROOF_TEAL, add_enamel_tile, add_kokoshnik, kokoshnik_outline, place_at};
use crate::landmarks::facade_kit::{WindowStyle, add_window};
use crate::landmarks::octagon;
use shared::geometry::{
    LatheOptions, LatheUv, Medallion, MeshBuilder, Polygon, SlabFaces, WallSlab, add_flat_polygon, add_medallion, add_wall_slab,
};
use shared::js::{cos, sin};
use std::f64::consts::PI;

const WING_DEPTH: f64 = 13.5;
const FRONT_Z: f64 = WING_DEPTH + 1.4;
/// Кирпичный объём с белыми поясами.
fn add_walls(builder: &mut MeshBuilder) {
    builder.block(3.0, 0.0, 0.0, 40.0, 24.0, 27.0, 27.0, RED_BRICK).block(3.0, 0.0, 0.0, 41.0, 2.2, 28.0, 2.0, [172.0, 164.0, 152.0]);
    for [y, band_height, outset] in [[2.2, 0.5, 0.5], [9.4, 0.6, 0.4], [16.6, 0.6, 0.4], [22.0, 0.5, 0.35], [23.4, 0.8, 1.0]] {
        builder.block(3.0, y, 0.0, 40.0 + outset * 2.0, band_height, 27.0 + outset * 2.0, 15.0, ORNAMENT_WHITE);
    }
    builder.block(3.0, 24.2, 0.0, 39.0, 0.7, 26.0, 3.0, ROOF_TEAL);
}

/// Выступ фасада с большим мозаичным кокошником наверху.
fn add_facade_gable(builder: &mut MeshBuilder) {
    builder.block(0.0, 0.0, WING_DEPTH - 1.0, 21.0, 24.0, 4.8, 27.0, RED_BRICK).block(
        0.0,
        0.0,
        WING_DEPTH - 1.0,
        21.6,
        2.2,
        5.2,
        2.0,
        [172.0, 164.0, 152.0],
    );
    for [y, band_height, outset] in [[2.2, 0.5, 0.2], [9.4, 0.6, 0.2], [16.6, 0.6, 0.2], [22.0, 0.5, 0.2], [23.4, 0.8, 0.5]] {
        add_wall_slab(builder, WallSlab::new(0.0, y, 21.0 + outset * 2.0, band_height, FRONT_Z - 0.1, FRONT_Z + outset, ORNAMENT_WHITE));
    }
    add_kokoshnik(
        builder,
        0.0,
        24.2,
        21.6,
        11.0,
        FRONT_Z - 1.2,
        1.2,
        Kokoshnik { has_mosaic: true, fill: RED_BRICK, inner: Some([206.0, 184.0, 132.0]), segments: 20, ..Kokoshnik::default() },
    );
    add_flat_polygon(builder, Polygon::new(&kokoshnik_outline(0.0, 24.3, 14.6, 7.4, 16), FRONT_Z + 0.16, [214.0, 170.0, 70.0]).of(36.0));
    for x in [-4.1, -2.1, 0.0, 2.1, 4.1] {
        add_mosaic_icon(
            builder,
            x,
            24.6,
            if x != 0.0 { 1.75 } else { 2.3 },
            if x != 0.0 { if x.abs() > 3.0 { 3.3 } else { 4.1 } } else { 5.6 },
            FRONT_Z + 0.3,
            if x != 0.0 { if x.abs() > 3.0 { [120.0, 46.0, 40.0] } else { [52.0, 104.0, 92.0] } } else { [40.0, 74.0, 150.0] },
            ORNAMENT_WHITE,
        );
    }
    for i in 1..14 {
        let angle = (f64::from(i) / 14.0) * PI;
        add_medallion(
            builder,
            [cos(angle) * 9.6, 24.4 + sin(angle) * 8.3, FRONT_Z + 0.06],
            [0.5, 0.5],
            Medallion::Oval(if i & 1 == 1 { MOSAIC_BLUE } else { DOME_GOLD }),
            0.1,
            6,
        );
    }
}

/// Окна в два яруса с изразцами над ними.
fn add_facade_windows(builder: &mut MeshBuilder) {
    for [x, front_z2] in [[-6.4, FRONT_Z], [0.0, FRONT_Z], [6.4, FRONT_Z], [-15.2, WING_DEPTH], [15.2, WING_DEPTH]] {
        for [floor_y, window_height, window_width] in [[4.2, 3.2, 1.5], [11.0, 3.6, 1.6]] {
            for side in [-1.0, 1.0] {
                let x2 = x + side * 1.25;
                add_window(
                    builder,
                    x2,
                    floor_y,
                    window_width,
                    window_height,
                    front_z2,
                    WindowStyle {
                        arch_rise: window_width / 2.0,
                        frame_color: ORNAMENT_WHITE,
                        panes: [2.0, 5.0],
                        frame_width: 0.35,
                        depth: 0.12,
                        ..WindowStyle::default()
                    },
                );
                add_kokoshnik(
                    builder,
                    x2,
                    floor_y + window_height + 0.35,
                    window_width + 1.1,
                    1.35,
                    front_z2,
                    0.3,
                    Kokoshnik { has_mosaic: true, segments: 8, fill: ROOF_TEAL, inner: None, ..Kokoshnik::default() },
                );
            }
        }
        add_wall_slab(builder, WallSlab::new(x, 3.6, 5.2, 0.35, front_z2, front_z2 + 0.5, ORNAMENT_WHITE));
        add_wall_slab(builder, WallSlab::new(x, 10.4, 5.2, 0.35, front_z2, front_z2 + 0.5, ORNAMENT_WHITE));
        for i in -2i32..=2 {
            add_wall_slab(
                builder,
                WallSlab::new(x + f64::from(i) * 1.15, 18.2, 0.95, 0.95, front_z2, front_z2 + 0.08, ORNAMENT_WHITE)
                    .showing(SlabFaces::SIDES),
            );
            add_enamel_tile(
                builder,
                x + f64::from(i) * 1.15,
                18.25,
                0.84,
                0.84,
                front_z2 + 0.12,
                if i & 1 == 1 {
                    [206.0, 168.0, 82.0]
                } else if i != 0 {
                    MOSAIC_BLUE
                } else {
                    [176.0, 58.0, 50.0]
                },
                (i + 9) as u32,
            );
        }
        for i in -3..=3 {
            add_wall_slab(
                builder,
                WallSlab::new(x + f64::from(i) * 0.8, 20.6, 0.4, 0.9, front_z2, front_z2 + 0.2, ORNAMENT_WHITE).showing(SlabFaces::SIDES),
            );
        }
    }
}

/// Лопатки между окнами.
fn add_facade_pilasters(builder: &mut MeshBuilder) {
    for [x, front_z2] in [
        [-9.6, FRONT_Z],
        [-3.2, FRONT_Z],
        [3.2, FRONT_Z],
        [9.6, FRONT_Z],
        [-11.6, WING_DEPTH],
        [11.6, WING_DEPTH],
        [-19.2, WING_DEPTH],
        [19.2, WING_DEPTH],
    ] {
        add_wall_slab(builder, WallSlab::new(x, 2.6, 1.3, 21.0, front_z2, front_z2 + 0.4, [158.0, 112.0, 96.0]).of(27.0));
        for y in [4.4, 7.0, 12.0, 14.6, 19.4] {
            add_wall_slab(builder, WallSlab::new(x, y - 0.9, 1.5, 0.3, front_z2, front_z2 + 0.5, ORNAMENT_WHITE));
            add_enamel_tile(
                builder,
                x,
                y - 0.35,
                0.84,
                0.84,
                front_z2 + 0.46,
                if y > 7.0 && y < 15.0 { [206.0, 168.0, 82.0] } else { MOSAIC_BLUE },
                4,
            );
        }
    }
}

/// Крыльцо под шатром.
fn add_porch(builder: &mut MeshBuilder, turn: f64) {
    let porch_x = if turn != 0.0 { 14.0 } else { -14.0 };
    const PORCH_Z: f64 = 17.5;
    builder.block(porch_x, 0.0, PORCH_Z, 8.0, 0.6, 9.0, 2.0, [172.0, 164.0, 152.0]);
    for dx in [-3.2, 3.2] {
        for dz in [-3.4, 3.4] {
            builder.lathe(
                porch_x + dx,
                0.6,
                PORCH_Z + dz,
                &[[0.7, 0.0], [0.7, 0.8], [0.45, 1.0], [0.6, 2.4], [0.45, 3.8], [0.75, 4.2], [0.75, 4.8]],
                15.0,
                ORNAMENT_WHITE,
                LatheOptions::segments(8),
            );
        }
    }
    builder.block(porch_x, 5.4, PORCH_Z, 8.0, 1.4, 8.2, 27.0, RED_BRICK).block(porch_x, 6.8, PORCH_Z, 8.6, 0.4, 8.8, 15.0, ORNAMENT_WHITE);
    add_kokoshnik(
        builder,
        porch_x,
        6.9,
        8.4,
        5.0,
        PORCH_Z + 3.6,
        0.8,
        Kokoshnik { has_mosaic: true, fill: MOSAIC_BLUE, icon: Some((1.1, [150.0, 50.0, 44.0])), segments: 14, ..Kokoshnik::default() },
    );
    for side in [1.0, -1.0] {
        let porch = builder.to_scene(porch_x, PORCH_Z);
        let base_yaw = -11.8 + turn;
        builder.at(porch[0], -porch[1], base_yaw + side * 90.0);
        add_kokoshnik(
            builder,
            0.0,
            6.9,
            8.0,
            4.4,
            3.4,
            0.8,
            Kokoshnik { has_mosaic: true, fill: MOSAIC_BLUE, icon: Some((1.1, [48.0, 110.0, 96.0])), segments: 12, ..Kokoshnik::default() },
        );
        place_at(builder, 3.0, 0.0, turn);
    }
    builder
        .lathe(porch_x, 7.1, PORCH_Z, &[[3.5, 0.0], [3.4, 0.95]], 15.0, ORNAMENT_WHITE, octagon())
        .lathe(
            porch_x,
            8.0,
            PORCH_Z,
            &[[3.4, 0.0], [0.35, 9.0]],
            21.0,
            ROOF_TEAL,
            LatheOptions { uv: LatheUv::Turn { u_repeats: 8.0, v_repeats: 4.0 }, ..octagon() },
        )
        .ball(porch_x, 17.4, PORCH_Z, [0.4, 0.5, 0.4], 11.0, DOME_GOLD, 8)
        .bar([porch_x, 17.4, PORCH_Z], [porch_x, 19.0, PORCH_Z], 0.08, 11.0, DOME_GOLD);
}

/// Основной объём храма с южным и северным фасадами.
pub fn add_main_body(builder: &mut MeshBuilder) {
    add_walls(builder);
    for turn in [0.0, 180.0] {
        place_at(builder, 3.0, 0.0, turn);
        add_facade_gable(builder);
        add_facade_windows(builder);
        add_facade_pilasters(builder);
        add_porch(builder, turn);
    }
}
