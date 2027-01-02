use crate::landmarks::facade_kit::{WindowStyle, add_balustrade, add_pediment, add_window};
use shared::geometry::{Medallion, MeshBuilder, Polygon, SlabFaces, TubeOptions, WallSlab, add_flat_polygon, add_medallion, add_wall_slab};
use shared::js;

use crate::landmarks::economics_university::bank_kit::{
    BANK_OCHRE, BANK_PLINTH, BANK_ROOF, BANK_WHITE, BANK_YELLOW, OAK_BROWN, add_dentils,
};
use crate::landmarks::economics_university::campus::place_campus;

const HALF_WIDTH: f64 = 15.85;

/// Половина павильона: стена с пилястрами и окнами, колонна, гирлянды
fn add_pavilion_side(mesh: &mut MeshBuilder, side: f64) {
    add_wall_slab(mesh, WallSlab::new(side * 10.8, 0.0, 10.1, 9.5, -2.6, 0.35, BANK_YELLOW));
    add_wall_slab(mesh, WallSlab::new(side * 10.8, 0.0, 10.1, 1.0, -2.6, 0.55, BANK_PLINTH).of(2.0));
    let mut y = 1.6;
    while y < 6.0 {
        add_wall_slab(mesh, WallSlab::new(side * 10.8, y, 10.0, 0.05, 0.3, 0.38, BANK_OCHRE).showing(SlabFaces::FRONT_ONLY));
        y += 0.62;
    }
    add_wall_slab(mesh, WallSlab::new(side * 10.8, 6.0, 10.1, 0.2, 0.35, 0.5, BANK_WHITE));
    for pilaster_x in [6.7, 10.45, 14.9] {
        add_wall_slab(mesh, WallSlab::new(side * pilaster_x, 1.0, 1.75, 7.9, 0.35, 0.72, BANK_WHITE));
        add_wall_slab(mesh, WallSlab::new(side * pilaster_x, 8.9, 2.05, 0.6, 0.35, 0.9, BANK_WHITE));
    }
    for window_x in [8.55, 12.65] {
        add_window(mesh, side * window_x, 1.6, 1.5, 3.6, 0.35, WindowStyle { panes: [2.0, 6.0], has_sill: true, ..WindowStyle::default() });
        add_wall_slab(mesh, WallSlab::new(side * window_x, 5.35, 0.5, 0.6, 0.35, 0.6, BANK_WHITE));
        add_wall_slab(mesh, WallSlab::new(side * window_x, 6.6, 1.6, 1.8, 0.35, 0.42, BANK_WHITE));
        add_wall_slab(mesh, WallSlab::new(side * window_x, 6.75, 1.3, 1.5, 0.35, 0.46, BANK_YELLOW));
    }
    mesh.column(side * 2.1, 0.6, -0.4, 0.62, 8.9, 15.0, BANK_WHITE);
    add_balustrade(mesh, js::min(side * 2.8, side * 5.7), js::max(side * 2.8, side * 5.7), 0.6, -0.4, BANK_WHITE, 1.1, 0.4);
    for i in 0..4 {
        let swag_x = side * (6.6 + i as f64 * 2.55);
        add_medallion(mesh, [swag_x, 10.25, 0.62], [0.28, 0.36], Medallion::Oval(BANK_WHITE), 0.2, 8);
        mesh.tube(
            &[
                [swag_x + 0.3, 10.45, 0.66, 0.07],
                [swag_x + 0.8, 10.05, 0.72, 0.13],
                [swag_x + 1.28, 9.92, 0.74, 0.17],
                [swag_x + 1.76, 10.05, 0.72, 0.13],
                [swag_x + 2.26, 10.45, 0.66, 0.07],
            ],
            15.0,
            BANK_WHITE,
            TubeOptions { segments: Some(5), steps: Some(1), ..TubeOptions::default() },
        );
    }
}

/// Ниша входа между колоннами
fn add_entrance_niche(mesh: &mut MeshBuilder) {
    add_wall_slab(mesh, WallSlab::new(0.0, 0.0, 11.5, 9.5, -2.7, -2.6, BANK_YELLOW).showing(SlabFaces::FRONT_ONLY));
    add_wall_slab(mesh, WallSlab::new(0.0, 0.0, 11.6, 0.6, -2.6, 0.6, BANK_PLINTH).of(2.0).showing(SlabFaces::TOP));
    add_window(mesh, 0.0, 0.6, 2.0, 3.4, -2.6, WindowStyle::default());
    add_wall_slab(mesh, WallSlab::new(0.0, 0.6, 1.8, 2.6, -2.6, -2.38, OAK_BROWN));
    for side in [-1.0, 1.0] {
        add_window(mesh, side * 3.9, 1.8, 1.4, 2.8, -2.6, WindowStyle { has_sill: true, ..WindowStyle::default() });
    }
    for window_x in [-3.9, 0.0, 3.9] {
        add_window(mesh, window_x, 6.4, 1.3, 1.7, -2.6, WindowStyle::default());
    }
}

/// Карниз, фронтон и двускатная крыша
fn add_pavilion_top(mesh: &mut MeshBuilder) {
    add_wall_slab(
        mesh,
        WallSlab::new(0.0, 9.5, 2.0 * HALF_WIDTH, 1.5, -2.6, 0.62, BANK_WHITE).showing(SlabFaces::SIDES | SlabFaces::BOTTOM),
    );
    add_dentils(mesh, -HALF_WIDTH, HALF_WIDTH, 10.86, 0.62);
    add_wall_slab(mesh, WallSlab::new(0.0, 11.08, 2.0 * HALF_WIDTH + 1.4, 0.52, -2.0, 1.35, BANK_WHITE));
    add_pediment(mesh, 0.0, 11.6, 2.0 * HALF_WIDTH + 1.8, 5.1, -3.0, 1.35, BANK_WHITE, false);
    add_flat_polygon(mesh, Polygon::new(&[[-HALF_WIDTH + 1.2, 11.98], [HALF_WIDTH - 1.2, 11.98], [0.0, 16.15]], 1.39, BANK_YELLOW));
    for side in [1.0, -1.0] {
        mesh.face(
            [[side * (HALF_WIDTH + 0.95), 11.65, 1.25], [side * (HALF_WIDTH + 0.95), 11.65, -3.0], [0.0, 16.76, -3.0], [0.0, 16.76, 1.25]],
            [0.0, 1.0, 0.0],
            3.0,
            BANK_ROOF,
        );
    }
    for i in -15..16 {
        let i = f64::from(i);
        if i != 0.0 {
            add_wall_slab(
                mesh,
                WallSlab::new(i * 1.02, 16.05 - i.abs() * 0.304, 0.45, 0.22, 1.36, 1.62, BANK_WHITE)
                    .showing(SlabFaces::SIDES | SlabFaces::BOTTOM),
            );
        }
    }
}

/// Два павильона на Садовой по краям ограды
pub fn add_street_pavilions(mesh: &mut MeshBuilder) {
    for pavilion_x in [76.9, -75.7] {
        place_campus(mesh, pavilion_x, 0.9, 0.0);
        for side in [-1.0, 1.0] {
            add_pavilion_side(mesh, side);
        }
        add_entrance_niche(mesh);
        add_pavilion_top(mesh);
    }
}
