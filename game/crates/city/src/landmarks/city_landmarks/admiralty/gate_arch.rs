use std::f64::consts::PI;

use crate::landmarks::city_landmarks::admiralty::wings::ADMIRALTY_YELLOW;
use crate::landmarks::city_landmarks::colors::{PALE_STONE, PLASTER_WHITE};
use crate::landmarks::city_landmarks::kit::PEDESTAL_GRANITE;
use crate::landmarks::facade_kit::add_roof_statue;
use crate::landmarks::facade_kit::{WindowStyle, add_window};
use shared::geometry::{ArchOptions, LatheOptions, Medallion, MeshBuilder, SlabFaces, TubeOptions, WallSlab, add_medallion, add_wall_slab};
use shared::js::{cos, sin};
use shared::landmarks::statues::add_winged_glory;
use shared::landmarks::statues::{FigureOptions, add_statue};

/// Фриз с медальонами и рельеф с фигурами над аркой
fn add_frieze(mesh: &mut MeshBuilder) {
    for i in (0..17).map(f64::from) {
        let x = (i - 8.0) * 1.56;
        add_wall_slab(mesh, WallSlab { faces: SlabFaces::FRONT_ONLY, ..WallSlab::new(x, 17.7, 0.62, 1.5, 13.25, 13.4, ADMIRALTY_YELLOW) });
        add_medallion(mesh, [x + 0.78, 18.45, 13.25], [0.42, 0.5], Medallion::Oval(PALE_STONE), 0.18, 14);
    }
    add_wall_slab(mesh, WallSlab::new(0.0, 19.7, 28.0, 0.5, 13.2, 14.1, PLASTER_WHITE));
    add_wall_slab(mesh, WallSlab { faces: SlabFaces::FRONT_ONLY, ..WallSlab::new(0.0, 21.2, 23.4, 3.0, 12.6, 12.75, PLASTER_WHITE) });
    for i in 0..21 {
        let x = (f64::from(i) - 10.0) * 1.06 + sin(f64::from(i) * 2.7) * 0.2;
        let is_center = i == 10;
        add_roof_statue(
            mesh,
            x,
            21.3 + (if is_center { 0.35 } else { 0.0 }),
            12.82,
            (if is_center { 1.22 } else { 1.1 }) + sin(f64::from(i) * 2.4) * 0.07,
            PALE_STONE,
            if i == 6 || i == 14 {
                2
            } else if i & 1 != 0 {
                1
            } else {
                3
            },
        );
        if i % 4 == 2 {
            add_medallion(mesh, [x + 0.5, 21.95, 12.9], [0.3, 0.5], Medallion::Oval(PALE_STONE), 0.16, 9);
        }
    }
    add_wall_slab(mesh, WallSlab::new(0.0, 21.2, 23.4, 0.22, 12.6, 13.0, PLASTER_WHITE));
    add_wall_slab(mesh, WallSlab::new(0.0, 24.0, 23.4, 0.2, 12.6, 13.0, PLASTER_WHITE));
}

/// Окна и трофеи сбоку от арки
fn add_side_reliefs(mesh: &mut MeshBuilder, side: f64) {
    add_winged_glory(mesh, [side * 5.7, 12.7, 13.72], 1.9, side, 15.0, PALE_STONE);
    for y in [4.4, 9.0] {
        add_window(
            mesh,
            side * 10.0,
            y + 0.4,
            1.7,
            if y > 5.0 { 2.6 } else { 2.8 },
            13.0,
            WindowStyle { panes: [2.0, 4.0], has_sill: true, ..WindowStyle::default() },
        );
    }
    add_wall_slab(
        mesh,
        WallSlab { faces: SlabFaces::FRONT_ONLY, ..WallSlab::new(side * 10.0, 13.6, 3.2, 2.2, 13.0, 13.12, PLASTER_WHITE) },
    );
    for flank in [-1.0, 1.0] {
        mesh.bar([side * 10.0 - flank * 1.25, 13.85, 13.2], [side * 10.0 + flank * 1.15, 15.5, 13.2], 0.055, 15.0, PALE_STONE)
            .bar([side * 10.0 - flank * 1.35, 14.5, 13.2], [side * 10.0 + flank * 1.3, 15.0, 13.2], 0.045, 15.0, PALE_STONE)
            .tube(
                &[
                    [side * 10.0 + flank * 0.5, 15.2, 13.16, 0.3, 0.1],
                    [side * 10.0 + flank * 0.95, 15.1, 13.16, 0.34, 0.1],
                    [side * 10.0 + flank * 1.4, 14.75, 13.16, 0.2, 0.07],
                ],
                15.0,
                PALE_STONE,
                TubeOptions { segments: Some(6), steps: Some(1), ..TubeOptions::default() },
            );
    }
    add_medallion(mesh, [side * 10.0, 14.55, 13.12], [0.55, 0.72], Medallion::Oval(PALE_STONE), 0.28, 14);
    add_medallion(mesh, [side * 10.0, 14.6, 13.36], [0.2, 0.26], Medallion::Oval(PALE_STONE), 0.12, 10);
    mesh.ball(side * 10.0, 15.42, 13.24, [0.24, 0.26, 0.2], 15.0, PALE_STONE, 9);
    add_wall_slab(mesh, WallSlab::new(side * 8.8, 8.1, 8.2, 0.45, 13.0, 13.2, PLASTER_WHITE));
}

