use std::f64::consts::PI;

use shared::geometry::{ArchOptions, LatheOptions, MeshBuilder};
use shared::js;
use shared::landmarks::statues::{RoofFigure, add_roof_figure};

use super::kit::{CHURCH_GOLD, GREEN_ROOF, PLINTH_GRANITE, WHITE_STONE, add_church_window, add_windowed_drum};
use super::portico::{PorticoSpec, add_portico};

/// Костёл святой Екатерины на Невском
pub fn add_catherine_church(mesh: &mut MeshBuilder) {
    let catherine_yellow = [236.0, 214.0, 150.0];
    mesh.at(738.4, -381.1, 76.0);
    mesh.block(2.0, 0.0, 0.0, 56.0, 18.0, 24.0, 15.0, catherine_yellow)
        .block(4.0, 0.0, 0.0, 16.0, 18.0, 39.0, 15.0, catherine_yellow)
        .block(2.0, 18.0, 0.0, 57.0, 0.9, 25.0, 15.0, WHITE_STONE)
        .block(4.0, 18.0, 0.0, 17.0, 0.9, 40.0, 15.0, WHITE_STONE)
        .block(2.0, 18.9, 0.0, 54.0, 0.5, 22.0, 3.0, GREEN_ROOF);
    mesh.at(738.4, -381.1, -14.0);
    mesh.arch(0.0, 0.0, 29.0, [16.0, 21.0, 4.0], [8.6, 17.0], 15.0, catherine_yellow, ArchOptions::default())
        .block(0.0, 21.0, 29.0, 17.4, 1.0, 5.0, 15.0, WHITE_STONE)
        .block(0.0, 22.0, 29.0, 14.0, 2.6, 3.0, 15.0, catherine_yellow)
        .block(0.0, 0.0, 26.9, 8.6, 17.0, 0.2, 15.0, [214.0, 190.0, 130.0]);
    for side in [1.0, -1.0] {
        mesh.block(side * 5.6, 0.0, 31.6, 2.2, 0.6, 2.2, 2.0, PLINTH_GRANITE)
            .column(side * 5.6, 0.6, 31.6, 0.7, 15.6, 15.0, WHITE_STONE)
            .block(side * 5.6, 16.2, 31.2, 2.4, 1.4, 2.6, 15.0, WHITE_STONE);
        add_roof_figure(mesh, [side * 4.6, 24.6, 29.0], 2.6, 15.0, WHITE_STONE, RoofFigure { variant: 1, ..RoofFigure::default() });
        add_church_window(mesh, [side * 10.0, 3.0, 24.1], 1.8, 5.0, false, WHITE_STONE, true);
        add_church_window(mesh, [side * 10.0, 11.0, 24.1], 1.8, 4.0, false, WHITE_STONE, true);
    }
    add_church_window(mesh, [0.0, 8.0, 27.1], 3.6, 6.4, false, WHITE_STONE, true);
    mesh.block(0.0, 0.4, 27.1, 3.0, 5.0, 0.3, 18.0, [70.0, 52.0, 40.0]);
    mesh.at(738.4, -381.1, 76.0);
    add_windowed_drum(mesh, [4.0, 19.0, 0.0], 7.0, 9.0, catherine_yellow, 12.0);
    mesh.dome(4.0, 28.0, 0.0, 7.6, 7.4, 3.0, [92.0, 116.0, 108.0], LatheOptions::segments(32))
        .lathe(4.0, 35.2, 0.0, &[[1.4, 0.0], [1.4, 2.6], [1.8, 2.8], [0.1, 4.4]], 15.0, WHITE_STONE, LatheOptions::segments(12))
        .cross(4.0, 39.4, 0.0, 1.8);
    mesh.solid(2.0, 0.0, 56.0, 24.0).solid(4.0, 0.0, 16.0, 39.0);
}

/// Армянская церковь на Невском
pub fn add_armenian_church(mesh: &mut MeshBuilder) {
    let armenian_blue = [126.0, 178.0, 206.0];
    mesh.at(919.1, -408.8, -14.0);
    mesh.block(0.0, 0.0, 0.0, 30.0, 13.4, 16.0, 15.0, armenian_blue).block(0.0, 0.0, 0.0, 30.4, 1.0, 16.4, 2.0, PLINTH_GRANITE).block(
        0.0,
        13.4,
        0.0,
        31.0,
        0.9,
        17.0,
        15.0,
        WHITE_STONE,
    );
    for side in [1.0, -1.0] {
        for x in [8.0, 12.6] {
            add_church_window(mesh, [side * x, 2.4, 8.05], 1.5, 4.0, false, WHITE_STONE, true);
            add_church_window(mesh, [side * x, 8.4, 8.05], 1.4, 2.6, false, WHITE_STONE, true);
        }
    }
    add_church_window(mesh, [0.0, 1.0, 8.05], 2.2, 5.0, false, WHITE_STONE, true);
    add_portico(
        mesh,
        919.1 + 8.05 * js::cos(-104.0 * (PI / 180.0)),
        -408.8 + 8.05 * js::sin(-104.0 * (PI / 180.0)),
        -104.0,
        PorticoSpec {
            column_count: 4,
            width: 12.0,
            column_height: 11.0,
            wall_color: armenian_blue,
            depth: 3.4,
            pediment_height: 3.2,
            column_radius: 0.6,
            ..PorticoSpec::PLAIN
        },
    );
    mesh.at(919.1, -408.8, -14.0);
    add_windowed_drum(mesh, [0.0, 14.3, 0.0], 3.6, 5.0, armenian_blue, 8.0);
    mesh.dome(0.0, 19.3, 0.0, 3.9, 3.6, 3.0, [96.0, 112.0, 112.0], LatheOptions::segments(24))
        .lathe(0.0, 22.8, 0.0, &[[0.7, 0.0], [0.7, 1.6], [0.1, 2.6]], 11.0, CHURCH_GOLD, LatheOptions::segments(8))
        .cross(0.0, 25.6, 0.0, 1.2)
        .solid(0.0, 0.0, 30.0, 16.0);
}
