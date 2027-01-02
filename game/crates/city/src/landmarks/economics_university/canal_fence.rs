use std::f64::consts::PI;

use shared::geometry::{ArchOptions, LatheOptions, MeshBuilder, SlabFaces, WallSlab, add_wall_slab};
use shared::js;
use shared::math::length2;

use crate::landmarks::economics_university::bank_kit::{
    BANK_GRANITE, BANK_OCHRE, BANK_PLINTH, BANK_ROOF, BANK_WHITE, BANK_YELLOW, WROUGHT_IRON, add_fan_gate, add_flat_strip,
    add_griffin_emblem, add_iron_arc, add_iron_railing,
};
use crate::landmarks::economics_university::campus::place_campus;

const LEFT_FENCE_PATH: [[f64; 2]; 6] =
    [[-7.9, -169.8], [-16.0, -171.4], [-25.5, -173.6], [-34.0, -174.9], [-46.0, -176.9], [-58.1, -178.5]];
const RIGHT_FENCE_PATH: [[f64; 2]; 7] =
    [[9.9, -169.8], [16.5, -169.9], [22.2, -170.7], [25.9, -172.1], [27.8, -173.1], [32.7, -176.5], [50.6, -191.1]];

const ARCH_WIDTH: f64 = 4.6;
const PIER_WIDTH: f64 = 1.9;

/// Ворота у Банковского моста: колонны, решётки, вывеска
fn add_colonnade_gate(mesh: &mut MeshBuilder) {
    place_campus(mesh, 1.0, -169.8, 180.0);
    let gate_half_width = 8.75;
    mesh.block(0.0, 4.05, -0.35, 2.0 * gate_half_width + 0.5, 0.65, 0.75, 15.0, [228.0, 204.0, 148.0])
        .block(0.0, 4.7, -0.35, 2.0 * gate_half_width + 0.9, 0.3, 1.2, 15.0, BANK_WHITE)
        .block(0.0, 5.0, -0.35, 2.0 * gate_half_width, 0.65, 0.6, 15.0, [228.0, 204.0, 148.0])
        .block(0.0, 5.65, -0.35, 7.6, 0.5, 0.62, 15.0, [228.0, 204.0, 148.0])
        .block(0.0, 6.15, -0.35, 7.9, 0.1, 0.8, 3.0, BANK_ROOF);
    for side in [-1.0, 1.0] {
        mesh.block(side * 6.35, 5.65, -0.35, 4.9, 0.08, 0.75, 3.0, BANK_ROOF);
    }
    mesh.inscription(
        "САНКТ-ПЕТЕРБУРГСКИЙ ГОСУДАРСТВЕННЫЙ ЭКОНОМИЧЕСКИЙ УНИВЕРСИТЕТ",
        [0.0, 4.21, 0.05],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        0.335,
        15.0,
        [150.0, 112.0, 62.0],
    );
    add_griffin_emblem(mesh, [0.0, 5.02, 0.0], 0.95, [190.0, 120.0, 50.0]);
    for i in 0..8 {
        mesh.lathe(
            -gate_half_width + i as f64 * 2.5,
            0.45,
            -0.35,
            &[[0.4, 0.0], [0.38, 0.1], [0.36, 1.4], [0.31, 3.15], [0.33, 3.2], [0.46, 3.4], [0.46, 3.6]],
            16.0,
            BANK_GRANITE,
            LatheOptions::segments(14),
        );
    }
    for i in 0..7 {
        let span_x = -gate_half_width + 1.25 + i as f64 * 2.5;
        if i != 3 {
            mesh.block(span_x, 0.0, -0.35, 2.5, 0.45, 0.95, 2.0, BANK_PLINTH).solid(span_x, -0.35, 2.5, 0.95);
            add_iron_railing(mesh, span_x - 0.9, span_x + 0.9, 0.5, 2.65, -0.35, 0.2);
            for i in 0..5 {
                add_iron_arc(mesh, [span_x - 0.72 + i as f64 * 0.36, 0.92, -0.33], 0.16, 0.0, 2.0 * PI, 6, 0.03);
            }
        }
    }
    for side in [-1.0, 1.0] {
        mesh.block(side * 1.05, 0.0, -0.35, 0.4, 0.45, 0.95, 2.0, BANK_PLINTH);
    }
    add_flat_strip(mesh, [-0.9, 3.2, -0.35], [0.9, 3.2, -0.35], 0.06, WROUGHT_IRON);
    for side in [-1.0, 1.0] {
        mesh.placed(side * 0.88, -0.7, if side > 0.0 { -PI / 2.0 - 0.2 } else { PI / 2.0 + 0.2 }, |mesh| {
            add_iron_railing(mesh, if side > 0.0 { -0.85 } else { 0.0 }, if side > 0.0 { 0.0 } else { 0.85 }, 0.08, 3.0, 0.0, 0.17)
        });
    }
}

/// Одна сторона ограды от ворот. Расстояния считаются вдоль ломаной.
struct Fence {
    path: Vec<[f64; 2]>,
    distances: Vec<f64>,
    /// Правая сторона идёт в обратную сторону, её секции развёрнуты.
    is_reversed: bool,
}

