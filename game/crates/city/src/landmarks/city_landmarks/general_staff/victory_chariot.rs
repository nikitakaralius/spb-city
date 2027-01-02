use std::f64::consts::PI;

use shared::geometry::{LatheOptions, MeshBuilder, Rgb};
use shared::js::{cos, sin};
use shared::landmarks::statues::add_double_eagle;
use shared::landmarks::statues::{ArmPose, FigureOptions, HorseOptions, add_horse, add_statue};

const CHARIOT_BRONZE: Rgb = [106.0, 104.0, 80.0];

/// Шестёрка коней
pub fn add_chariot_horses(mesh: &mut MeshBuilder) {
    let cos_turn = cos((36.2 * PI) / 180.0);
    let sin_turn = sin((36.2 * PI) / 180.0);
    for i in 0..6 {
        let along = (f64::from(i) - 2.5) * 2.25;
        let forward = if i == 2 || i == 3 { 2.6 } else { 1.9 };
        mesh.at(
            81.0 + along * cos_turn - sin_turn * forward,
            -109.0 + along * sin_turn + cos_turn * forward,
            126.2 + (f64::from(i) - 2.5) * -5.0,
        );
        add_horse(
            mesh,
            [0.0, 29.5, 0.0],
            1.95,
            23.0,
            CHARIOT_BRONZE,
            HorseOptions { rear_angle: 0.22, is_walking: true, ..HorseOptions::default() },
        );
    }
}

/// Воины, колесница и Слава с орлом на древке
pub fn add_chariot_riders(mesh: &mut MeshBuilder) {
    mesh.at(81.0, -109.0, 36.2 + 180.0);
    for side in [1.0, -1.0] {
        add_statue(
            mesh,
            [side * 7.4, 29.5, 2.4],
            2.3,
            if side > 0.0 { PI * 0.85 } else { PI * 0.15 },
            23.0,
            CHARIOT_BRONZE,
            FigureOptions {
                right_arm: if side < 0.0 { ArmPose::Forward } else { ArmPose::Down },
                left_arm: if side > 0.0 { ArmPose::Forward } else { ArmPose::Down },
                has_cloak: true,
                is_striding: true,
                ..FigureOptions::default()
            },
        );
        mesh.tapered_bar([side * 8.3, 29.4, 2.6], [side * 8.7, 35.4, 2.4], [0.07, 0.05], 23.0, CHARIOT_BRONZE).ball(
            side * 7.4,
            33.8,
            2.4,
            [0.28, 0.38, 0.42],
            23.0,
            CHARIOT_BRONZE,
            8,
        );
    }
    mesh.lathe(
        0.0,
        29.5,
        -1.4,
        &[[1.5, 0.0], [1.6, 0.4], [1.35, 0.6], [1.5, 2.0], [1.7, 2.3]],
        23.0,
        CHARIOT_BRONZE,
        LatheOptions::segments(14),
    );
    add_statue(
        mesh,
        [0.0, 31.6, -1.4],
        2.5,
        PI / 2.0,
        23.0,
        CHARIOT_BRONZE,
        FigureOptions { right_arm: ArmPose::Forward, left_arm: ArmPose::Up, has_wings: true, has_robe: true, ..FigureOptions::default() },
    );
    mesh.bar([0.8, 33.0, -1.0], [0.8, 38.0, -1.0], 0.07, 23.0, CHARIOT_BRONZE).lathe(
        0.8,
        37.0,
        -1.0,
        &[[0.05, 0.0], [0.5, 0.05], [0.5, 0.25], [0.05, 0.3]],
        23.0,
        CHARIOT_BRONZE,
        LatheOptions::segments(8),
    );
    add_double_eagle(mesh, [0.8, 37.7, -1.0], 1.9, 23.0, CHARIOT_BRONZE);
}
