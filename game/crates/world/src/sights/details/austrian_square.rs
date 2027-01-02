//! Башни и щипцы домов на Австрийской площади.

use std::f64::consts::PI;

use shared::geometry::{MeshBuilder, Rgb};
use shared::js::{cos, sin};
use shared::landmarks::{LocalDetail, extrude_outline};

use super::kit::*;

const PLASTER_COLOR: Rgb = [226.0, 218.0, 208.0];
const RED: Rgb = [166.0, 78.0, 58.0];
const YELLOW: Rgb = [196.0, 190.0, 174.0];
const GLASS_COLOR: Rgb = [36.0, 42.0, 50.0];
const COPPER_GREEN: Rgb = [112.0, 134.0, 104.0];

/// Верх арки: полуэллипс справа налево.
fn arch([x, y]: [f64; 2], [rx, ry]: [f64; 2]) -> impl Iterator<Item = [f64; 2]> {
    (0..=10).map(move |i| {
        let angle = (f64::from(i) / 10.0) * PI;
        [x + cos(angle) * rx, y + sin(angle) * ry]
    })
}

/// Рама и стекло. Боковое окно смотрит вдоль x.
fn add_window(mesh: &mut MeshBuilder, [x, y, z]: [f64; 3], [width, height]: [f64; 2], is_sideways: bool) {
    const DEPTH: f64 = 0.14;
    let [frame_x, frame_z] = if is_sideways { [DEPTH, width + 0.4] } else { [width + 0.4, DEPTH] };
    let [glass_x, glass_z] = if is_sideways { [DEPTH + 0.08, width] } else { [width, DEPTH + 0.08] };
    mesh.block(x, y - 0.12, z, frame_x, height + 0.3, frame_z, PLASTER, [232.0, 228.0, 220.0]).block(
        x,
        y,
        z,
        glass_x,
        height,
        glass_z,
        GLASS,
        GLASS_COLOR,
    );
}

/// Окно на круглой башне: встаёт на круг радиуса `radius` и смотрит наружу.
fn add_round_window(mesh: &mut MeshBuilder, [x, y]: [f64; 2], radius: f64, angle: f64, height: f64, size: [f64; 2]) {
    mesh.at(x + cos(angle) * radius, y + sin(angle) * radius, (angle * 180.0) / PI + 90.0);
    add_window(mesh, [0.0, height, 0.0], size, false);
}

fn build(mesh: &mut MeshBuilder, _: [f64; 2]) {
    add_square_tower(mesh);
    add_round_bay(mesh);
    add_attic_and_lantern(mesh);
    add_yellow_tower(mesh);
}

fn add_square_tower(mesh: &mut MeshBuilder) {
    mesh.at(117.4, 2330.6, -98.7)
        .block(0.0, 20.6, 0.0, 5.4, 4.0, 5.4, PLASTER, PLASTER_COLOR)
        .block(0.0, 24.6, 0.0, 5.9, 0.35, 5.9, PLASTER, PLASTER_COLOR)
        .block(0.0, 24.95, 0.0, 5.1, 3.4, 5.1, PLASTER, RED);
    for side in [1.0, -1.0] {
        for corner in [1.0, -1.0] {
            mesh.block(side * 2.4, 24.95, corner * 2.4, 0.75, 4.3, 0.75, PLASTER, PLASTER_COLOR);
        }
        for offset in [-1.35, 0.0, 1.35] {
            add_window(mesh, [offset, 21.4, side * 2.7], [1.0, 2.5], false);
            add_window(mesh, [side * 2.7, 21.4, offset], [1.0, 2.5], true);
        }
        add_window(mesh, [0.0, 25.2, side * 2.56], [1.5, 1.7], false);
        add_window(mesh, [side * 2.56, 25.2, 0.0], [1.5, 1.7], true);
    }
    for face in 0..4 {
        mesh.at(117.4, 2330.6, -98.7 + f64::from(face) * 90.0);
        for (radius, depth, color) in [(2.1, [2.2, 2.56], PLASTER_COLOR), (1.6, [2.4, 2.62], RED)] {
            let outline: Vec<[f64; 2]> = [[-radius, 28.2], [radius, 28.2]].into_iter().chain(arch([0.0, 28.2], [radius, radius])).collect();
            extrude_outline(mesh, &outline, depth, PLASTER, color);
        }
    }
    mesh.at(117.4, 2330.6, 0.0);
    add_turned(mesh, [0.0, 28.3, 0.0], &[[2.5, 0.0], [2.5, 2.1], [2.9, 2.2], [2.9, 2.5]], PLASTER, PLASTER_COLOR, 8);
    let dome = [[2.8, 0.0], [2.75, 0.9], [2.3, 2.0], [1.3, 2.8], [0.3, 3.2], [0.1, 3.6], [0.04, 5.4]];
    add_turned(mesh, [0.0, 30.8, 0.0], &dome, ROOF_COPPER, COPPER_GREEN, 16);
}

