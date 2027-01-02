//! Двор дацана: ограда, ворота, львы, молитвенные барабаны и флажки.

use std::f64::consts::PI;

use shared::geometry::{LatticePanel, MeshBuilder, Rgb, WallSlab, add_wall_slab};
use shared::js::{cos, hypot, max, or, round, sin};
use shared::landmarks::statues::{LionOptions, add_lion};
use shared::landmarks::{Clearing, LocalDetail};

use super::kit::*;

const STREET_FENCE: [[f64; 2]; 5] = [[-3351.7, 4916.8], [-3335.4, 4915.4], [-3317.5, 4913.9], [-3317.8, 4976.2], [-3353.4, 4977.1]];
/// Внутренняя ограда, между кусками калитки.
const INNER_FENCES: [&[[f64; 2]]; 3] = [
    &[[-3353.4, 4977.1], [-3353.6, 4969.3], [-3350.2, 4970.0], [-3350.0, 4967.4]],
    &[[-3350.1, 4964.2], [-3350.8, 4941.4]],
    &[[-3350.7, 4938.4], [-3349.5, 4937.0], [-3351.7, 4916.8]],
];
/// Ряды молитвенных барабанов и сколько их.
const WHEEL_ROWS: [([[f64; 2]; 2], u32); 4] = [
    ([[-3323.4, 4925.2], [-3323.4, 4931.0]], 9),
    ([[-3347.7, 4925.1], [-3347.7, 4931.0]], 9),
    ([[-3331.2, 4921.4], [-3326.3, 4921.4]], 8),
    ([[-3343.3, 4921.6], [-3337.9, 4921.6]], 8),
];
const LIONS: [([f64; 2], f64); 2] = [([-3330.0, 4936.0], 1.0), ([-3343.0, 4936.0], -1.0)];

const GOLD: Rgb = [226.0, 168.0, 62.0];
const SAND: Rgb = [204.0, 164.0, 108.0];
const CREAM: Rgb = [232.0, 224.0, 206.0];
const PLINTH: Rgb = [176.0, 130.0, 116.0];
const BLUE: Rgb = [62.0, 96.0, 122.0];
const CRIMSON: Rgb = [150.0, 20.0, 30.0];
const ROOF: Rgb = [62.0, 54.0, 52.0];
const IRON: Rgb = [22.0, 24.0, 24.0];

fn build(mesh: &mut MeshBuilder, _: [f64; 2]) {
    const GATE_GAP: f64 = 4.7;
    for (i, pair) in STREET_FENCE.windows(2).enumerate() {
        let gaps = [[0.0, GATE_GAP], [GATE_GAP, 0.0], [0.0; 2], [0.0; 2]][i];
        add_stone_fence(mesh, pair[0], pair[1], gaps);
    }
    for pair in INNER_FENCES.iter().flat_map(|line| line.windows(2)) {
        add_iron_fence(mesh, pair[0], pair[1]);
    }
    add_gate(mesh);
    LIONS.into_iter().for_each(|(at, side)| add_guard_lion(mesh, at, side));
    for (row, count) in WHEEL_ROWS {
        add_prayer_wheels(mesh, row, count);
    }
    add_flags(mesh);
}

