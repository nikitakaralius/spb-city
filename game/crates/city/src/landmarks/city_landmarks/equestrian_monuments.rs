use crate::landmarks::city_landmarks::kit::PEDESTAL_GRANITE;
use shared::geometry::{MeshBuilder, Rgb};
use shared::landmarks::statues::{ArmPose, FigureOptions, HorseOptions, add_horse, add_statue};

/// Памятник Петру Первому у Михайловского замка
pub fn add_peter_monument(mesh: &mut MeshBuilder, monument_bronze: Rgb) {
    mesh.at(1268.0, 18.5, -71.0)
        .block(0.0, 0.0, 0.0, 6.4, 0.6, 4.0, 2.0, PEDESTAL_GRANITE)
        .block(0.0, 0.6, 0.0, 4.8, 4.4, 2.5, 16.0, [150.0, 138.0, 132.0])
        .block(0.0, 1.6, 0.0, 3.4, 2.2, 2.6, 23.0, monument_bronze)
        .block(0.0, 5.0, 0.0, 5.6, 0.5, 3.1, 16.0, [170.0, 160.0, 152.0]);
    add_horse(
        mesh,
        [0.0, 5.5, 0.0],
        1.65,
        23.0,
        monument_bronze,
        HorseOptions { rear_angle: 0.02, is_walking: true, ..HorseOptions::default() },
    );
    add_statue(
        mesh,
        [-0.3, 5.5 + 2.75, 0.0],
        1.6,
        0.0,
        23.0,
        monument_bronze,
        FigureOptions { right_arm: ArmPose::Forward, has_cloak: true, is_seated: true, ..FigureOptions::default() },
    );
    mesh.solid(0.0, 0.0, 6.0, 4.0);
}

/// Памятник Александру Третьему у Мраморного дворца
pub fn add_alexander_third_monument(mesh: &mut MeshBuilder, monument_bronze: Rgb) {
    mesh.at(649.5, 706.0, 29.4).block(0.0, 0.0, 0.0, 6.0, 0.8, 3.4, 2.0, [132.0, 66.0, 54.0]).block(
        0.0,
        0.8,
        0.0,
        4.6,
        2.2,
        2.2,
        2.0,
        [150.0, 76.0, 62.0],
    );
    add_horse(mesh, [0.0, 3.0, 0.0], 1.6, 23.0, monument_bronze, HorseOptions::default());
    add_statue(mesh, [-0.3, 5.66, 0.0], 1.75, 0.0, 23.0, monument_bronze, FigureOptions { is_seated: true, ..FigureOptions::default() });
    mesh.solid(0.0, 0.0, 5.0, 3.0);
}

/// Памятник Александру Невскому
pub fn add_alexander_nevsky_monument(mesh: &mut MeshBuilder, monument_bronze: Rgb) {
    mesh.at(3878.5, -1721.5, 120.0).block(0.0, 0.0, 0.0, 7.0, 1.0, 4.6, 2.0, PEDESTAL_GRANITE).block(
        0.0,
        1.0,
        0.0,
        5.0,
        5.0,
        2.7,
        2.0,
        [130.0, 92.0, 84.0],
    );
    add_horse(
        mesh,
        [0.0, 6.0, 0.0],
        1.7,
        23.0,
        monument_bronze,
        HorseOptions { rear_angle: 0.1, is_walking: true, ..HorseOptions::default() },
    );
    add_statue(
        mesh,
        [-0.3, 8.85, 0.0],
        1.7,
        0.0,
        23.0,
        monument_bronze,
        FigureOptions { right_arm: ArmPose::Up, has_cloak: true, is_seated: true, ..FigureOptions::default() },
    );
    mesh.solid(0.0, 0.0, 6.0, 4.0);
}