fn add_round_bay(mesh: &mut MeshBuilder) {
    const CENTER: [f64; 2] = [115.2, 2337.6];
    mesh.at(CENTER[0], CENTER[1], 0.0);
    let bay = [[0.3, 0.0], [1.7, 1.1], [1.9, 1.3], [1.9, 17.2], [2.15, 17.3], [2.15, 17.7]];
    add_turned(mesh, [0.0, 5.4, 0.0], &bay, PLASTER, PLASTER_COLOR, 12);
    let cap = [[2.2, 0.0], [1.9, 1.0], [1.1, 1.8], [0.2, 2.2], [0.05, 3.8]];
    add_turned(mesh, [0.0, 23.1, 0.0], &cap, ROOF_COPPER, COPPER_GREEN, 12);
    for height in [8.0, 12.2, 16.6] {
        for i in 0..4 {
            add_round_window(mesh, CENTER, 1.86, PI * (0.62 + f64::from(i) * 0.2), height, [0.75, 2.3]);
        }
    }
    mesh.at(CENTER[0], CENTER[1], 0.0);
    add_turned(mesh, [0.0, 20.2, 0.0], &[[1.96, 0.0], [1.96, 1.6]], PLASTER, RED, 12);
    mesh.at(108.5, 2289.9, -66.0);
    let gable = [[-3.4, 21.3], [3.4, 21.3], [2.6, 23.4], [1.1, 25.4], [0.0, 26.4], [-1.1, 25.4], [-2.6, 23.4]];
    extrude_outline(mesh, &gable, [-0.3, 0.3], PLASTER, PLASTER_COLOR);
    let inset = [[-2.1, 21.8], [2.1, 21.8], [1.6, 23.2], [0.0, 25.2], [-1.6, 23.2]];
    extrude_outline(mesh, &inset, [-0.36, 0.36], PLASTER, RED);
}

fn add_attic_and_lantern(mesh: &mut MeshBuilder) {
    const GREY: Rgb = [186.0, 183.0, 176.0];
    const CENTER: [f64; 2] = [82.4, 2287.4];
    place_along(mesh, [79.4, 2289.6], [65.4, 2292.8]);
    mesh.block(0.0, 18.4, -2.2, 14.4, 5.6, 4.0, PLASTER, GREY).block(0.0, 24.0, -2.1, 14.9, 0.4, 4.6, PLASTER, PLASTER_COLOR).block(
        -1.0,
        19.6,
        -0.24,
        5.4,
        3.6,
        0.2,
        PLASTER,
        [214.0, 212.0, 206.0],
    );
    for column in (0..5).map(f64::from) {
        for row in (0..3).map(f64::from) {
            mesh.block(-3.1 + column * 1.05, 19.75 + row * 1.15, -0.14, 0.95, 1.05, 0.12, GLASS, GLASS_COLOR);
        }
    }
    add_window(mesh, [5.0, 19.8, -0.2], [1.6, 2.6], false);
    mesh.at(CENTER[0], CENTER[1], 22.5);
    let tower = [[2.7, 0.0], [2.7, 5.0], [3.0, 5.2], [3.0, 5.6], [2.2, 5.9], [2.1, 10.0], [2.5, 10.3], [2.5, 10.6]];
    add_turned(mesh, [0.0, 17.6, 0.0], &tower, PLASTER, GREY, 8);
    let roof = [[2.4, 0.0], [2.1, 0.8], [1.3, 1.5], [1.05, 2.6], [1.55, 2.9], [1.5, 3.2], [0.8, 3.9], [0.4, 4.8], [0.05, 8.6]];
    add_turned(mesh, [0.0, 28.2, 0.0], &roof, ROOF_COPPER, [78.0, 104.0, 92.0], 8);
    for face in 0..8 {
        let angle = (f64::from(face) * PI) / 4.0;
        add_round_window(mesh, CENTER, 2.52, angle, 18.8, [0.8, 2.6]);
        add_round_window(mesh, CENTER, 2.02, angle, 24.2, [0.7, 2.4]);
    }
}

const YELLOW_TOWER: [f64; 2] = [50.4, 2354.0];

fn add_yellow_tower(mesh: &mut MeshBuilder) {
    mesh.at(YELLOW_TOWER[0], YELLOW_TOWER[1], 0.0);
    let tower = [[2.8, 0.0], [2.8, 0.9], [2.6, 1.0], [2.6, 24.6], [3.0, 24.8], [3.0, 25.3]];
    add_turned(mesh, [0.0; 3], &tower, PLASTER, YELLOW, 16);
    let roof = [
        [3.1, 0.0],
        [3.05, 1.2],
        [2.6, 1.9],
        [1.5, 2.6],
        [1.2, 3.2],
        [1.15, 5.4],
        [1.4, 5.6],
        [1.35, 5.9],
        [0.6, 6.8],
        [0.25, 8.6],
        [0.04, 12.5],
    ];
    add_turned(mesh, [0.0, 25.3, 0.0], &roof, ROOF_COPPER, [158.0, 166.0, 170.0], 16);
    for height in [2.0, 6.6, 11.0, 15.4, 20.6] {
        for angle in [-0.95, -0.15] {
            add_round_window(mesh, YELLOW_TOWER, 2.55, angle, height, [0.9, if height > 20.0 { 2.8 } else { 2.0 }]);
        }
    }
    mesh.at(43.4, 2339.4, 66.0);
    let gable: Vec<[f64; 2]> =
        [[-4.6, 20.9], [4.6, 20.9], [4.4, 22.6]].into_iter().chain(arch([0.0, 23.0], [3.6, 3.0])).chain([[-4.4, 22.6]]).collect();
    extrude_outline(mesh, &gable, [-0.5, 0.25], PLASTER, YELLOW);
    for x in [-1.1, 1.1] {
        add_window(mesh, [x, 21.5, 0.3], [1.2, 2.5], false);
    }
}

pub fn detail() -> LocalDetail {
    LocalDetail { x: 85.0, y: 2318.0, radius: 44.0, visible_from: [180.0, 330.0, 480.0], build }
}

pub fn walls() -> Vec<[f64; 4]> {
    let mut walls = Vec::new();
    super::fortress::add_round_wall(&mut walls, YELLOW_TOWER, 2.8);
    walls
}