/// Нимфы, которые держат небесную сферу
fn add_globe_bearers(mesh: &mut MeshBuilder, side: f64) {
    mesh.block(side * 7.6, 0.0, 14.9, 4.0, 2.9, 3.0, 2.0, PEDESTAL_GRANITE);
    for i in (0..3).map(f64::from) {
        let angle = i * 2.1 + 0.5;
        add_roof_statue(mesh, side * 7.6 + cos(angle) * 0.75, 2.9, 14.9 + sin(angle) * 0.6, 2.1, PALE_STONE, 3);
    }
    mesh.ball(side * 7.6, 8.0, 14.9, [1.35, 1.35, 1.35], 15.0, PALE_STONE, 26)
        .lathe(
            side * 7.6,
            7.86,
            14.9,
            &[[1.34, 0.0], [1.45, 0.02], [1.45, 0.26], [1.34, 0.28]],
            15.0,
            PALE_STONE,
            LatheOptions::segments(30),
        )
        .ball(side * 7.6, 9.42, 14.9, [0.14, 0.18, 0.14], 15.0, PALE_STONE, 8);
    for [ring_tilt, ring_width] in [[0.42, 0.085], [-0.42, 0.06], [1.57, 0.05]] {
        let mut ring_points = vec![];
        for i in (0..=24).map(f64::from) {
            let angle = (i / 24.0) * 6.2832;
            let cos_a = cos(angle) * 1.38;
            let sin_a = sin(angle) * 1.38;
            ring_points.push([side * 7.6 + cos_a * cos(ring_tilt), 8.0 + cos_a * sin(ring_tilt), 14.9 + sin_a, ring_width, ring_width]);
        }
        mesh.tube(&ring_points, 15.0, PALE_STONE, TubeOptions { segments: Some(5), steps: Some(1), open: true, ..TubeOptions::default() });
    }
    mesh.lathe(side * 7.6, 6.35, 14.9, &[[0.95, 0.0], [0.6, 0.15], [0.5, 0.45]], 15.0, PALE_STONE, LatheOptions::segments(14));
}

/// Сидящие воины на углах аттика
fn add_corner_warriors(mesh: &mut MeshBuilder) {
    for side in [-1.0, 1.0] {
        mesh.block(side * 11.6, 25.9, 11.6, 2.4, 1.3, 2.4, 15.0, PLASTER_WHITE);
        add_statue(
            mesh,
            [side * 11.6, 28.0, 11.6],
            1.9,
            PI / 2.0,
            15.0,
            PALE_STONE,
            FigureOptions { has_cloak: true, is_seated: true, ..FigureOptions::default() },
        );
    }
}

/// Куб башни с проездной аркой
pub fn add_gate_arch(mesh: &mut MeshBuilder) {
    mesh.at(-399.0, -176.0, 37.4);
    mesh.arch(
        0.0,
        0.0,
        0.0,
        [26.0, 20.0, 26.0],
        [8.6, 13.2],
        15.0,
        ADMIRALTY_YELLOW,
        ArchOptions { inner: Some([214.0, 178.0, 112.0]), ..ArchOptions::default() },
    )
    .block(0.0, 20.0, 0.0, 27.4, 0.5, 27.4, 15.0, PLASTER_WHITE)
    .block(0.0, 20.5, 0.0, 25.2, 4.6, 25.2, 15.0, ADMIRALTY_YELLOW)
    .block(0.0, 25.1, 0.0, 27.0, 0.8, 27.0, 15.0, PLASTER_WHITE)
    .block(0.0, 17.4, 0.0, 26.5, 2.6, 26.5, 15.0, PLASTER_WHITE);
    for turn in [0.0, 180.0] {
        mesh.at(-399.0, -176.0, 37.4 + turn);
        add_frieze(mesh);
        for side in [-1.0, 1.0] {
            add_side_reliefs(mesh, side);
            add_globe_bearers(mesh, side);
        }
        add_corner_warriors(mesh);
    }
    mesh.at(-399.0, -176.0, 37.4);
    mesh.solid(0.0, 14.9, 19.0, 3.0);
    mesh.solid(0.0, -14.9, 19.0, 3.0);
}