fn add_stone_fence(mesh: &mut MeshBuilder, start: [f64; 2], end: [f64; 2], [start_gap, end_gap]: [f64; 2]) {
    let length = place_along(mesh, start, end);
    let (start_x, end_x) = (-length / 2.0 + start_gap, length / 2.0 - end_gap);
    let wall = end_x - start_x;
    let center = (start_x + end_x) / 2.0;
    let sections = max(1.0, round(wall / 4.1));
    mesh.block(center, -0.3, 0.0, wall, 0.62, 0.34, PLASTER, PLINTH)
        .block(center, 0.32, 0.0, wall, 1.42, 0.26, PLASTER, SAND)
        .block(center, 1.74, 0.0, wall, 0.3, 0.32, PLASTER, [134.0, 58.0, 44.0])
        .block(center, 2.04, 0.0, wall, 0.07, 0.42, PLASTER, ROOF);
    for side in [1.0, -1.0] {
        let [from, to] = if side > 0.0 { [start_x, end_x] } else { [end_x, start_x] };
        let stripe = [[from, 1.76], [to, 1.76], [to, 1.83], [from, 1.83]]
            .map(|[x, y]| mesh.add_vertex([x, y, side * 0.166], [0.0, 0.0, side], PLASTER, BLUE, [x, y]));
        mesh.add_quad(stripe);
    }
    for i in 0..=sections as i32 {
        let x = start_x + (wall * f64::from(i)) / sections;
        mesh.block(x, -0.3, 0.0, 0.46, 2.66, 0.44, PLASTER, SAND).block(x, 2.36, 0.0, 0.56, 0.09, 0.54, PLASTER, ROOF);
        if f64::from(i) < sections {
            let right_x = x + wall / sections - 0.23;
            let panel = LatticePanel { left_x: x + 0.23, right_x, base_y: 2.11, z: 0.0, height: 0.6, pattern: 2, color: IRON };
            add_lattice_panel(mesh, panel);
        }
    }
}

fn add_iron_fence(mesh: &mut MeshBuilder, start: [f64; 2], end: [f64; 2]) {
    let length = place_along(mesh, start, end);
    mesh.block(0.0, -0.2, 0.0, length, 0.42, 0.3, PLASTER, PLINTH);
    let posts = max(1.0, round(length / 2.6));
    for i in (0..=posts as i32).map(f64::from) {
        mesh.block(-length / 2.0 + (length * i) / posts, 0.0, 0.0, 0.09, 2.1, 0.09, ROOF_COPPER, [24.0, 26.0, 26.0]);
    }
    let panel = LatticePanel { left_x: -length / 2.0, right_x: length / 2.0, base_y: 0.2, z: 0.0, height: 1.8, pattern: 0, color: IRON };
    add_lattice_panel(mesh, panel);
}

/// Ярус кровли ворот: пояса один шире другого.
fn add_roof_tier(mesh: &mut MeshBuilder, [x, y]: [f64; 2], [width, depth]: [f64; 2]) {
    for (shift, height, extra, color) in [
        (0.0, 0.12, 0.16, BLUE),
        (0.12, 0.62, 0.0, [122.0, 48.0, 40.0]),
        (0.74, 0.1, 0.2, CREAM),
        (0.84, 0.12, 0.36, BLUE),
        (0.96, 0.12, 0.56, ROOF),
    ] {
        mesh.block(x, y + shift, 0.0, width + extra, height, depth + extra, PLASTER, color);
    }
}

fn add_gate(mesh: &mut MeshBuilder) {
    mesh.at(-3335.4, 4915.4, -4.8);
    for side in [1.0, -1.0] {
        mesh.block(side * 1.95, -0.3, 0.0, 0.7, 0.7, 0.72, PLASTER, PLINTH)
            .block(side * 1.95, 0.4, 0.0, 0.66, 3.0, 0.66, PLASTER, CREAM)
            .block(side * 4.4, -0.3, 0.0, 0.5, 0.6, 0.5, PLASTER, PLINTH)
            .block(side * 4.4, 0.3, 0.0, 0.46, 2.1, 0.46, PLASTER, CREAM)
            .block(side * 3.23, 2.05, 0.0, 1.9, 0.35, 0.42, PLASTER, CREAM);
        add_roof_tier(mesh, [side * 3.33, 2.4], [2.6, 0.62]);
        mesh.block(side * 2.52, 0.0, 0.0, 0.5, 2.06, 0.4, PLASTER, CREAM);
        for (y, height) in [(0.12, 1.02), (1.9, 0.12)] {
            add_wall_slab(mesh, WallSlab::new(side * 3.47, y, 1.36, height, -0.03, 0.03, CRIMSON).showing(FRONT_AND_TOP));
        }
        let (left_x, right_x) = (side * 3.47 - 0.68, side * 3.47 + 0.68);
        add_lattice_panel(mesh, LatticePanel { left_x, right_x, base_y: 1.12, z: 0.0, height: 0.8, pattern: 0, color: GOLD });
    }
    add_roof_tier(mesh, [0.0, 3.4], [4.5, 0.86]);
    mesh.block(0.0, 3.3, 0.0, 4.56, 0.12, 0.7, PLASTER, CREAM).block(0.0, 3.56, 0.0, 3.9, 0.5, 0.98, PLASTER, [86.0, 34.0, 30.0]);
    for side in [1.0, -1.0] {
        mesh.inscription("ДАЦАН ГУНЗЭЧОЙНЭЙ", [0.0, 3.68, side * 0.5], [side, 0.0, 0.0], [0.0, 0.0, side], 0.27, GILT, GOLD);
    }
    for side in [1.0, -1.0] {
        add_gate_leaf(mesh, side * 1.56);
    }
    mesh.block(0.0, 2.62, 0.0, 3.24, 0.08, 0.08, PAINTED_METAL, CRIMSON);
    add_lattice_panel(mesh, LatticePanel { left_x: -1.62, right_x: 1.62, base_y: 2.7, z: 0.0, height: 0.6, pattern: 2, color: GOLD });
}

