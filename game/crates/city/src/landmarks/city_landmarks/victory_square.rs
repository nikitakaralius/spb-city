use std::f64::consts::PI;

use crate::landmarks::city_landmarks::colors::LAMP_GOLD;
use shared::geometry::{LatheOptions, MeshBuilder};
use shared::js::{cos, sin};
use shared::landmarks::statues::{ArmPose, FigureOptions, add_statue};

/// Монумент на площади Победы
pub fn add_victory_square(mesh: &mut MeshBuilder) {
    let monument_granite = [160.0, 146.0, 138.0];
    let monument_granite_dark = [104.0, 96.0, 92.0];
    let figure_bronze = [74.0, 80.0, 70.0];
    let full_turn = PI * 2.0;
    mesh.at(341.0, -10698.0, 0.0);
    mesh.block(0.0, 0.0, 17.0, 42.0, 0.26, 74.0, 15.0, [168.0, 164.0, 158.0]).lathe(
        0.0,
        0.0,
        -47.0,
        &[[19.4, 0.27], [0.01, 0.28]],
        15.0,
        [140.0, 134.0, 130.0],
        LatheOptions::segments(48),
    );
    for i in (0..3).map(f64::from) {
        mesh.block(0.0, 0.14 + i * 0.2, 0.0, 13.0 - i * 1.6, 0.2, 11.0 - i * 1.6, 16.0, monument_granite);
    }
    mesh.beam([0.0, 0.7, 0.0], [0.0, 48.0, 0.0], [2.5, 1.75], [2.15, 1.45], 16.0, monument_granite)
        .block(0.0, 24.0, 0.0, 5.1, 0.5, 3.7, 16.0, monument_granite_dark)
        .solid(0.0, 0.0, 6.0, 5.0);
    mesh.block(0.0, 0.7, 4.6, 6.4, 2.0, 3.4, 16.0, monument_granite_dark);
    add_statue(
        mesh,
        [-1.1, 2.7, 4.7],
        2.75,
        PI / 2.0,
        23.0,
        figure_bronze,
        FigureOptions { left_arm: ArmPose::Up, ..FigureOptions::default() },
    );
    add_statue(mesh, [1.3, 2.7, 4.7], 2.75, PI / 2.0, 23.0, figure_bronze, FigureOptions::default());
    let ring_start = PI / 2.0 + 0.46;
    let ring_arc = full_turn - 0.92;
    mesh.lathe(
        0.0,
        0.0,
        -47.0,
        &[[19.6, 0.0], [19.6, 3.6], [18.9, 3.9], [18.9, 5.4], [23.0, 5.4], [23.0, 0.0]],
        16.0,
        monument_granite,
        LatheOptions { start_angle: ring_start, arc: Some(ring_arc), hard: true, ..LatheOptions::segments(60) },
    );
    mesh.lathe(
        0.0,
        0.0,
        -47.0,
        &[[18.84, 4.2], [18.84, 5.1]],
        11.0,
        LAMP_GOLD,
        LatheOptions { start_angle: ring_start, arc: Some(ring_arc), ..LatheOptions::segments(60) },
    );
    for side in [1.0, -1.0] {
        let angle = PI / 2.0 + side * 0.46;
        let cos_a = cos(angle);
        let sin_a = sin(angle);
        mesh.beam(
            [cos_a * 21.0, 0.0, -47.0 + sin_a * 21.0],
            [cos_a * 21.0, 5.6, -47.0 + sin_a * 21.0],
            [1.9, 1.4],
            [1.9, 1.4],
            16.0,
            monument_granite,
        );
    }
    for i in (0..10).map(f64::from) {
        let angle = ring_start + ((i + 0.5) * ring_arc) / 10.0;
        let dx = cos(angle) * 18.6;
        let dz = sin(angle) * 18.6;
        mesh.lathe(dx, 2.4, -47.0 + dz, &[[0.1, 0.0], [0.3, 0.5], [0.34, 0.6]], 23.0, figure_bronze, LatheOptions::segments(8)).lathe(
            dx,
            3.0,
            -47.0 + dz,
            &[[0.26, 0.0], [0.3, 0.3], [0.01, 1.0]],
            19.0,
            [255.0, 150.0, 60.0],
            LatheOptions::segments(7),
        );
    }
    mesh.block(0.0, 0.1, -47.0, 5.0, 0.9, 4.0, 16.0, monument_granite_dark);
    for [figure_x, figure_z, figure_height, figure_turn] in
        [[-1.1, -0.4, 1.7, 1.2], [0.9, -0.6, 1.75, 1.9], [0.0, 0.9, 1.5, 1.5], [1.6, 0.8, 1.3, 2.4]]
    {
        add_statue(mesh, [figure_x, 1.0, -47.0 + figure_z], figure_height, figure_turn, 23.0, figure_bronze, FigureOptions::default());
    }
    for (side, figure_counts) in [(1.0, [4, 4, 3, 3]), (-1.0, [3, 3, 4, 4])] {
        for (i, figures) in (0..).zip(figure_counts) {
            let z = 12.0 + f64::from(i) * 10.5;
            let figure_count = f64::from(figures);
            mesh.block(side * 15.5, 0.14, z, 3.0, 1.5, figure_count * 1.9 + 0.8, 16.0, monument_granite_dark).solid(
                side * 15.5,
                z,
                3.0,
                figure_count * 1.9 + 0.8,
            );
            for j in 0..figures {
                add_statue(
                    mesh,
                    [side * 15.5, 1.64, z + (f64::from(j) - (figure_count - 1.0) / 2.0) * 1.9],
                    1.95,
                    if side > 0.0 { PI } else { 0.0 },
                    23.0,
                    figure_bronze,
                    FigureOptions { left_arm: if j % 3 == 1 { ArmPose::Up } else { ArmPose::Down }, ..FigureOptions::default() },
                );
            }
        }
    }
    for i in (0..28).map(f64::from) {
        let angle = ring_start + ((i + 0.5) * ring_arc) / 28.0;
        mesh.solid(cos(angle) * 21.0, -47.0 + sin(angle) * 21.0, 3.6, 3.6);
    }
}
