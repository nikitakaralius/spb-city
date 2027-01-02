//! Мелочи Петропавловской крепости: ворота, зайцы, мостки по крыше, вертолётные площадки, спускаемые аппараты.

use std::f64::consts::PI;

use shared::geometry::{ArchOptions, MeshBuilder, Polygon, Rgb, SlabFaces, TubeOptions, WallSlab, add_flat_polygon, add_wall_slab};
use shared::js::{self, cos, round, sin};
use shared::landmarks::statues::{RoofFigure, add_double_eagle, add_roof_figure};
use shared::landmarks::{Clearing, LocalDetail, extrude_outline};

use super::kit::*;

fn curved_pediment(left: f64, right: f64, base: f64, rise: f64) -> Vec<[f64; 2]> {
    const SEGMENTS: u32 = 10;
    let (center, half_width) = ((left + right) / 2.0, (right - left) / 2.0);
    let arc = (0..=SEGMENTS).map(|i| {
        let t = 1.0 - (2.0 * f64::from(i)) / f64::from(SEGMENTS);
        [center + t * half_width, base + rise * 0.12 + (1.0 - t * t) * rise * 0.88]
    });
    [[left, base], [right, base]].into_iter().chain(arc).collect()
}

const GATE_WALL: Rgb = [226.0, 214.0, 180.0];
const GATE_TRIM: Rgb = [210.0, 196.0, 160.0];
const RELIEF_BACK: Rgb = [74.0, 54.0, 46.0];
const RELIEF: Rgb = [98.0, 74.0, 62.0];
const LIGHT_RELIEF: Rgb = [112.0, 86.0, 72.0];
const GATE_ROOF: Rgb = [40.0, 42.0, 46.0];

/// Петровские ворота с орлом и барельефом.
fn build_petrovsky_gate(mesh: &mut MeshBuilder, _: [f64; 2]) {
    place_along(mesh, [255.8, 1303.0], [250.8, 1319.2]);
    let arch = ArchOptions { trim: GATE_TRIM, inner: Some([92.0, 74.0, 64.0]) };
    mesh.arch(0.0, 0.0, 0.98, [9.1, 9.1, 0.5], [4.5, 6.5], PLASTER, GATE_WALL, arch);
    let doors = ArchOptions { trim: [84.0, 64.0, 56.0], inner: None };
    mesh.arch(0.0, 0.0, 0.76, [4.6, 6.6, 0.06], [3.5, 3.7], PLASTER, [70.0, 52.0, 46.0], doors);
    for side in [1.0, -1.0] {
        add_gate_wing(mesh, side);
    }
    add_slab(mesh, [0.0, 9.1], [9.1, 1.1], [0.6, 1.24], GATE_WALL, FRONT_AND_TOP);
    for side in [1.0, -1.0] {
        add_slab(mesh, [side * 6.42, 9.1], [4.24, 1.1], [-0.6, 0.56], GATE_WALL, ALL_FACES);
    }
    extrude_outline(mesh, &[[-4.3, 10.2], [4.3, 10.2], [4.3, 14.4], [-4.3, 14.4]], [-0.9, 1.16], PLASTER, GATE_WALL);
    for side in [1.0, -1.0] {
        add_gate_volute(mesh, side);
    }
    add_gate_pediment(mesh);
    add_gate_relief(mesh);
    add_gate_eagle(mesh);
    for side in [1.0, -1.0] {
        let (x, z, iron) = (side * 9.1, 2.2, [34.0, 62.0, 50.0]);
        let post = [[0.24, 0.0], [0.24, 0.3], [0.12, 0.6], [0.07, 1.0], [0.06, 3.0], [0.14, 3.15]];
        add_turned(mesh, [x, 0.0, z], &post, DARK_METAL, iron, 8);
        let lantern = [[0.12, 0.0], [0.24, 0.62], [0.27, 0.66], [0.05, 0.92], [0.02, 1.1]];
        add_turned(mesh, [x, 3.2, z], &lantern, DARK_METAL, iron, 6);
    }
}