/// Раскрытая створка с колесом.
fn add_gate_leaf(mesh: &mut MeshBuilder, x: f64) {
    const Z: f64 = -1.62 / 2.0 - 0.1;
    mesh.block(x, 0.1, Z, 0.07, 1.05, 1.56, PAINTED_METAL, CRIMSON).block(x, 2.5, Z, 0.07, 0.1, 1.56, PAINTED_METAL, CRIMSON);
    for edge in [-0.78, 0.78] {
        mesh.block(x, 0.1, Z + edge, 0.08, 2.5, 0.08, PAINTED_METAL, CRIMSON);
    }
    for radius in [0.62, 0.4, 0.16] {
        let ring: [[f64; 4]; 17] = std::array::from_fn(|i| {
            let angle = (i as f64 * PI) / 8.0;
            [x, 1.82 + sin(angle) * radius, Z + cos(angle) * radius, 0.022]
        });
        let options = shared::geometry::TubeOptions { starts_from_x: true, ..tube_of(4, Some(1)) };
        mesh.tube(&ring, PAINTED_METAL, GOLD, options);
    }
    for spoke in 0..8 {
        let angle = (f64::from(spoke) * PI) / 4.0 + 0.39;
        let at = |radius: f64| [x, 1.82 + sin(angle) * radius, Z + cos(angle) * radius];
        mesh.bar(at(0.16), at(0.62), 0.016, PAINTED_METAL, GOLD);
    }
}

fn add_guard_lion(mesh: &mut MeshBuilder, [x, y]: [f64; 2], side: f64) {
    const STONE: Rgb = [142.0, 116.0, 110.0];
    const PEDESTAL: Rgb = [128.0, 94.0, 90.0];
    mesh.at(x, y, 1.5)
        .block(0.0, -0.2, 0.0, 1.5, 0.4, 1.7, GRANITE, PEDESTAL)
        .block(0.0, 0.2, 0.0, 1.1, 1.1, 1.36, RED_GRANITE, PEDESTAL)
        .block(0.0, 1.3, 0.0, 1.24, 0.26, 1.5, RED_GRANITE, PEDESTAL);
    for i in (0..5).map(f64::from) {
        add_wall_slab(mesh, WallSlab::new(-0.46 + i * 0.23, 1.37, 0.14, 0.11, 0.74, 0.758, [196.0, 170.0, 160.0]));
    }
    add_wall_slab(mesh, WallSlab::new(0.0, 0.36, 0.78, 0.8, 0.67, 0.686, [168.0, 140.0, 96.0]));
    add_wall_slab(mesh, WallSlab::new(0.0, 0.4, 0.72, 0.72, 0.68, 0.692, PEDESTAL));
    mesh.at(x, y, 1.5 - 90.0);
    add_lion(mesh, [0.0, 1.56, 0.0], 1.36, 0.0, GRANITE, STONE, LionOptions::default());
    mesh.ball(0.5, 1.72, side * 0.17, [0.17; 3], GRANITE, STONE, 10);
}

