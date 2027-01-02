use std::f64::consts::PI;

use crate::landmarks::city_landmarks::colors::LAMP_GOLD;
use crate::landmarks::city_landmarks::kit::{MAN_BRONZE, add_man};
use crate::landmarks::city_landmarks::saint_isaacs_cathedral::colors::{ISAAC_BRONZE, ISAAC_RED_GRANITE, ISAAC_STONE};
use shared::geometry::{LatheOptions, MeshBuilder};
use shared::js::{cos, sin};
use shared::landmarks::statues::{ColumnShaft, add_column_shaft};

/// Смотровая площадка с перилами
fn add_viewing_gallery(mesh: &mut MeshBuilder) {
    mesh.lathe(0.0, 42.0, 0.0, &[[19.5, 0.0], [19.5, 3.0], [13.3, 3.0]], 15.0, ISAAC_STONE, LatheOptions::segments(48));
    mesh.block(0.0, 42.0, 0.0, 70.6, 0.1, 42.6, 3.0, [132.0, 140.0, 134.0]).block(
        0.0,
        31.6,
        0.0,
        77.4,
        0.08,
        49.4,
        3.0,
        [132.0, 140.0, 134.0],
    );
    mesh.lathe(
        0.0,
        46.02,
        0.0,
        &[[19.24, 0.0], [19.24, 0.07], [19.36, 0.07], [19.36, 0.0]],
        23.0,
        [34.0, 36.0, 38.0],
        LatheOptions { hard: true, ..LatheOptions::segments(72) },
    )
    .lathe(
        0.0,
        45.12,
        0.0,
        &[[19.27, 0.0], [19.27, 0.05], [19.33, 0.05], [19.33, 0.0]],
        23.0,
        [34.0, 36.0, 38.0],
        LatheOptions { hard: true, ..LatheOptions::segments(72) },
    );
    for i in 0..240 {
        let angle = (f64::from(i) / 240.0) * PI * 2.0;
        let is_major = i % 10 == 0;
        mesh.bar(
            [cos(angle) * 19.3, 45.0, sin(angle) * 19.3],
            [cos(angle) * 19.3, if is_major { 46.2 } else { 46.04 }, sin(angle) * 19.3],
            if is_major { 0.045 } else { 0.014 },
            23.0,
            [34.0, 36.0, 38.0],
        );
    }
}

/// Барабан с окнами за кругом колонн, над колоннами статуи
fn add_drum(mesh: &mut MeshBuilder) {
    for i in (0..24).map(f64::from) {
        let angle = (i / 24.0) * PI * 2.0;
        add_column_shaft(
            mesh,
            [cos(angle) * 16.9, 45.0, sin(angle) * 16.9],
            0.74,
            14.0,
            16.0,
            ISAAC_RED_GRANITE,
            ColumnShaft { base: Some((23.0, ISAAC_BRONZE)), capital: Some((23.0, ISAAC_BRONZE)), ..ColumnShaft::default() },
        );
        add_man(mesh, [cos(angle) * 17.0, 62.6, sin(angle) * 17.0], 2.0, 23.0, MAN_BRONZE);
    }
    mesh.lathe(0.0, 45.0, 0.0, &[[13.4, 0.0], [13.4, 14.0]], 15.0, ISAAC_STONE, LatheOptions::segments(48));
    for i in (0..12).map(f64::from) {
        let angle = ((i + 0.5) / 12.0) * PI * 2.0;
        mesh.lathe(
            0.0,
            47.0,
            0.0,
            &[[13.5, 0.0], [13.5, 8.0]],
            18.0,
            [50.0, 54.0, 60.0],
            LatheOptions { start_angle: angle - 0.09, arc: Some(0.18), ..LatheOptions::segments(3) },
        );
    }
}

/// Верхний ярус барабана
fn add_upper_drum(mesh: &mut MeshBuilder) {
    mesh.lathe(
        0.0,
        59.0,
        0.0,
        &[
            [17.8, 0.0],
            [18.4, 1.4],
            [18.4, 2.2],
            [17.6, 2.4],
            [17.6, 3.6],
            [14.0, 3.6],
            [13.6, 4.0],
            [13.6, 14.5],
            [14.6, 15.2],
            [14.6, 16.2],
            [13.4, 16.4],
        ],
        15.0,
        ISAAC_STONE,
        LatheOptions::segments(48),
    );
    for i in (0..24).map(f64::from) {
        let angle = (i / 24.0) * PI * 2.0;
        mesh.lathe(
            0.0,
            65.0,
            0.0,
            &[[13.7, 0.0], [13.7, 5.4]],
            18.0,
            [50.0, 54.0, 60.0],
            LatheOptions { start_angle: angle - 0.05, arc: Some(0.1), ..LatheOptions::segments(2) },
        );
    }
}

/// Золотой купол с рёбрами, фонарь и крест
fn add_gilded_dome(mesh: &mut MeshBuilder) {
    let mut dome_profile = vec![];
    for i in (0..=16).map(f64::from) {
        let angle = (i / 16.0) * 1.42;
        dome_profile.push([cos(angle) * 13.2, sin(angle) * 15.6]);
    }
    mesh.lathe(0.0, 75.2, 0.0, &dome_profile, 11.0, LAMP_GOLD, LatheOptions::segments(48));
    for i in (0..24).map(f64::from) {
        let angle = (i / 24.0) * PI * 2.0;
        for j in (0..11).map(f64::from) {
            let from_lat = (j / 12.0) * 1.42;
            let to_lat = ((j + 1.0) / 12.0) * 1.42;
            mesh.bar(
                [cos(angle) * cos(from_lat) * 13.25, 75.2 + sin(from_lat) * 15.6, sin(angle) * cos(from_lat) * 13.25],
                [cos(angle) * cos(to_lat) * 13.25, 75.2 + sin(to_lat) * 15.6, sin(angle) * cos(to_lat) * 13.25],
                0.17,
                11.0,
                LAMP_GOLD,
            );
        }
    }
    mesh.lathe(
        0.0,
        90.3,
        0.0,
        &[[2.9, 0.0], [2.9, 0.6], [2.3, 0.7], [2.3, 5.0], [2.9, 5.3], [2.6, 5.8], [1.9, 7.2], [0.5, 8.4], [0.2, 9.0]],
        11.0,
        LAMP_GOLD,
        LatheOptions::segments(20),
    )
    .cross(0.0, 98.9, 0.0, 2.6);
}

/// Главный купол
pub fn add_dome(mesh: &mut MeshBuilder) {
    add_viewing_gallery(mesh);
    add_drum(mesh);
    add_upper_drum(mesh);
    add_gilded_dome(mesh);
}
