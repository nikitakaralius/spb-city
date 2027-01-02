use std::f64::consts::PI;

use shared::geometry::{LatheOptions, MeshBuilder, Rgb};

use super::church::add_church;
use super::kit::{CHURCH_GOLD, PLINTH_GRANITE, WHITE_STONE, add_church_window};
use super::orthodox_church_list::ORTHODOX_CHURCHES;

/// Только у первого в списке две колокольни у входа.
const TWIN_TOWER_CHURCH: usize = 0;

/// Ярусная колокольня сбоку от входа
fn add_tiered_bell_tower(mesh: &mut MeshBuilder, side: f64, body_length: f64, width: f64, wall_color: Rgb) {
    let x = -body_length / 2.0 + 5.4;
    let z = side * (width / 2.0 - 9.6);
    let mut y = 0.0;
    for [size, height] in [[10.0, 25.0], [8.0, 10.0], [6.4, 9.0]] {
        mesh.block(x, y, z, size, height, size, 15.0, wall_color).block(
            x,
            y + height - 0.8,
            z,
            size + 1.0,
            0.8,
            size + 1.0,
            15.0,
            WHITE_STONE,
        );
        if y != 0.0 {
            for face in [1.0, -1.0] {
                add_church_window(mesh, [x, y + 2.0, z + face * (size / 2.0 + 0.02)], 2.0, height - 4.4, false, WHITE_STONE, true);
                add_church_window(mesh, [x + face * (size / 2.0 + 0.02), y + 2.0, z], 2.0, height - 4.4, true, WHITE_STONE, true);
            }
        }
        y += height;
    }
    mesh.dome(x, y, z, 3.2, 3.4, 3.0, [104.0, 112.0, 112.0], LatheOptions::segments(18)).lathe(
        x,
        y + 3.2,
        z,
        &[[0.6, 0.0], [0.5, 1.4], [0.06, 6.0]],
        11.0,
        CHURCH_GOLD,
        LatheOptions::segments(8),
    );
}

/// Портик между колокольнями
fn add_portico_between_towers(mesh: &mut MeshBuilder, body_length: f64) {
    mesh.block(-body_length / 2.0 - 1.0, 0.0, 0.0, 4.0, 0.5, 15.0, 2.0, PLINTH_GRANITE).columns(
        [-body_length / 2.0 - 1.6, -6.0],
        [-body_length / 2.0 - 1.6, 6.0],
        6,
        0.5,
        0.8,
        15.0,
        15.0,
        WHITE_STONE,
    );
    mesh.block(-body_length / 2.0 - 1.0, 15.5, 0.0, 3.4, 2.0, 15.0, 15.0, WHITE_STONE).pediment(
        -body_length / 2.0 - 1.0,
        17.5,
        0.0,
        16.0,
        3.6,
        3.6,
        15.0,
        WHITE_STONE,
        PI / 2.0,
    );
}

/// Православные храмы, у части по две колокольни
pub fn add_orthodox_churches(mesh: &mut MeshBuilder) {
    for (i, place) in ORTHODOX_CHURCHES.iter().enumerate() {
        add_church(mesh, place);
        if i == TWIN_TOWER_CHURCH {
            add_tiered_bell_tower(mesh, 1.0, place.body_length, place.width, place.church.wall_color);
            add_portico_between_towers(mesh, place.body_length);
            add_tiered_bell_tower(mesh, -1.0, place.body_length, place.width, place.church.wall_color);
        }
    }
}