fn add_prayer_wheels(mesh: &mut MeshBuilder, [start, end]: [[f64; 2]; 2], count: u32) {
    const FRAME: Rgb = [162.0, 30.0, 38.0];
    let length = place_along(mesh, start, end);
    for post in (0..=2).map(f64::from) {
        for z in [-0.34, 0.34] {
            mesh.block(-length / 2.0 + (length * post) / 2.0, 0.0, z, 0.13, 2.3, 0.13, PLASTER, FRAME);
        }
    }
    for y in [0.62, 1.72] {
        for z in [-0.34, 0.34] {
            mesh.block(0.0, y, z, length, 0.1, 0.09, PLASTER, FRAME);
        }
    }
    let half = length / 2.0;
    for side in [1.0, -1.0] {
        for (under, up) in [(0.0, 1.0), (1.0, -1.0)] {
            let (low, high) = (2.24 - under * 0.05, 2.72 - under * 0.05);
            let corners =
                [[-half - 0.35, low, side * 0.8], [half + 0.35, low, side * 0.8], [half + 0.35, high, 0.0], [-half - 0.35, high, 0.0]];
            mesh.face(corners, [0.0, up, side * 0.5], PLASTER, [104.0, 44.0, 40.0]);
        }
    }
    for i in 0..count {
        let x = -half + ((f64::from(i) + 0.5) * length) / f64::from(count);
        add_turned(mesh, [x, 0.7, 0.0], &[[0.05, 0.0], [0.2, 0.02], [0.21, 0.1], [0.19, 0.13]], PLASTER, GOLD, 10);
        add_turned(mesh, [x, 0.83, 0.0], &[[0.19, 0.0], [0.19, 0.56]], PLASTER, [182.0, 22.0, 30.0], 10);
        let cap = [[0.2, 0.0], [0.22, 0.05], [0.2, 0.12], [0.1, 0.2], [0.03, 0.26]];
        add_turned(mesh, [x, 1.39, 0.0], &cap, PLASTER, GOLD, 10);
        for side in [1.0, -1.0] {
            let plate = WallSlab::new(x, 0.98, 0.1, 0.26, side * 0.196 - 0.006, side * 0.196 + 0.006, GOLD);
            add_wall_slab(mesh, plate.showing(FRONT_AND_TOP));
        }
    }
}

/// Верёвки с флажками: концы и провис.
const ROPES: [([[f64; 3]; 2], f64); 6] = [
    ([[-3335.4 + 2.2, 4915.6, 4.4], [-3336.0 + 6.2, 4937.0, 6.4]], 1.0),
    ([[-3335.4 - 2.2, 4915.6, 4.4], [-3336.0 - 6.2, 4937.0, 6.4]], 1.0),
    ([[-3318.2, 4920.0, 3.0], [-3330.6, 4937.0, 6.2]], 0.9),
    ([[-3350.6, 4920.0, 3.0], [-3341.8, 4937.0, 6.2]], 0.9),
    ([[-3349.2, 4924.5, 2.9], [-3338.0, 4915.4, 3.9]], 0.6),
    ([[-3322.6, 4924.5, 2.9], [-3332.6, 4915.2, 3.9]], 0.6),
];

fn add_flags(mesh: &mut MeshBuilder) {
    const COLORS: [Rgb; 5] = [[44.0, 92.0, 186.0], [236.0, 234.0, 226.0], [196.0, 40.0, 42.0], [56.0, 140.0, 72.0], [232.0, 190.0, 52.0]];
    mesh.at(0.0, 0.0, 0.0);
    for ([start, end], sag) in ROPES {
        let count = round(distance([start[0], start[1]], [end[0], end[1]]) / 0.42);
        let rope: Vec<[f64; 3]> = (0..=count as i32)
            .map(|i| {
                let t = f64::from(i) / count;
                [
                    start[0] + (end[0] - start[0]) * t,
                    start[2] + (end[2] - start[2]) * t - sag * 4.0 * t * (1.0 - t),
                    -(start[1] + (end[1] - start[1]) * t),
                ]
            })
            .collect();
        let last = rope.len() - 1;
        for i in (0..last).step_by(4) {
            mesh.bar(rope[i], rope[last.min(i + 4)], 0.008, DARK_METAL, [120.0, 116.0, 108.0]);
        }
        for (i, pair) in rope.windows(2).enumerate() {
            add_flag(mesh, [pair[0], pair[1]], COLORS[i % 5], 0.05 + 0.07 * sin(i as f64 * 2.4));
        }
    }
}

