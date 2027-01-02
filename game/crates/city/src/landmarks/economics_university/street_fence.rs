use std::f64::consts::PI;

use crate::landmarks::facade_kit::arch_outline;
use shared::geometry::{LatheOptions, MeshBuilder, Polygon, SlabFaces, WallSlab, add_flat_polygon, add_wall_slab};
use shared::js;

use crate::landmarks::economics_university::bank_kit::{BANK_PLINTH, add_iron_railing};

/// Решётка между гранитными столбами с шарами
fn add_fence_spans(mesh: &mut MeshBuilder, side: f64) {
    let fence_end = if side > 0.0 { 60.7 } else { -59.9 };
    let span_count = 15.0;
    let fence_start = side * 4.75;
    let span_step = (fence_end - fence_start) / span_count;
    for i in 0..span_count as usize {
        let x = fence_start + i as f64 * span_step;
        let next_x = x + span_step;
        let left = js::min(x, next_x) + (if i != 0 || side < 0.0 { 0.3 } else { 0.0 });
        let right = js::max(x, next_x) - (if i != 0 || side > 0.0 { 0.3 } else { 0.0 });
        add_iron_railing(mesh, left, right, 0.42, 2.35, 0.0, 0.24);
        if i != 0 {
            mesh.block(x, 0.0, 0.0, 0.85, 0.5, 0.85, 2.0, BANK_PLINTH)
                .lathe(
                    x,
                    0.5,
                    0.0,
                    &[[0.33, 0.0], [0.3, 0.2], [0.27, 2.35], [0.34, 2.45], [0.42, 2.55], [0.42, 2.75], [0.2, 2.8], [0.12, 2.95]],
                    2.0,
                    BANK_PLINTH,
                    LatheOptions::segments(10),
                )
                .ball(x, 3.72, 0.0, [0.27, 0.27, 0.27], 2.0, BANK_PLINTH, 10);
        }
    }
    mesh.block((fence_start + fence_end) / 2.0, 0.0, 0.0, (fence_end - fence_start).abs(), 0.42, 0.5, 2.0, BANK_PLINTH);
    for share in [0.25, 0.75] {
        mesh.solid(fence_start + (fence_end - fence_start) * share, 0.0, (fence_end - fence_start).abs() / 2.0, 0.5);
    }
}

/// Пилон ворот с нишей и колонками и открытая створка
fn add_gate_pier(mesh: &mut MeshBuilder, side: f64) {
    let pier_x = side * 3.25;
    mesh.block(pier_x, 0.0, 0.0, 3.1, 0.6, 1.7, 2.0, BANK_PLINTH)
        .block(pier_x, 0.6, 0.0, 2.5, 2.9, 1.1, 2.0, BANK_PLINTH)
        .block(pier_x, 3.5, 0.0, 3.0, 0.75, 1.6, 2.0, BANK_PLINTH)
        .block(pier_x, 4.25, 0.0, 3.6, 0.22, 2.2, 2.0, BANK_PLINTH)
        .block(pier_x, 4.47, 0.0, 2.8, 0.3, 1.5, 2.0, BANK_PLINTH)
        .solid(pier_x, 0.0, 3.1, 1.7);
    for turn in [0.0, 180.0] {
        mesh.placed(pier_x, 0.0, turn * PI / 180.0, |mesh| {
            add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 1.0, 1.0, 2.0, 0.5, 8), 0.57, [98.0, 95.0, 90.0]).of(2.0));
            for column_x in [-1.02, 1.02] {
                mesh.lathe(
                    column_x,
                    0.6,
                    0.58,
                    &[[0.3, 0.0], [0.27, 0.12], [0.23, 2.5], [0.3, 2.65], [0.33, 2.9]],
                    2.0,
                    BANK_PLINTH,
                    LatheOptions::segments(10),
                );
            }
            for i in 0..9 {
                add_wall_slab(
                    mesh,
                    WallSlab::new(-1.44 + i as f64 * 0.36, 4.03, 0.18, 0.22, 0.78, 1.02, BANK_PLINTH)
                        .of(2.0)
                        .showing(SlabFaces::SIDES | SlabFaces::BOTTOM),
                );
            }
        });
    }
    mesh.placed(side * 1.68, -0.2, if side > 0.0 { -PI / 2.0 - 0.25 } else { PI / 2.0 + 0.25 }, |mesh| {
        add_iron_railing(mesh, if side > 0.0 { -1.6 } else { 0.0 }, if side > 0.0 { 0.0 } else { 1.6 }, 0.1, 2.6, 0.0, 0.2)
    });
}

/// Ограда двора вдоль Садовой с воротами посередине, строится в координатах комплекса
pub fn add_street_fence(mesh: &mut MeshBuilder) {
    for side in [-1.0, 1.0] {
        add_fence_spans(mesh, side);
        add_gate_pier(mesh, side);
    }
}