impl Fence {
    fn new(path: &[[f64; 2]], is_reversed: bool) -> Self {
        let mut distances = vec![0.0];
        for (i, pair) in path.windows(2).enumerate() {
            distances.push(distances[i] + length2(pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]));
        }
        Self { path: path.to_vec(), distances, is_reversed }
    }

    fn total_length(&self) -> f64 {
        self.distances[self.distances.len() - 1]
    }

    fn point_at(&self, distance: f64) -> [f64; 2] {
        let (path, distances) = (&self.path, &self.distances);
        let mut i = 0;
        while i < path.len() - 2 && distance > distances[i + 1] {
            i += 1;
        }
        let t = (distance - distances[i]) / (distances[i + 1] - distances[i]);
        [path[i][0] + (path[i + 1][0] - path[i][0]) * t, path[i][1] + (path[i + 1][1] - path[i][1]) * t]
    }

    /// Ставит сетку посередине отрезка ограды, отдаёт его длину.
    fn place(&self, mesh: &mut MeshBuilder, from: f64, to: f64) -> f64 {
        let (start, end) = (self.point_at(from), self.point_at(to));
        let heading = js::atan2(-(end[1] - start[1]), end[0] - start[0]) * 180.0 / PI;
        let turn = if self.is_reversed { heading + 180.0 } else { heading };
        place_campus(mesh, (start[0] + end[0]) / 2.0, (start[1] + end[1]) / 2.0, turn);
        length2(end[0] - start[0], end[1] - start[1])
    }

    fn add_blind_wall(&self, mesh: &mut MeshBuilder, from: f64, to: f64) {
        let span_length = self.place(mesh, from, to);
        mesh.block(0.0, 0.0, -0.35, span_length + 0.04, 0.95, 0.86, 15.0, BANK_YELLOW)
            .block(0.0, 0.95, -0.35, span_length + 0.04, 3.4, 0.8, 15.0, BANK_WHITE)
            .block(0.0, 4.35, -0.35, span_length + 0.25, 0.3, 1.15, 15.0, BANK_WHITE)
            .block(0.0, 4.65, -0.35, span_length + 0.25, 0.08, 1.3, 3.0, BANK_ROOF)
            .solid(0.0, -0.35, span_length, 0.8);
    }
}

/// Арка ограды: с решёткой или, посередине, с открытыми воротами
fn add_fence_arch(mesh: &mut MeshBuilder, span_length: f64, is_gate: bool) {
    let solid_count = mesh.solids.len();
    mesh.arch(
        0.0,
        0.0,
        -0.35,
        [span_length + 0.04, 4.35, 0.5],
        [3.9, 2.9],
        15.0,
        BANK_YELLOW,
        ArchOptions { trim: BANK_WHITE, ..ArchOptions::default() },
    );
    if !is_gate {
        mesh.solids.truncate(solid_count);
        mesh.solid(0.0, -0.35, span_length, 0.6);
        mesh.block(0.0, 0.0, -0.35, 3.9, 0.34, 0.62, 2.0, BANK_PLINTH);
        add_fan_gate(mesh, 0.0, -0.35, 1.95);
    } else {
        for side in [-1.0, 1.0] {
            mesh.placed(side * 1.9, -0.6, if side > 0.0 { -PI / 2.0 - 0.15 } else { PI / 2.0 + 0.15 }, |mesh| {
                add_iron_railing(mesh, if side > 0.0 { -1.8 } else { 0.0 }, if side > 0.0 { 0.0 } else { 1.8 }, 0.1, 1.9, 0.0, 0.2)
            });
        }
    }
    add_wall_slab(mesh, WallSlab::new(0.0, 2.95, 0.5, 1.4, -0.1, 0.1, BANK_WHITE));
    for side in [1.0, -1.0] {
        for y in [1.0, 1.6, 2.2, 2.8, 3.4] {
            add_wall_slab(
                mesh,
                WallSlab::new(side * (span_length / 2.0 - 0.1), y, if y < 2.3 { 0.2 } else { 0.8 }, 0.05, -0.1, -0.06, BANK_OCHRE)
                    .showing(SlabFaces::FRONT_ONLY),
            );
        }
    }
    mesh.block(0.0, 4.35, -0.35, span_length + 0.1, 0.3, 1.1, 15.0, BANK_WHITE).block(
        0.0,
        4.65,
        -0.35,
        span_length + 0.1,
        0.08,
        1.3,
        3.0,
        BANK_ROOF,
    );
}

/// Глухие стены и арки по очереди, третья арка с открытыми воротами.
fn add_arched_fence(mesh: &mut MeshBuilder, fence: &Fence, first_arch_center: f64) {
    let total_length = fence.total_length();
    let first_arch_start = first_arch_center - ARCH_WIDTH / 2.0 - 2.0 * (ARCH_WIDTH + PIER_WIDTH);
    fence.add_blind_wall(mesh, 0.0, first_arch_start);
    for i in 0.. {
        let arch_start = first_arch_start + f64::from(i) * (ARCH_WIDTH + PIER_WIDTH);
        let arch_end = arch_start + ARCH_WIDTH;
        if arch_end + 0.6 > total_length {
            fence.add_blind_wall(mesh, arch_start, total_length);
            break;
        }
        let span_length = fence.place(mesh, arch_start, arch_end);
        add_fence_arch(mesh, span_length, i == 2);
        fence.add_blind_wall(mesh, arch_end, js::min(arch_end + PIER_WIDTH, total_length));
        if arch_end + PIER_WIDTH >= total_length {
            break;
        }
    }
}

/// Ограда со стороны канала
pub fn add_canal_fence(mesh: &mut MeshBuilder) {
    add_colonnade_gate(mesh);
    add_arched_fence(mesh, &Fence::new(&LEFT_FENCE_PATH, false), 17.95);
    add_arched_fence(mesh, &Fence::new(&RIGHT_FENCE_PATH, true), 16.6);
}