/// Флажок свисает с куска верёвки и чуть отклонён ветром.
fn add_flag(mesh: &mut MeshBuilder, [start, end]: [[f64; 3]; 2], color: Rgb, sway: f64) {
    const DROP: f64 = 0.32;
    let along: [f64; 3] = std::array::from_fn(|axis| end[axis] - start[axis]);
    let [from, to] = [0.1, 0.9].map(|part| [0, 1, 2].map(|axis| start[axis] + along[axis] * part));
    let length = or(hypot(&[along[0], along[2]]), 1.0);
    let drop = [(-along[2] / length) * sway, -DROP, (along[0] / length) * sway];
    let corners = [
        [from[0] + drop[0], from[1] + drop[1], from[2] + drop[2]],
        [to[0] + drop[0] * 0.6, to[1] + drop[1], to[2] + drop[2] * 0.6],
        to,
        from,
    ];
    mesh.plate(corners, PLASTER, color);
}

pub fn detail() -> LocalDetail {
    LocalDetail { x: -3335.0, y: 4945.0, radius: 45.0, visible_from: [150.0, 230.0, 300.0], build }
}

pub fn clearings() -> [Clearing; 8] {
    [
        Clearing { wire_radius: Some(14.0), ..Clearing::new(-3335.4, 4918.0, 3.4) },
        Clearing::new(-3335.0, 4911.6, 3.2),
        Clearing::new(-3323.4, 4928.0, 3.4),
        Clearing::new(-3347.7, 4928.0, 3.4),
        Clearing::new(-3328.7, 4921.4, 2.8),
        Clearing::new(-3340.6, 4921.6, 2.8),
        Clearing::new(-3330.0, 4936.0, 2.2),
        Clearing::new(-3343.0, 4936.0, 2.2),
    ]
}

/// Двор дворца в Стрельне.
pub fn strelna_clearings() -> [Clearing; 12] {
    [
        [-14356.0, -9528.0, 31.0],
        [-14392.0, -9522.0, 15.0],
        [-14322.0, -9528.0, 13.0],
        [-14415.0, -9467.0, 12.0],
        [-14392.0, -9463.0, 12.0],
        [-14370.0, -9462.0, 12.0],
        [-14348.0, -9464.0, 12.0],
        [-14326.0, -9466.0, 12.0],
        [-14304.0, -9470.0, 13.0],
        [-14285.0, -9490.0, 12.0],
        [-14428.0, -9495.0, 12.0],
        [-14300.0, -9525.0, 13.0],
    ]
    .map(|[x, y, radius]| Clearing::new(x, y, radius))
}

pub fn walls() -> Vec<[f64; 4]> {
    let mut walls = Vec::new();
    let mut add_line = |line: &[[f64; 2]]| walls.extend(line.windows(2).map(|pair| [pair[0][0], pair[0][1], pair[1][0], pair[1][1]]));
    add_line(&[STREET_FENCE[0], [-3339.98, 4915.79]]);
    add_line(&[[-3338.8, 4915.7], [-3337.0, 4915.55]]);
    add_line(&[[-3333.8, 4915.25], [-3332.0, 4915.1]]);
    add_line(&[[-3330.82, 4915.0], STREET_FENCE[2], STREET_FENCE[3], STREET_FENCE[4]]);
    INNER_FENCES.into_iter().for_each(&mut add_line);
    for ([x, y], _) in LIONS {
        const HALF: f64 = 0.75;
        add_line(&[[x - HALF, y - HALF], [x + HALF, y - HALF], [x + HALF, y + HALF], [x - HALF, y + HALF], [x - HALF, y - HALF]]);
    }
    for (row, _) in WHEEL_ROWS {
        add_line(&row);
    }
    walls
}
