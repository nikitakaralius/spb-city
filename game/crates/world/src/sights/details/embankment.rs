//! Набережная парка 300-летия: гранитные блоки, цепи и пять каменных фигур.

use std::f64::consts::PI;

use indexmap::IndexMap;
use shared::geometry::{MeshBuilder, Rgb};
use shared::js::{atan2, max, round};
use shared::landmarks::embankment_park::chain_lines;
use shared::landmarks::{Clearing, LocalDetail};

use super::kit::{DARK_METAL, GRANITE, add_turned, distance, tube_of};

type Piece = [[f64; 2]; 2];

const GRANITE_LINES: [&[[f64; 2]]; 7] = [
    &[[-6672.0, 4811.0], [-6612.0, 4774.0]],
    &[[-6604.0, 4768.0], [-6563.0, 4744.0], [-6550.0, 4737.0]],
    &[
        [-6540.0, 4733.0],
        [-6524.0, 4727.0],
        [-6512.0, 4723.0],
        [-6499.0, 4721.0],
        [-6489.0, 4720.0],
        [-6477.0, 4719.0],
        [-6458.0, 4707.0],
        [-6446.0, 4699.0],
    ],
    &[[-6402.0, 4689.0], [-6366.0, 4690.0], [-6322.0, 4658.0], [-6318.0, 4654.0]],
    &[[-6311.0, 4646.0], [-6266.0, 4604.0]],
    &[[-6259.0, 4597.0], [-6252.0, 4590.0], [-6228.0, 4569.0], [-6209.0, 4558.0]],
    &[
        [-6199.0, 4552.0],
        [-6192.0, 4548.0],
        [-6171.0, 4542.0],
        [-6148.0, 4536.0],
        [-6120.0, 4534.0],
        [-6090.0, 4537.0],
        [-6067.0, 4543.0],
    ],
];

/// Каменные фигуры: место и размер.
const FIGURES: [[f64; 3]; 5] =
    [[-6076.0, 4566.0, 1.5], [-6079.0, 4568.4, 1.25], [-6082.4, 4569.0, 1.1], [-6085.8, 4568.0, 1.2], [-6088.4, 4565.4, 1.35]];
/// Куда они смотрят.
const FOCUS: [f64; 2] = [-6082.0, 4561.0];

/// Режет ломаную на отрезки примерно такой длины.
fn split_line(line: &[[f64; 2]], length: f64) -> Vec<Piece> {
    let mut pieces = Vec::new();
    for pair in line.windows(2) {
        let count = max(1.0, round(distance(pair[0], pair[1]) / length));
        let at = |i: i32, axis: usize| pair[0][axis] + ((pair[1][axis] - pair[0][axis]) * f64::from(i)) / count;
        pieces.extend((0..count as i32).map(|i| [[at(i, 0), at(i, 1)], [at(i + 1, 0), at(i + 1, 1)]]));
    }
    pieces
}

fn granite_blocks() -> Vec<Piece> {
    GRANITE_LINES.iter().flat_map(|line| split_line(line, 3.1)).collect()
}

fn chain_spans() -> Vec<Piece> {
    chain_lines().iter().flat_map(|line| split_line(line, 3.0)).collect()
}

fn place_along(mesh: &mut MeshBuilder, [start, end]: Piece) -> f64 {
    let heading = (atan2(end[1] - start[1], end[0] - start[0]) * 180.0) / PI;
    mesh.at((start[0] + end[0]) / 2.0, (start[1] + end[1]) / 2.0, heading);
    distance(start, end)
}

fn add_granite_block(mesh: &mut MeshBuilder, piece: Piece) {
    const COLOR: Rgb = [176.0, 172.0, 166.0];
    let length = place_along(mesh, piece);
    mesh.block(0.0, -0.2, 0.0, length - 0.02, 0.34, 0.86, GRANITE, COLOR)
        .block(0.0, 0.14, 0.0, length * 0.5, 0.26, 0.5, GRANITE, COLOR)
        .block(0.0, 0.4, 0.0, length - 0.05, 0.36, 0.78, GRANITE, [190.0, 186.0, 180.0]);
}

fn add_chain_span(mesh: &mut MeshBuilder, piece: Piece) {
    const IRON: Rgb = [34.0, 34.0, 36.0];
    const POST: [[f64; 2]; 7] = [[0.17, 0.0], [0.17, 0.1], [0.1, 0.16], [0.1, 0.34], [0.17, 0.42], [0.13, 0.56], [0.03, 0.62]];
    let length = place_along(mesh, piece);
    add_turned(mesh, [-length / 2.0, 0.0, 0.0], &POST, DARK_METAL, IRON, 7);
    let link = |i: f64| {
        let t = i / 5.0;
        [-length / 2.0 + (length * i) / 5.0, 0.42 - 0.26 * 4.0 * t * (1.0 - t), 0.0]
    };
    for i in (0..5).map(f64::from) {
        mesh.bar(link(i), link(i + 1.0), 0.028, DARK_METAL, IRON);
    }
}

