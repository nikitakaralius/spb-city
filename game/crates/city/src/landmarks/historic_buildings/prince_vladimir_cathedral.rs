use std::f64::consts::PI;

use shared::geometry::{LatheOptions, MeshBuilder, Rgb};
use shared::js;

use super::kit::{CHURCH_GOLD, PLINTH_GRANITE, WHITE_STONE, WINDOW_GLASS, add_church_window};

const CATHEDRAL_WHITE: Rgb = [236.0, 232.0, 220.0];

const ROOF_GREEN: Rgb = [74.0, 92.0, 84.0];

/// Стены, крыши и апсида
fn add_walls(mesh: &mut MeshBuilder) {
    mesh.block(9.0, 0.0, 0.0, 33.0, 1.0, 30.0, 2.0, PLINTH_GRANITE)
        .block(-15.0, 0.0, 0.0, 17.0, 1.0, 13.0, 2.0, PLINTH_GRANITE)
        .block(9.0, 1.0, 0.0, 31.0, 15.0, 20.0, 15.0, CATHEDRAL_WHITE)
        .block(9.0, 1.0, 0.0, 20.0, 15.0, 28.0, 15.0, CATHEDRAL_WHITE)
        .block(-13.0, 1.0, 0.0, 14.0, 11.0, 11.0, 15.0, CATHEDRAL_WHITE)
        .block(9.0, 16.0, 0.0, 32.0, 1.0, 21.0, 15.0, WHITE_STONE)
        .block(9.0, 16.0, 0.0, 21.0, 1.0, 29.2, 15.0, WHITE_STONE)
        .block(-13.0, 12.0, 0.0, 14.6, 0.7, 12.0, 15.0, WHITE_STONE)
        .block(9.0, 17.0, 0.0, 29.0, 0.9, 18.0, 3.0, ROOF_GREEN)
        .block(-13.0, 12.7, 0.0, 13.4, 0.8, 10.6, 3.0, ROOF_GREEN)
        .lathe(
            24.0,
            1.0,
            0.0,
            &[[6.4, 0.0], [6.4, 12.0], [6.9, 12.2], [6.9, 12.8], [0.1, 16.0]],
            15.0,
            CATHEDRAL_WHITE,
            LatheOptions::segments(28),
        );
}

/// Окна, пилястры и боковые фронтоны
fn add_sides(mesh: &mut MeshBuilder) {
    for side in [1.0, -1.0] {
        for x in [3.0, 9.0, 15.0] {
            add_church_window(mesh, [x, 3.0, side * 14.05], 2.0, 4.6, false, WHITE_STONE, true);
            add_church_window(mesh, [x, 10.4, side * 14.05], 1.7, 2.6, false, WHITE_STONE, false);
        }
        for x in [-3.5, 21.5] {
            add_church_window(mesh, [x, 3.0, side * 10.05], 1.8, 4.6, false, WHITE_STONE, true);
            add_church_window(mesh, [x, 10.4, side * 10.05], 1.5, 2.6, false, WHITE_STONE, false);
        }
        for x in [-0.6, 6.0, 12.0, 18.6] {
            mesh.block(x, 1.0, side * 14.1, 1.0, 15.0, 0.5, 15.0, WHITE_STONE);
        }
        for x in [-6.0, 24.0] {
            mesh.block(x, 1.0, side * 10.1, 1.0, 15.0, 0.5, 15.0, WHITE_STONE);
        }
        mesh.pediment(9.0, 17.0, side * 13.7, 14.0, 3.4, 1.2, 15.0, CATHEDRAL_WHITE, 0.0);
        for x in [-17.0, -11.0] {
            add_church_window(mesh, [x, 3.0, side * 5.55], 1.5, 4.4, false, WHITE_STONE, true);
        }
    }
}