fn add_gate_wing(mesh: &mut MeshBuilder, side: f64) {
    const PILASTERS: [[f64; 2]; 2] = [[3.35, 1.24], [7.55, 0.52]];
    add_slab(mesh, [side * 6.42, 0.0], [4.24, 9.1], [0.04, 0.52], GATE_WALL, FRONT_AND_TOP);
    add_slab(mesh, [side * 5.4, 0.0], [6.6, 1.5], [0.04, 0.86], GATE_TRIM, FRONT_AND_TOP);
    add_slab(mesh, [side * 5.4, 1.5], [6.7, 0.16], [0.04, 0.96], GATE_WALL, FRONT_AND_TOP);
    for [x, z] in PILASTERS {
        for i in 0..9 {
            let color = if i & 1 == 1 { GATE_TRIM } else { GATE_WALL };
            add_slab(mesh, [side * x, 1.66 + f64::from(i) * 0.8], [1.5, 0.66], [z - 0.1, z + 0.34], color, ALL_FACES);
        }
    }
    for [x, z] in PILASTERS {
        for (y, width, height, front, color) in [
            (8.86, 1.7, 0.3, 0.46, GATE_WALL),
            (9.16, 1.9, 0.62, 0.58, GATE_WALL),
            (9.78, 2.3, 0.34, 0.86, GATE_TRIM),
            (10.12, 2.4, 0.07, 0.92, GATE_ROOF),
        ] {
            add_slab(mesh, [side * x, y], [width, height], [z - 0.1, z + front], color, ALL_FACES);
        }
    }
    let center = side * 5.42;
    let mut niche = vec![[center - 0.72, 2.2], [center + 0.72, 2.2]];
    niche.extend((0..=8).map(|i| {
        let angle = (f64::from(i) * PI) / 8.0;
        [center + cos(angle) * 0.72, 5.0 + sin(angle) * 0.72]
    }));
    add_flat_polygon(mesh, Polygon::new(&niche, 0.56, [104.0, 92.0, 78.0]));
    add_slab(mesh, [center, 1.95], [1.7, 0.25], [0.5, 0.92], GATE_WALL, ALL_FACES);
    let figure = RoofFigure { variant: if side > 0.0 { 0 } else { 1 }, ..RoofFigure::default() };
    add_roof_figure(mesh, [center, 2.2, 0.78], 1.62, PLASTER, [118.0, 74.0, 54.0], figure);
    for i in 0..7 {
        let angle = ((f64::from(i) + 0.5) * PI) / 7.0;
        let at = |radius: f64| [center + cos(angle) * radius, 5.0 + sin(angle) * radius, 0.6];
        mesh.bar(at(0.74), at(0.98), 0.13, PLASTER, GATE_TRIM);
    }
}

fn add_gate_volute(mesh: &mut MeshBuilder, side: f64) {
    const VOLUTE: [[f64; 2]; 10] = [
        [4.25, 10.2],
        [8.5, 10.2],
        [8.66, 11.1],
        [8.45, 11.9],
        [7.8, 12.3],
        [7.0, 12.2],
        [6.2, 12.25],
        [5.4, 12.75],
        [4.7, 13.6],
        [4.25, 14.1],
    ];
    let mut outline = VOLUTE.map(|[x, y]| [x * side, y]);
    if side < 0.0 {
        outline[1..].reverse();
    }
    extrude_outline(mesh, &outline, [-0.5, 0.62], PLASTER, GATE_WALL);
    for pair in VOLUTE[1..].windows(2) {
        let [from, to] = [pair[0], pair[1]].map(|[x, y]| [x * side, y, 0.62]);
        mesh.bar(from, to, 0.1, PLASTER, GATE_TRIM);
    }
    let curl: [[f64; 5]; 15] = std::array::from_fn(|i| {
        let angle = 1.2 - i as f64 * 0.72;
        let radius = 0.72 - i as f64 * 0.045;
        [side * (7.86 + cos(angle) * radius), 11.5 + sin(angle) * radius, 0.68, 0.07, 0.07]
    });
    mesh.tube(&curl, PLASTER, GATE_TRIM, TubeOptions { starts_from_x: true, ..tube_of(4, Some(1)) });
    let panel = if side > 0.0 {
        [[4.6, 10.5], [6.6, 10.5], [6.4, 11.6], [5.6, 11.9], [4.6, 12.6]]
    } else {
        [[-4.6, 10.5], [-4.6, 12.6], [-5.6, 11.9], [-6.4, 11.6], [-6.6, 10.5]]
    };
    add_flat_polygon(mesh, Polygon::new(&panel, 0.66, RELIEF_BACK));
    for [x, y, radius] in [[5.1, 11.0, 0.4], [5.9, 11.0, 0.36], [5.2, 11.7, 0.34]] {
        add_relief(mesh, [side * x, y, 0.68], [radius, radius * 0.9], RELIEF, 0.14, 8);
    }
    for i in 0..5 {
        let color = if i & 1 == 1 { GATE_TRIM } else { GATE_WALL };
        add_slab(mesh, [side * 3.72, 10.25 + f64::from(i) * 0.68], [1.0, 0.56], [1.1, 1.42], color, ALL_FACES);
    }
    add_slab(mesh, [side * 3.72, 13.6], [1.16, 0.5], [1.1, 1.5], GATE_TRIM, ALL_FACES);
}

fn add_gate_pediment(mesh: &mut MeshBuilder) {
    add_slab(mesh, [0.0, 14.1], [8.9, 0.5], [-0.9, 1.5], GATE_WALL, ALL_FACES);
    add_slab(mesh, [0.0, 14.6], [9.3, 0.22], [-0.9, 1.7], GATE_TRIM, ALL_FACES);
    extrude_outline(mesh, &curved_pediment(-4.55, 4.55, 14.82, 2.1), [-0.9, 1.36], PLASTER, GATE_WALL);
    for pair in curved_pediment(-4.75, 4.75, 14.86, 2.3)[2..].windows(2) {
        let [[x0, y0], [x1, y1]] = [pair[0], pair[1]];
        for (offset, height, z, color) in [(-0.3, 0.34, 1.66, GATE_TRIM), (0.04, 0.1, 1.8, GATE_ROOF)] {
            let [top0, top1] = [y0 + offset + height, y1 + offset + height];
            let [low0, low1] = [y0 + offset, y1 + offset];
            mesh.face([[x0, top0, z], [x1, top1, z], [x1, top1, -1.0], [x0, top0, -1.0]], [0.0, 1.0, 0.0], PLASTER, color)
                .face([[x0, low0, z], [x1, low1, z], [x1, top1, z], [x0, top0, z]], [0.0, 0.0, 1.0], PLASTER, color)
                .face([[x0, low0, z], [x1, low1, z], [x1, low1, 1.2], [x0, low0, 1.2]], [0.0, -1.0, 0.0], PLASTER, color);
        }
    }
}

