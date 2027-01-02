use std::f64::consts::PI;

use crate::landmarks::city_landmarks::admiralty::wings::ADMIRALTY_YELLOW;
use crate::landmarks::city_landmarks::colors::{LAMP_GOLD, NIGHT_GLASS};
use crate::landmarks::facade_kit::arch_outline;
use shared::geometry::{
    LatheOptions, Medallion, MeshBuilder, Polygon, Rgb, SlabFaces, WallSlab, add_flat_polygon, add_medallion, add_wall_slab,
};
use shared::js::{cos, sin};

const SPIRE_GILT: Rgb = [196.0, 150.0, 58.0];

/// Восьмигранный барабан, купол и часы на четыре стороны
fn add_clock_dome(mesh: &mut MeshBuilder) {
    mesh.lathe(
        0.0,
        40.4,
        0.0,
        &[[7.2, 0.0], [7.2, 3.2], [7.6, 3.4], [7.6, 3.8]],
        15.0,
        ADMIRALTY_YELLOW,
        LatheOptions { start_angle: PI / 8.0, flat: true, ..LatheOptions::segments(8) },
    )
    .lathe(
        0.0,
        44.2,
        0.0,
        &[[7.4, 0.0], [7.0, 1.6], [5.8, 3.2], [4.0, 4.4], [3.0, 4.8]],
        11.0,
        SPIRE_GILT,
        LatheOptions { start_angle: PI / 8.0, flat: true, ..LatheOptions::segments(8) },
    );
    for i in (0..4).map(f64::from) {
        mesh.at(-399.0, -176.0, 37.4 + i * 90.0);
        mesh.block(0.0, 44.6, 6.0, 2.9, 2.9, 1.6, 11.0, SPIRE_GILT);
        add_medallion(mesh, [0.0, 46.1, 6.82], [1.2, 1.2], Medallion::Oval([236.0, 234.0, 226.0]), 0.03, 18);
        for [hand_x, hand_y] in [[0.1, 0.85], [-0.55, 0.3]] {
            mesh.bar([0.0, 46.1, 6.92], [hand_x, 46.1 + hand_y, 6.92], 0.05, 17.0, [26.0, 28.0, 34.0]);
        }
        for i in (0..12).map(f64::from) {
            let angle = (i * PI) / 6.0;
            add_wall_slab(
                mesh,
                WallSlab {
                    faces: SlabFaces::FRONT_ONLY,
                    ..WallSlab::new(cos(angle) * 1.0, 46.04 + sin(angle) * 1.0, 0.12, 0.12, 6.84, 6.92, [26.0, 28.0, 34.0]).of(17.0)
                },
            );
        }
    }
}

/// Фонарик над куполом
fn add_lantern(mesh: &mut MeshBuilder) {
    mesh.at(-399.0, -176.0, 37.4);
    mesh.lathe(0.0, 49.0, 0.0, &[[3.4, 0.0], [3.4, 0.25]], 17.0, [40.0, 42.0, 46.0], LatheOptions::segments(16)).lathe(
        0.0,
        49.0,
        0.0,
        &[[2.7, 0.0], [2.7, 3.3], [3.7, 3.7], [3.7, 4.0], [2.6, 4.6]],
        15.0,
        [204.0, 204.0, 198.0],
        LatheOptions::segments(16),
    );
    for i in (0..8).map(f64::from) {
        mesh.at(-399.0, -176.0, 37.4 + i * 45.0);
        add_flat_polygon(
            mesh,
            Polygon {
                material: 18.0,
                uv_size: Some([2.0, 3.0]),
                ..Polygon::new(&arch_outline(0.0, 49.3, 1.1, 2.5, 0.55, 5), 2.72, NIGHT_GLASS)
            },
        );
    }
}

/// Золотой шпиль с корабликом
fn add_spire_with_ship(mesh: &mut MeshBuilder) {
    mesh.at(-399.0, -176.0, 37.4);
    mesh.lathe(
        0.0,
        53.4,
        0.0,
        &[[1.9, 0.0], [1.6, 1.6], [0.24, 17.0], [0.14, 18.0]],
        11.0,
        LAMP_GOLD,
        LatheOptions { flat: true, ..LatheOptions::segments(8) },
    )
    .ball(0.0, 69.6, 0.0, [0.6, 0.6, 0.6], 11.0, LAMP_GOLD, 14)
    .ball(0.0, 70.6, 0.0, [0.3, 0.3, 0.3], 11.0, LAMP_GOLD, 14);
    mesh.plate([[-1.2, 71.5, 0.0], [-0.8, 70.9, 0.0], [0.9, 70.9, 0.0], [1.3, 71.8, 0.0]], 11.0, LAMP_GOLD)
        .plate([[-0.85, 71.6, 0.0], [-0.1, 71.6, 0.0], [-0.15, 73.2, 0.0], [-0.7, 73.0, 0.0]], 11.0, LAMP_GOLD)
        .plate([[0.0, 71.6, 0.0], [0.85, 71.6, 0.0], [0.7, 72.9, 0.0], [0.05, 73.3, 0.0]], 11.0, LAMP_GOLD)
        .bar([-0.05, 70.6, 0.0], [-0.05, 73.6, 0.0], 0.05, 11.0, LAMP_GOLD)
        .solid(0.0, 40.0, 0.1, 0.1);
}

/// Верх башни
pub fn add_spire(mesh: &mut MeshBuilder) {
    add_clock_dome(mesh);
    add_lantern(mesh);
    add_spire_with_ship(mesh);
}