/// Барабан с окнами, купол и золотая главка
fn add_cathedral_dome(mesh: &mut MeshBuilder, x: f64, z: f64, y: f64, radius: f64, drum_height: f64, cross_size: f64) {
    mesh.lathe(
        x,
        y,
        z,
        &[
            [radius, 0.0],
            [radius, drum_height],
            [radius * 1.12, drum_height + 0.3],
            [radius * 1.12, drum_height + 0.8],
            [radius, drum_height + 0.9],
        ],
        15.0,
        CATHEDRAL_WHITE,
        LatheOptions::segments(24),
    )
    .dome(x, y + drum_height + 0.9, z, radius * 1.02, radius * 0.92, 3.0, ROOF_GREEN, LatheOptions::segments(24))
    .lathe(
        x,
        y + drum_height + 0.9 + radius * 0.88,
        z,
        &[
            [radius * 0.26, 0.0],
            [radius * 0.26, radius * 0.36],
            [radius * 0.34, radius * 0.5],
            [radius * 0.12, radius * 0.85],
            [0.03, radius * 1.05],
        ],
        11.0,
        CHURCH_GOLD,
        LatheOptions::segments(12),
    )
    .cross(x, y + drum_height + 0.9 + radius * 1.9, z, cross_size);
    for i in 0..8 {
        let angle = i as f64 * PI / 4.0;
        mesh.lathe(
            x,
            y + drum_height * 0.18,
            z,
            &[[radius + 0.05, 0.0], [radius + 0.05, drum_height * 0.64]],
            18.0,
            WINDOW_GLASS,
            LatheOptions { start_angle: angle - 0.17, arc: Some(0.34), ..LatheOptions::segments(2) },
        )
        .bar(
            [x + js::cos(angle + 0.39) * (radius + 0.05), y, z + js::sin(angle + 0.39) * (radius + 0.05)],
            [x + js::cos(angle + 0.39) * (radius + 0.05), y + drum_height, z + js::sin(angle + 0.39) * (radius + 0.05)],
            radius * 0.07,
            15.0,
            WHITE_STONE,
        );
    }
}

/// Колокольня в два яруса
fn add_bell_tower(mesh: &mut MeshBuilder) {
    mesh.block(-19.0, 1.0, 0.0, 9.4, 20.0, 9.4, 15.0, CATHEDRAL_WHITE)
        .block(-19.0, 12.0, 0.0, 10.4, 0.7, 10.4, 15.0, WHITE_STONE)
        .block(-19.0, 21.0, 0.0, 10.6, 0.9, 10.6, 15.0, WHITE_STONE)
        .block(-19.0, 21.9, 0.0, 7.6, 11.6, 7.6, 15.0, CATHEDRAL_WHITE)
        .block(-19.0, 33.5, 0.0, 8.8, 0.9, 8.8, 15.0, WHITE_STONE);
    for side in [1.0, -1.0] {
        add_church_window(mesh, [-19.0, 14.0, side * 4.75], 1.7, 4.8, false, WHITE_STONE, true);
        add_church_window(mesh, [-19.0, 23.6, side * 3.85], 2.2, 7.0, false, WHITE_STONE, true);
        add_church_window(mesh, [-19.0 + side * 3.85, 23.6, 0.0], 2.2, 7.0, true, WHITE_STONE, true);
        for side2 in [1.0, -1.0] {
            mesh.block(-19.0 + side * 4.5, 1.0, side2 * 4.5, 1.0, 20.0, 1.0, 15.0, WHITE_STONE).block(
                -19.0 + side * 3.6,
                21.9,
                side2 * 3.6,
                0.9,
                11.6,
                0.9,
                15.0,
                WHITE_STONE,
            );
        }
    }
    add_church_window(mesh, [-23.75, 14.0, 0.0], 1.7, 4.8, true, WHITE_STONE, true);
    mesh.block(-23.8, 1.0, 0.0, 0.3, 6.0, 3.4, 15.0, WHITE_STONE).block(-23.9, 1.0, 0.0, 0.25, 5.0, 2.3, 15.0, [92.0, 62.0, 42.0]);
    add_cathedral_dome(mesh, -19.0, 0.0, 34.4, 2.9, 4.6, 1.1);
}

/// Князь-Владимирский собор
pub fn add_prince_vladimir_cathedral(mesh: &mut MeshBuilder) {
    mesh.at(-1137.0, 1409.0, -8.8);
    add_walls(mesh);
    add_sides(mesh);
    add_cathedral_dome(mesh, 9.6, 0.0, 17.5, 5.8, 8.0, 1.3);
    for side in [1.0, -1.0] {
        for side2 in [1.0, -1.0] {
            add_cathedral_dome(mesh, 9.6 + side * 9.4, side2 * 7.6, 17.3, 3.1, 6.0, 0.9);
        }
    }
    add_bell_tower(mesh);
    mesh.round(9.0, 0.0, 15.0).round(-17.0, 0.0, 6.0);
}