/// Низвержение Симона волхва: фигуры и облака над аркой.
fn add_gate_relief(mesh: &mut MeshBuilder) {
    add_slab(mesh, [0.0, 10.42], [5.5, 3.56], [1.16, 1.24], [58.0, 42.0, 36.0], FRONT_AND_TOP);
    add_slab(mesh, [0.0, 10.5], [5.34, 3.4], [1.2, 1.25], RELIEF_BACK, WITH_SIDES);
    add_flat_polygon(mesh, Polygon::new(&curved_pediment(-3.4, 3.4, 14.95, 1.5), 1.4, RELIEF_BACK));
    for i in 0..14 {
        let side = if i & 1 == 1 { 1.0 } else { -1.0 };
        let x = side * (0.95 + f64::from(i >> 1) * 0.27);
        let y = 10.55 + f64::from(i % 4) * 0.06;
        let height = 0.95 + f64::from((i * 7) % 5) * 0.09;
        add_relief(mesh, [x, y + height * 0.4, 1.25], [0.17, height * 0.44], RELIEF, 0.16, 8);
        add_relief(mesh, [x + side * 0.03, y + height * 0.98, 1.27], [0.1, 0.12], LIGHT_RELIEF, 0.14, 7);
    }
    for i in (0..13).map(f64::from) {
        add_relief(mesh, [-2.4 + i * 0.4, 13.35 + 0.22 * sin(i * 2.1), 1.25], [0.3, 0.24], RELIEF, 0.12, 8);
    }
    add_relief(mesh, [0.0, 12.7, 1.25], [0.2, 0.42], RELIEF, 0.16, 8);
    add_relief(mesh, [0.1, 12.2, 1.27], [0.1, 0.11], LIGHT_RELIEF, 0.12, 7);
    for i in 0..6 {
        add_relief(mesh, [-0.5 + f64::from(i) * 0.2, 10.68 + f64::from(i % 2) * 0.12, 1.25], [0.13, 0.1], RELIEF, 0.1, 6);
    }
    add_slab(mesh, [0.0, 10.85], [0.5, 0.4], [1.25, 1.3], RELIEF, ALL_FACES);
    add_relief(mesh, [0.0, 11.35, 1.26], [0.16, 0.16], RELIEF, 0.1, 8);
    for i in (0..9).map(f64::from) {
        let y = 15.3 + (1.0 - js::pow(i / 4.0 - 1.0, 2.0)) * 0.55;
        add_relief(mesh, [-2.4 + i * 0.6, y, 1.41], [0.32, 0.26], RELIEF, 0.16, 8);
    }
}

fn add_gate_eagle(mesh: &mut MeshBuilder) {
    const GOLD: Rgb = [214.0, 160.0, 60.0];
    add_double_eagle(mesh, [0.0, 6.75, 1.32], 2.7, PLASTER, GATE_ROOF);
    for [x, y, size] in [[0.0, 9.75, 0.5], [-0.42, 9.38, 0.3], [0.42, 9.38, 0.3]] {
        let crown = [[size * 0.5, 0.0], [size * 0.62, size * 0.3], [size * 0.5, size * 0.75], [size * 0.1, size * 0.95], [size * 0.08, size * 1.25]];
        add_turned(mesh, [x, y, 1.42], &crown, GILT, GOLD, 9);
    }
    add_relief(mesh, [0.0, 8.1, 1.72], [0.42, 0.52], GOLD, 0.12, 12);
    add_relief(mesh, [0.0, 8.1, 1.78], [0.34, 0.43], [170.0, 24.0, 34.0], 0.12, 12);
    mesh.bar([-1.25, 8.2, 1.7], [-0.6, 7.2, 1.7], 0.05, GILT, GOLD).ball(0.95, 7.4, 1.7, [0.24; 3], GILT, GOLD, 9);
}