/// Блоки и цепи одной клетки 60 на 60 метров.
#[derive(Default)]
struct Cell {
    blocks: Vec<Piece>,
    spans: Vec<Piece>,
}

/// Клетки по порядку, ключ это их середина.
fn cells() -> IndexMap<[i32; 2], Cell> {
    const SIZE: f64 = 60.0;
    let key = |[start, end]: Piece| {
        [0, 1].map(|axis| (round((start[axis] + end[axis]) / 2.0 / SIZE) * SIZE) as i32)
    };
    let mut cells: IndexMap<[i32; 2], Cell> = IndexMap::new();
    for piece in granite_blocks() {
        cells.entry(key(piece)).or_default().blocks.push(piece);
    }
    for piece in chain_spans() {
        cells.entry(key(piece)).or_default().spans.push(piece);
    }
    cells
}

fn build_cell(mesh: &mut MeshBuilder, center: [f64; 2]) {
    let Some(cell) = cells().swap_remove(&center.map(|value| value as i32)) else { return };
    cell.blocks.into_iter().for_each(|piece| add_granite_block(mesh, piece));
    cell.spans.into_iter().for_each(|piece| add_chain_span(mesh, piece));
}

/// Пять каменных фигур полукругом.
fn build_figures(mesh: &mut MeshBuilder, _: [f64; 2]) {
    const STONE: Rgb = [74.0, 72.0, 72.0];
    const BODY: [[f64; 2]; 11] = [
        [0.42, 0.0],
        [0.44, 0.1],
        [0.33, 0.16],
        [0.36, 0.5],
        [0.33, 0.86],
        [0.22, 1.0],
        [0.26, 1.12],
        [0.25, 1.34],
        [0.36, 1.38],
        [0.33, 1.48],
        [0.2, 1.62],
    ];
    for [x, y, scale] in FIGURES {
        mesh.at(x, y, (atan2(FOCUS[1] - y, FOCUS[0] - x) * 180.0) / PI + 90.0);
        mesh.block(0.0, -0.1, 0.0, 1.5, 0.22, 1.5, GRANITE, [150.0, 146.0, 140.0]);
        let mut profile = BODY.map(|[radius, height]| [radius * scale, height * scale]).to_vec();
        profile.push([0.02, 1.68 * scale]);
        add_turned(mesh, [0.0, 0.12, 0.0], &profile, GRANITE, STONE, 14);
        for side in [1.0, -1.0] {
            let eye = [0.07 * scale, 0.06 * scale, 0.07 * scale];
            mesh.ball(side * 0.09 * scale, 0.12 + 1.27 * scale, 0.2 * scale, eye, GRANITE, STONE, 8);
            let arm = [
                [side * 0.34 * scale, 0.12 + 0.82 * scale, 0.02 * scale, 0.09 * scale],
                [side * 0.36 * scale, 0.12 + 0.6 * scale, 0.14 * scale, 0.085 * scale],
                [side * 0.12 * scale, 0.12 + (0.56 + side * 0.07) * scale, 0.35 * scale, 0.075 * scale],
            ];
            mesh.tube(&arm, GRANITE, STONE, tube_of(7, Some(2)));
        }
        let nose = [0.055 * scale, 0.09 * scale, 0.06 * scale];
        mesh.ball(0.0, 0.12 + 1.2 * scale, 0.25 * scale, nose, GRANITE, STONE, 8);
    }
}

pub fn details() -> Vec<LocalDetail> {
    let detail = |x, y, radius, visible_from, build| LocalDetail { x, y, radius, visible_from, build };
    let cell = |&[x, y]: &[i32; 2]| detail(x.into(), y.into(), 42.0, [40.0, 90.0, 140.0], build_cell as fn(&mut MeshBuilder, [f64; 2]));
    let figures = detail(-6082.0, 4566.0, 5.0, [45.0, 90.0, 130.0], build_figures);
    cells().keys().map(cell).chain([figures]).collect()
}

pub fn clearings() -> Vec<Clearing> {
    let figures = FIGURES.map(|[x, y, _]| Clearing::new(x, y, 1.2));
    let block = |[start, end]: Piece| Clearing::new((start[0] + end[0]) / 2.0, (start[1] + end[1]) / 2.0, 2.2);
    let post = |[start, _]: Piece| Clearing::new(start[0], start[1], 0.8);
    figures.into_iter().chain(granite_blocks().into_iter().map(block)).chain(chain_spans().into_iter().map(post)).collect()
}

pub fn walls() -> Vec<[f64; 4]> {
    let blocks = granite_blocks().into_iter().map(|[start, end]| [start[0], start[1], end[0], end[1]]);
    let figures = FIGURES.into_iter().flat_map(|[x, y, _]| [[x - 0.4, y, x + 0.4, y], [x, y - 0.4, x, y + 0.4]]);
    blocks.chain(figures).collect()
}
