use std::f64::consts::PI;

use shared::geometry::{LatheOptions, MeshBuilder};
use shared::js;
use shared::math::length2;

use super::kit::WHITE_STONE;
use super::portico::{PorticoSpec, add_portico};

/// Пилястры и балюстрада Мраморного дворца
pub fn add_marble_palace_facades(mesh: &mut MeshBuilder) {
    for [ax, ay, bx, by] in [
        [554.0, 692.0, 631.0, 735.0],
        [590.0, 630.0, 554.0, 692.0],
        [660.0, 663.0, 590.0, 630.0],
        [648.0, 691.0, 660.0, 663.0],
        [625.0, 679.0, 648.0, 691.0],
        [612.0, 703.0, 625.0, 679.0],
        [638.0, 717.0, 612.0, 703.0],
        [631.0, 735.0, 638.0, 717.0],
    ] {
        let side_length = length2(bx - ax, by - ay);
        let bay_count = js::max(2.0, js::round(side_length / 5.2));
        mesh.at((ax + bx) / 2.0, (ay + by) / 2.0, js::atan2(ay - by, ax - bx) * 180.0 / PI);
        for i in 0..=bay_count as usize {
            let x = (i as f64 / bay_count - 0.5) * (side_length - 1.6);
            mesh.block(x, 5.7, 0.12, 1.0, 10.0, 0.36, 15.0, [206.0, 150.0, 140.0])
                .block(x, 15.4, 0.16, 1.3, 0.7, 0.5, 15.0, [222.0, 216.0, 206.0])
                .block(x, 5.3, 0.16, 1.3, 0.5, 0.5, 15.0, [222.0, 216.0, 206.0]);
        }
        mesh.block(0.0, 16.2, 0.2, side_length + 0.6, 0.5, 0.8, 15.0, [214.0, 208.0, 198.0]).block(
            0.0,
            18.4,
            0.1,
            side_length,
            0.3,
            0.4,
            15.0,
            [214.0, 208.0, 198.0],
        );
        for i in 0..=bay_count as usize * 2 {
            mesh.block((i as f64 / bay_count / 2.0 - 0.5) * (side_length - 1.0), 17.4, 0.1, 0.28, 1.1, 0.28, 15.0, [214.0, 208.0, 198.0]);
        }
    }
}

/// Таврический дворец: портик и купол
pub fn add_tauride_palace(mesh: &mut MeshBuilder) {
    add_portico(
        mesh,
        3354.4,
        1016.0,
        90.0,
        PorticoSpec {
            column_count: 6,
            width: 22.0,
            column_height: 10.5,
            depth: 4.4,
            wall_color: [240.0, 208.0, 130.0],
            column_radius: 0.8,
            pediment_height: 4.0,
            ..PorticoSpec::PLAIN
        },
    );
    mesh.at(3354.4, 1000.0, 0.0);
    mesh.block(0.0, 9.0, 0.0, 24.0, 4.0, 24.0, 15.0, [240.0, 208.0, 130.0]).block(0.0, 13.0, 0.0, 25.0, 0.8, 25.0, 15.0, WHITE_STONE);
    mesh.lathe(
        0.0,
        13.8,
        0.0,
        &[[10.0, 0.0], [10.0, 6.0], [10.7, 6.3], [10.7, 6.8], [10.2, 7.0]],
        15.0,
        [240.0, 208.0, 130.0],
        LatheOptions::segments(40),
    )
    .dome(0.0, 20.8, 0.0, 10.0, 6.4, 3.0, [92.0, 128.0, 108.0], LatheOptions::segments(40));
    for i in 0..12 {
        mesh.lathe(
            0.0,
            15.0,
            0.0,
            &[[10.06, 0.0], [10.06, 3.6]],
            18.0,
            [52.0, 58.0, 68.0],
            LatheOptions { start_angle: i as f64 * PI / 6.0 + 0.18, arc: Some(0.16), ..LatheOptions::segments(2) },
        );
    }
}

/// Портик Академии наук
pub fn add_academy_of_sciences_portico(mesh: &mut MeshBuilder) {
    add_portico(
        mesh,
        -714.05,
        192.3,
        -55.8,
        PorticoSpec {
            column_count: 8,
            width: 30.0,
            arcade_height: 4.6,
            column_height: 9.6,
            depth: 4.4,
            wall_color: [232.0, 204.0, 132.0],
            column_radius: 0.7,
            pediment_height: 4.2,
            arch_count: Some(7),
        },
    );
}
