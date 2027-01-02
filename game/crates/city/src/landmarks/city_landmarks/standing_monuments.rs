use crate::landmarks::city_landmarks::kit::PEDESTAL_GRANITE;
use shared::geometry::{MeshBuilder, Rgb};
use shared::landmarks::statues::{ArmPose, FigureOptions, add_statue};

/// Памятник Пушкину на площади Искусств
pub fn add_pushkin_monument(mesh: &mut MeshBuilder, monument_bronze: Rgb) {
    mesh.at(882.0, -199.5, -103.0)
        .block(0.0, 0.0, 0.0, 4.6, 0.4, 4.6, 2.0, PEDESTAL_GRANITE)
        .block(0.0, 0.4, 0.0, 2.7, 3.6, 2.7, 16.0, [104.0, 74.0, 70.0])
        .block(0.0, 4.0, 0.0, 3.0, 0.3, 3.0, 16.0, [104.0, 74.0, 70.0]);
    add_statue(
        mesh,
        [0.0, 4.3, 0.0],
        2.1,
        0.0,
        23.0,
        monument_bronze,
        FigureOptions { right_arm: ArmPose::Forward, has_cloak: true, ..FigureOptions::default() },
    );
    mesh.solid(0.0, 0.0, 3.0, 3.0);
}

/// Памятник Ленину на Московской площади
pub fn add_lenin_monument(mesh: &mut MeshBuilder) {
    mesh.at(405.0, -9681.0, 180.0)
        .block(0.0, 0.0, 0.0, 16.0, 0.5, 16.0, 2.0, PEDESTAL_GRANITE)
        .block(0.0, 0.5, 0.0, 11.0, 0.5, 11.0, 2.0, PEDESTAL_GRANITE)
        .block(0.0, 1.0, 0.0, 4.6, 6.6, 4.6, 16.0, [128.0, 84.0, 78.0])
        .block(0.0, 7.6, 0.0, 5.2, 0.5, 5.2, 16.0, [128.0, 84.0, 78.0]);
    add_statue(
        mesh,
        [0.0, 8.1, 0.0],
        4.3,
        0.0,
        23.0,
        [70.0, 72.0, 66.0],
        FigureOptions { right_arm: ArmPose::Forward, has_cloak: true, ..FigureOptions::default() },
    );
    mesh.solid(0.0, 0.0, 5.0, 5.0);
}