/// Иоанновские ворота с надписью 1740 года.
fn build_ioannovsky_gate(mesh: &mut MeshBuilder, _: [f64; 2]) {
    const WALL: Rgb = [232.0, 230.0, 222.0];
    const RECESS: Rgb = [120.0, 122.0, 124.0];
    const INNER: Rgb = [214.0, 212.0, 206.0];
    place_along(mesh, [345.0, 1374.8], [334.8, 1379.2]);
    mesh.arch(0.0, 0.0, -1.95, [9.5, 8.9, 3.7], [4.1, 5.7], PLASTER, WALL, ArchOptions { trim: WALL, inner: Some(INNER) });
    let doors = ArchOptions { trim: [84.0, 50.0, 46.0], inner: None };
    mesh.arch(0.0, 0.0, -3.4, [4.2, 5.8, 0.1], [3.5, 3.7], PLASTER, [96.0, 50.0, 46.0], doors);
    for side in [1.0, -1.0] {
        add_wall_slab(mesh, WallSlab::new(side * 3.6, 0.0, 2.9, 0.7, -0.1, 0.5, RECESS).of(GRANITE));
        for x in [2.75, 4.45] {
            for i in 0..6 {
                let course = f64::from(i) * 0.92;
                add_slab(mesh, [side * x, 0.7 + course], [1.06, 0.66], [-0.1, 0.44], WALL, ALL_FACES);
                if i < 5 {
                    add_slab(mesh, [side * x, 1.36 + course], [0.98, 0.26], [-0.1, 0.3], RECESS, WITH_SIDES);
                }
            }
        }
        for x in [2.75, 4.45] {
            add_slab(mesh, [side * x, 6.0], [1.2, 0.36], [-0.1, 0.5], WALL, ALL_FACES);
        }
        for i in (0..5).map(f64::from) {
            add_slab(mesh, [side * 4.76, 1.36 + i * 0.92], [0.1, 0.26], [-3.8, -0.05], RECESS, SlabFaces::TOP);
        }
        add_sentry_stripes(mesh, side, WALL);
    }
    for i in 0..9 {
        let angle = ((f64::from(i) + 0.5) * PI) / 9.0;
        let at = |radius: f64, z: f64| [cos(angle) * radius, 3.65 + sin(angle) * radius, z];
        mesh.bar(at(2.1, 0.02), at(2.75, 0.1), 0.2, PLASTER, if i & 1 == 1 { WALL } else { INNER });
    }
    mesh.inscription("1740 ГОДА", [0.0, 6.55, 0.06], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.36, PLASTER, [40.0, 42.0, 44.0]);
    add_slab(mesh, [0.0, 7.05], [10.1, 0.24], [-3.8, 0.52], WALL, ALL_FACES);
    add_slab(mesh, [0.0, 7.3], [9.9, 0.95], [-3.8, 0.3], WALL, ALL_FACES);
    for i in (0..11).map(f64::from) {
        add_slab(mesh, [-4.45 + i * 0.89, 7.42], [0.5, 0.7], [0.3, 0.33], RECESS, WITH_SIDES);
    }
    add_slab(mesh, [0.0, 8.25], [10.9, 0.3], [-3.9, 0.95], WALL, ALL_FACES);
    add_slab(mesh, [0.0, 8.55], [11.2, 0.2], [-3.9, 1.1], WALL, ALL_FACES);
    extrude_outline(mesh, &[[-5.3, 8.75], [5.3, 8.75], [0.0, 11.4]], [-3.8, 0.42], PLASTER, WALL);
    for side in [1.0, -1.0] {
        mesh.face(
            [[side * 5.75, 8.72, 1.15], [0.0, 11.62, 1.15], [0.0, 11.62, -4.0], [side * 5.75, 8.72, -4.0]],
            [side * 0.4, 1.0, 0.0],
            PLASTER,
            [92.0, 98.0, 98.0],
        )
        .face(
            [[side * 5.6, 8.75, 1.1], [side * 4.9, 8.75, 1.1], [0.0, 11.2, 1.1], [0.0, 11.58, 1.1]],
            [0.0, 0.0, 1.0],
            PLASTER,
            WALL,
        )
        .face(
            [[side * 4.9, 8.75, 1.1], [0.0, 11.2, 1.1], [0.0, 11.2, 0.42], [side * 4.9, 8.75, 0.42]],
            [-side * 0.4, -1.0, 0.0],
            PLASTER,
            [200.0, 198.0, 190.0],
        );
    }
    add_gate_trophy(mesh);
}

/// Косые полосы караульной будки внутри арки.
fn add_sentry_stripes(mesh: &mut MeshBuilder, side: f64, white: Rgb) {
    const SLOPE: f64 = 1.1;
    const BLACK: Rgb = [30.0, 30.0, 32.0];
    let x = side * 1.98;
    mesh.block(side * 2.02, 0.05, -1.55, 0.06, 5.0, 1.9, PLASTER, [150.0, 34.0, 34.0]);
    for i in 0..13 {
        let start = 0.1 + f64::from(i) * 0.4;
        let end = start + 0.2;
        if end + SLOPE > 5.02 {
            continue;
        }
        for (low, high, color) in [(start, end, white), (end, end + 0.17, BLACK)] {
            mesh.face(
                [[x, low, -0.65], [x, high, -0.65], [x, high + SLOPE, -2.45], [x, low + SLOPE, -2.45]],
                [-side, 0.0, 0.0],
                PLASTER,
                color,
            );
        }
    }
}

fn add_gate_trophy(mesh: &mut MeshBuilder) {
    const TROPHY: Rgb = [44.0, 58.0, 54.0];
    for i in 0..13 {
        let angle = ((f64::from(i) + 0.5) * PI) / 13.0;
        let length = (0.75 + 0.25 * sin(angle)) * (0.9 + 1.2 * cos(angle).abs() * 0.6 + f64::from(i & 1) * 0.15);
        let tip = [cos(angle) * length * 1.75, 9.15 + sin(angle) * length * 1.25, 0.6];
        mesh.bar([0.0, 9.15, 0.6], tip, 0.045, DARK_METAL, TROPHY);
        if i & 1 == 1 {
            let center = [cos(angle) * length * 1.35, 9.15 + sin(angle) * length * 0.95, 0.55];
            add_relief(mesh, center, [0.26, 0.2], TROPHY, 0.16, 7);
        }
    }
    add_relief(mesh, [0.0, 9.6, 0.6], [0.42, 0.5], TROPHY, 0.26, 10);
    for side in [1.0, -1.0] {
        mesh.ball(side * 0.75, 9.08, 0.72, [0.26, 0.26, 0.3], DARK_METAL, TROPHY, 8);
        mesh.bar([side * 0.3, 9.0, 0.8], [side * 1.7, 9.0, 0.7], 0.13, DARK_METAL, TROPHY);
    }
    let crown = [[0.2, 0.0], [0.26, 0.12], [0.2, 0.3], [0.04, 0.4], [0.03, 0.52]];
    add_turned(mesh, [0.0, 10.2, 0.7], &crown, GILT, [224.0, 170.0, 62.0], 9);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum HarePose {
    Sitting,
    OnFourPaws,
    Standing,
}

struct Hare {
    at: [f64; 3],
    scale: f64,
    turn: f64,
    pose: HarePose,
    color: Rgb,
    material: f64,
}

fn add_hare(mesh: &mut MeshBuilder, hare: &Hare) {
    let Hare { at: [x, y, z], scale, turn, pose, color, material } = *hare;
    let (cos_turn, sin_turn) = (cos(turn), sin(turn));
    let mut limb = |points: &[[f64; 4]]| {
        let place = |&[px, py, pz, radius]: &[f64; 4]| {
            let side = x + (px * cos_turn + pz * sin_turn) * scale;
            let front = z + (-px * sin_turn + pz * cos_turn) * scale;
            [side, y + py * scale, front, radius * scale, radius * scale]
        };
        let sections: Vec<[f64; 5]> = points.iter().map(place).collect();
        mesh.tube(&sections, material, color, tube_of(7, Some(2)));
    };
    let is_on_paws = pose == HarePose::OnFourPaws;
    if is_on_paws {
        limb(&[[0.0, 0.06, -0.3, 0.05], [0.0, 0.2, -0.22, 0.17], [0.0, 0.3, -0.02, 0.16], [0.0, 0.42, 0.16, 0.1], [0.0, 0.5, 0.24, 0.08]]);
    } else {
        limb(&[[0.0, 0.02, -0.1, 0.04], [0.0, 0.14, -0.06, 0.15], [0.0, 0.32, 0.0, 0.14], [0.0, 0.5, 0.05, 0.1], [0.0, 0.6, 0.09, 0.075]]);
    }
    let (head_y, head_z) = if is_on_paws { (0.57, 0.3) } else { (0.68, 0.12) };
    limb(&[
        [0.0, head_y, head_z - 0.09, 0.03],
        [0.0, head_y + 0.015, head_z - 0.01, 0.085],
        [0.0, head_y - 0.01, head_z + 0.1, 0.055],
        [0.0, head_y - 0.02, head_z + 0.16, 0.02],
    ]);
    for side in [1.0, -1.0] {
        let [ear_middle, ear_tip] = if pose == HarePose::Sitting { [0.07, 0.1] } else { [0.16, 0.26] };
        limb(&[
            [side * 0.045, head_y + 0.06, head_z - 0.03, 0.02],
            [side * 0.07, head_y + 0.18, head_z - ear_middle, 0.034],
            [side * 0.075, head_y + 0.31, head_z - ear_tip, 0.008],
        ]);
        let hip = if is_on_paws { -0.18 } else { -0.04 };
        limb(&[[side * 0.12, 0.12, hip, 0.09], [side * 0.13, 0.05, 0.04, 0.05], [side * 0.13, 0.025, 0.17, 0.028]]);
        limb(&match pose {
            HarePose::Standing => [[side * 0.08, 0.46, 0.08, 0.04], [side * 0.07, 0.62, 0.2, 0.03], [side * 0.05, 0.76, 0.26, 0.022]],
            HarePose::OnFourPaws => [[side * 0.07, 0.36, 0.18, 0.05], [side * 0.07, 0.18, 0.24, 0.03], [side * 0.07, 0.02, 0.27, 0.03]],
            HarePose::Sitting => [[side * 0.09, 0.46, 0.08, 0.04], [side * 0.09, 0.36, 0.19, 0.028], [side * 0.04, 0.38, 0.25, 0.022]],
        });
    }
    let tail = y + (if is_on_paws { 0.13 } else { 0.09 }) * scale;
    mesh.ball(x - 0.18 * sin_turn * scale, tail, z - 0.18 * cos_turn * scale, [0.05 * scale; 3], material, color, 6);
}

/// Пандус на стену крепости.
fn add_ramp(mesh: &mut MeshBuilder) {
    const WALL: Rgb = [132.0, 70.0, 58.0];
    const COPING: Rgb = [196.0, 186.0, 164.0];
    const IRON: Rgb = [30.0, 32.0, 32.0];
    const HEIGHT: f64 = 7.6;
    const HALF_WIDTH: f64 = 2.3;
    let length = place_along(mesh, [340.2, 1342.3], [355.6, 1345.6]);
    let (start_x, end_x) = (-length / 2.0, length / 2.0);
    mesh.face(
        [
            [start_x, 0.03, HALF_WIDTH],
            [end_x, HEIGHT, HALF_WIDTH + 0.9],
            [end_x, HEIGHT, -HALF_WIDTH - 0.6],
            [start_x, 0.03, -HALF_WIDTH],
        ],
        [0.0, 1.0, 0.0],
        PLASTER,
        [142.0, 92.0, 76.0],
    );
    for side in [1.0, -1.0] {
        let start_z = side * HALF_WIDTH;
        let end_z = side * (HALF_WIDTH + if side > 0.0 { 0.9 } else { 0.6 });
        let depth = side * 0.4;
        for (shift, facing) in [(Some(depth), side), (None, -side)] {
            let [z0, z1] = [start_z, end_z].map(|z| shift.map_or(z, |shift| z + shift));
            let corners = [[start_x, -0.1, z0], [end_x, -0.1, z1], [end_x, HEIGHT + 1.1, z1], [start_x, 1.1, z0]];
            mesh.face(corners, [0.0, 0.0, facing], PLASTER, WALL);
        }
        let edge_x = start_x - 0.1;
        mesh.face(
            [
                [edge_x, 1.1, start_z - depth * 0.2],
                [end_x, HEIGHT + 1.1, end_z - depth * 0.2],
                [end_x, HEIGHT + 1.1, end_z + depth * 1.2],
                [edge_x, 1.1, start_z + depth * 1.2],
            ],
            [0.0, 1.0, 0.0],
            PLASTER,
            COPING,
        );
        for edge in [-0.2, 1.2] {
            let [z0, z1] = [start_z + depth * edge, end_z + depth * edge];
            mesh.face(
                [[edge_x, 0.86, z0], [end_x, HEIGHT + 0.86, z1], [end_x, HEIGHT + 1.1, z1], [edge_x, 1.1, z0]],
                [0.0, 0.0, if edge > 0.0 { side } else { -side }],
                PLASTER,
                COPING,
            );
        }
        mesh.block(start_x - 0.05, -0.1, start_z + depth / 2.0, 0.1, 1.2, 0.5, PLASTER, COPING);
    }
    mesh.block(end_x - 0.1, HEIGHT, 0.0, 0.1, 0.08, HALF_WIDTH * 2.0 + 1.4, DARK_METAL, IRON);
    for i in (0..=22).map(f64::from) {
        let z = -HALF_WIDTH - 0.5 + (i * (HALF_WIDTH * 2.0 + 1.2)) / 22.0;
        mesh.bar([end_x - 0.1, HEIGHT, z], [end_x - 0.1, HEIGHT + 2.1, z], 0.022, DARK_METAL, IRON);
    }
}

fn build_ramp_and_hares(mesh: &mut MeshBuilder, _: [f64; 2]) {
    const BRONZE: Rgb = [86.0, 62.0, 50.0];
    add_ramp(mesh);
    mesh.at(339.6, 1344.9, -80.0);
    let pedestal = [[1.02, 0.0], [1.02, 1.12], [1.1, 1.14], [1.1, 1.3], [0.0, 1.31]];
    add_turned(mesh, [0.0, -0.1, 0.0], &pedestal, GRANITE, [196.0, 186.0, 164.0], 22);
    use HarePose::{OnFourPaws, Sitting, Standing};
    for (x, z, scale, turn, pose) in
        [(-0.62, 0.05, 0.78, 0.9, Sitting), (-0.22, -0.1, 0.95, 0.8, Sitting), (0.12, 0.12, 0.92, 1.1, Sitting), (0.55, 0.05, 0.88, 1.4, OnFourPaws)]
    {
        add_hare(mesh, &Hare { at: [x, 1.21, z], scale, turn, pose, color: BRONZE, material: DARK_METAL });
    }
    let climber = Hare { at: [1.32, 0.52, 0.05], scale: 0.86, turn: -PI / 2.0, pose: Standing, color: BRONZE, material: DARK_METAL };
    add_hare(mesh, &climber);
    for [x, y, degrees] in [[307.0, 1298.0, 30.0], [311.0, 1292.0, -20.0]] {
        mesh.at(x, y, degrees);
        let stone = [132.0, 126.0, 116.0];
        add_hare(mesh, &Hare { at: [0.0, 0.02, 0.0], scale: 1.5, turn: 0.0, pose: Sitting, color: stone, material: GRANITE });
    }
}

/// Деревянные мостки с перилами по крыше стены, «Невская панорама».
fn build_roof_walk(mesh: &mut MeshBuilder, _: [f64; 2]) {
    const OUTER: [[f64; 2]; 4] = [[301.4, 1211.8], [247.5, 1185.6], [219.5, 1207.3], [114.5, 1116.1]];
    const INNER: [[f64; 2]; 4] = [[300.4, 1214.0], [247.6, 1188.6], [219.6, 1210.0], [111.4, 1116.3]];
    const STEEL: Rgb = [92.0, 96.0, 98.0];
    const WOOD: Rgb = [132.0, 112.0, 90.0];
    const DECK: f64 = 11.95;
    for (outer, inner) in OUTER.windows(2).zip(INNER.windows(2)) {
        mesh.at(0.0, 0.0, 0.0);
        let count = (distance(outer[0], outer[1]) / 6.0).ceil() as u32;
        for i in 0..count {
            let at = |edge: &[[f64; 2]], i: u32| between(edge[0], edge[1], f64::from(i) / f64::from(count));
            let corners = [at(outer, i), at(outer, i + 1), at(inner, i + 1), at(inner, i)];
            let color = if i & 1 == 1 { WOOD } else { [124.0, 105.0, 85.0] };
            mesh.face(corners.map(|[x, y]| [x, DECK, -y]), [0.0, 1.0, 0.0], PLASTER, color);
            for (near, far, out) in [(corners[0], corners[1], 1.0), (corners[2], corners[3], -1.0)] {
                let side = [(near, DECK - 0.5), (far, DECK - 0.5), (far, DECK), (near, DECK)].map(|([x, y], height)| [x, height, -y]);
                mesh.face(side, [out, 0.0, out], PLASTER, [96.0, 82.0, 66.0]);
            }
        }
        for edge in [outer, inner] {
            let length = place_along(mesh, edge[0], edge[1]);
            let posts = round(length / 2.6);
            for i in (0..=posts as i32).map(f64::from) {
                mesh.block(-length / 2.0 + (length * i) / posts, DECK, 0.0, 0.05, 1.1, 0.05, PAINTED_METAL, STEEL);
            }
            mesh.block(0.0, DECK + 1.08, 0.0, length, 0.05, 0.07, PAINTED_METAL, WOOD);
            for height in [0.25, 0.5, 0.78] {
                mesh.block(0.0, DECK + height, 0.0, length, 0.025, 0.025, PAINTED_METAL, STEEL);
            }
        }
    }
}

/// Вертолётные площадки: круг и буква H.
fn build_helipad_markings(mesh: &mut MeshBuilder, _: [f64; 2]) {
    const PAINT: Rgb = [226.0, 222.0, 210.0];
    const UP: [f64; 3] = [0.0, 1.0, 0.0];
    for [x, y] in [[-114.2, 1384.3], [-157.4, 1354.0]] {
        mesh.at(x, y, 45.0);
        for i in 0..20 {
            let start = (f64::from(i) * PI) / 10.0;
            let end = start + PI / 10.0;
            let quad = [(end, 4.3), (end, 4.75), (start, 4.75), (start, 4.3)].map(|(angle, radius)| {
                let place = [cos(angle) * radius, 0.17, sin(angle) * radius];
                mesh.add_vertex(place, UP, PLASTER, PAINT, [angle, radius])
            });
            mesh.add_quad(quad);
        }
        for [x, width, z, length] in [[-1.25, 0.55, 0.0, 4.0], [1.25, 0.55, 0.0, 4.0], [0.0, 2.0, 0.0, 0.55]] {
            let quad = [[-1.0, 1.0], [1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]].map(|[side_x, side_z]| {
                let place = [x + (side_x * width) / 2.0, 0.171, z + (side_z * length) / 2.0];
                mesh.add_vertex(place, UP, PLASTER, PAINT, [side_x, side_z])
            });
            mesh.add_quad(quad);
        }
    }
}

/// Два спускаемых аппарата у музея космонавтики.
fn build_descent_capsules(mesh: &mut MeshBuilder, _: [f64; 2]) {
    const HULL: [[f64; 2]; 9] =
        [[0.9, 0.0], [1.08, 0.12], [1.1, 0.3], [1.02, 0.8], [0.78, 1.5], [0.5, 1.95], [0.36, 2.05], [0.36, 2.12], [0.0, 2.14]];
    for (x, color) in [(292.0, [96.0, 76.0, 62.0]), (295.4, [116.0, 108.0, 98.0])] {
        mesh.at(x, 1393.0, 0.0);
        add_turned(mesh, [0.0, 0.12, 0.0], &HULL, DARK_METAL, color, 18);
        add_turned(mesh, [0.0; 3], &[[0.8, 0.0], [0.95, 0.14], [0.7, 0.16]], DARK_METAL, [60.0, 60.0, 62.0], 14);
        for angle in [0.6, 2.7, 4.8] {
            let at = [cos(angle) * 0.92, 0.95, sin(angle) * 0.92];
            add_turned(mesh, at, &[[0.14, 0.0], [0.14, 0.05], [0.0, 0.06]], DARK_METAL, [40.0, 42.0, 46.0], 8);
        }
    }
}

/// Кирпичные ворота с зубцами у Кронверка.
fn build_kronverk_gate(mesh: &mut MeshBuilder, _: [f64; 2]) {
    const BRICK: Rgb = [142.0, 86.0, 68.0];
    const DARK_BRICK: Rgb = [116.0, 68.0, 54.0];
    place_along(mesh, [-81.0, 1555.8], [-71.4, 1558.8]);
    let options = ArchOptions { trim: DARK_BRICK, inner: Some([120.0, 64.0, 46.0]) };
    mesh.arch(0.0, 0.0, 0.0, [6.0, 6.6, 1.5], [4.0, 5.2], PLASTER, BRICK, options);
    for side in [1.0, -1.0] {
        let tower = side * 3.9;
        mesh.block(tower, -0.1, 0.0, 1.8, 8.0, 2.0, PLASTER, BRICK)
            .block(tower, -0.1, 0.0, 2.0, 0.7, 2.2, GRANITE, [150.0, 140.0, 130.0])
            .block(tower, 7.1, 0.0, 2.1, 0.4, 2.3, PLASTER, DARK_BRICK)
            .block(tower, 7.5, 0.0, 2.2, 0.5, 2.4, PLASTER, BRICK);
        for x in [-0.8, 0.0, 0.8] {
            for z in [-0.95, 0.95] {
                mesh.block(tower + x, 8.0, z, 0.5, 0.6, 0.5, PLASTER, BRICK).block(
                    tower + x,
                    8.6,
                    z,
                    0.58,
                    0.07,
                    0.58,
                    PLASTER,
                    [150.0, 156.0, 156.0],
                );
            }
        }
        for face in [1.0, -1.0] {
            let niche = [[-0.45, 1.6], [0.45, 1.6], [0.45, 5.8], [-0.45, 5.8]];
            mesh.face(niche.map(|[x, y]| [tower + x, y, face * 1.02]), [0.0, 0.0, face], PLASTER, DARK_BRICK);
        }
        let lantern = [[0.1, 0.0], [0.2, 0.4], [0.22, 0.45], [0.03, 0.7]];
        add_turned(mesh, [tower, 4.6, 1.35], &lantern, DARK_METAL, [26.0, 28.0, 28.0], 6);
    }
    for i in (0..13).map(f64::from) {
        for face in [1.0, -1.0] {
            mesh.block(-2.88 + i * 0.48, 6.0, face * 0.82, 0.24, 0.62, 0.16, PLASTER, BRICK);
        }
    }
    mesh.block(0.0, 6.6, 0.0, 6.0, 0.3, 1.9, PLASTER, DARK_BRICK);
    for i in (0..8).map(f64::from) {
        mesh.block(-2.6 + i * 0.74, 6.9, 0.0, 0.42, 0.42, 1.6, PLASTER, BRICK);
    }
}

pub fn details() -> [LocalDetail; 7] {
    let detail = |x, y, radius, visible_from, build| LocalDetail { x, y, radius, visible_from, build };
    [
        detail(-76.0, 1557.0, 6.0, [120.0, 220.0, 300.0], build_kronverk_gate),
        detail(254.0, 1311.0, 9.0, [190.0, 330.0, 460.0], build_petrovsky_gate),
        detail(340.0, 1377.0, 7.0, [170.0, 300.0, 420.0], build_ioannovsky_gate),
        detail(325.0, 1320.0, 26.0, [25.0, 45.0, 60.0], build_ramp_and_hares),
        detail(293.5, 1393.0, 3.0, [50.0, 80.0, 110.0], build_descent_capsules),
        detail(-135.0, 1370.0, 26.0, [60.0, 110.0, 150.0], build_helipad_markings),
        detail(208.0, 1164.0, 105.0, [60.0, 130.0, 200.0], build_roof_walk),
    ]
}

pub fn clearings() -> [Clearing; 8] {
    let with_wires = |x, y, radius, wires| Clearing { wire_radius: Some(wires), ..Clearing::new(x, y, radius) };
    [
        with_wires(-76.0, 1557.0, 5.0, 8.0),
        with_wires(254.0, 1311.0, 8.5, 14.0),
        with_wires(258.0, 1313.0, 4.0, 0.0),
        with_wires(340.0, 1377.0, 6.0, 12.0),
        Clearing::new(340.0, 1344.0, 2.6),
        Clearing::new(307.0, 1298.0, 1.6),
        Clearing::new(311.0, 1292.0, 1.6),
        Clearing::new(293.5, 1393.0, 3.6),
    ]
}

/// Стены деталей крепости: от x, y до x, y.
pub fn walls() -> Vec<[f64; 4]> {
    let mut walls = Vec::new();
    add_round_wall(&mut walls, [339.6, 1344.9], 1.1);
    walls.extend([[340.4, 1340.0, 357.0, 1341.8], [340.0, 1344.0, 355.8, 1349.2], [340.4, 1340.0, 340.0, 1344.0]]);
    for [x, y, radius] in [
        [307.0, 1298.0, 0.4],
        [311.0, 1292.0, 0.4],
        [292.0, 1393.0, 1.1],
        [295.4, 1393.0, 1.1],
        [-79.9, 1556.1, 0.95],
        [-72.4, 1558.5, 0.95],
    ] {
        add_round_wall(&mut walls, [x, y], radius);
    }
    const LENGTH: f64 = 11.1;
    let (start, end) = ([345.0, 1374.8], [334.8, 1379.2]);
    let along = [(end[0] - start[0]) / LENGTH, (end[1] - start[1]) / LENGTH];
    let across = [along[1], -along[0]];
    let at = |u: f64, v: f64| [0, 1].map(|axis| start[axis] + along[axis] * (u + LENGTH / 2.0) + across[axis] * v);
    for side in [1.0, -1.0] {
        for (from, to) in [
            (at(side * 5.0, 0.4), at(side * 2.1, 0.4)),
            (at(side * 2.1, 0.4), at(side * 1.9, -3.8)),
            (at(side * 5.0, 0.4), at(side * 5.0, -3.8)),
        ] {
            walls.push([from[0], from[1], to[0], to[1]]);
        }
    }
    walls
}

/// Восемь отрезков вокруг столба.
pub(super) fn add_round_wall(walls: &mut Vec<[f64; 4]>, [x, y]: [f64; 2], radius: f64) {
    for i in 0..8 {
        let start = (f64::from(i) * PI) / 4.0;
        let end = start + PI / 4.0;
        walls.push([x + cos(start) * radius, y + sin(start) * radius, x + cos(end) * radius, y + sin(end) * radius]);
    }
}
