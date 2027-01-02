use crate::landmarks::petrogradsky_islands::place_between::place_between;
use shared::geometry::{MeshBuilder, TubeOptions};

/// Портик Каменноостровского театра
pub fn add_kamenny_island_theatre(mesh: &mut MeshBuilder) {
    mesh.at(-2273.7, 4203.6, 247.3);
    let pink_color = [190.0, 166.0, 156.0];
    let white_color = [232.0, 230.0, 226.0];
    mesh.block(0.0, 0.0, 2.0, 22.0, 0.9, 4.6, 2.0, [150.0, 146.0, 140.0])
        .block(0.0, 0.0, 4.6, 20.0, 0.45, 1.2, 2.0, [150.0, 146.0, 140.0])
        .columns([-9.4, 3.4], [9.4, 3.4], 8, 0.9, 0.52, 9.0, 15.0, white_color)
        .block(0.0, 9.9, 1.8, 21.4, 1.4, 4.0, 15.0, white_color)
        .block(0.0, 11.3, 1.8, 22.2, 0.35, 4.8, 15.0, white_color)
        .pediment(0.0, 11.65, 1.6, 21.8, 4.7, 4.2, 15.0, pink_color, 0.0);
    for side in [1.0, -1.0] {
        mesh.bar([side * 11.3, 11.7, 3.9], [0.0, 16.6, 3.9], 0.28, 15.0, white_color)
            .tube(
                &[
                    [side * 0.5, 12.6, 3.9, 0.16],
                    [side * 1.1, 13.4, 3.95, 0.18],
                    [side * 0.7, 14.3, 3.95, 0.14],
                    [side * 1.0, 15.0, 3.9, 0.1],
                ],
                15.0,
                white_color,
                TubeOptions { segments: Some(6), ..TubeOptions::default() },
            )
            .tube(
                &[[side * 1.2, 12.5, 3.9, 0.2], [side * 3.0, 13.0, 3.95, 0.24], [side * 5.0, 12.4, 3.9, 0.1]],
                15.0,
                white_color,
                TubeOptions { segments: Some(6), ..TubeOptions::default() },
            );
    }
    for i in (-1..2).map(f64::from) {
        mesh.bar([i * 0.25, 12.7, 3.95], [i * 0.25, 14.6, 3.95], 0.05, 15.0, white_color).block(
            i * 3.9,
            0.9,
            0.1,
            1.7,
            3.2,
            0.2,
            15.0,
            [96.0, 84.0, 78.0],
        );
    }
    mesh.solid(0.0, 2.0, 22.0, 4.6);
}

/// Колоннада и портик Каменноостровского дворца
pub fn add_kamenny_island_palace(mesh: &mut MeshBuilder) {
    let colonnade_white = [236.0, 234.0, 226.0];
    let pediment_yellow = [232.0, 206.0, 140.0];
    place_between(mesh, [-616.8, 4529.0], [-606.6, 4548.4]);
    mesh.block(0.0, 0.0, 1.7, 23.0, 1.6, 3.6, 2.0, [176.0, 170.0, 160.0])
        .columns([-9.6, 2.7], [9.6, 2.7], 8, 1.6, 0.58, 9.6, 15.0, colonnade_white)
        .block(0.0, 11.2, 1.4, 22.4, 1.6, 3.6, 15.0, colonnade_white)
        .block(0.0, 12.8, 1.4, 23.0, 0.4, 4.2, 15.0, colonnade_white);
    for i in (0..24).map(f64::from) {
        mesh.block(-10.6 + i * 0.92, 13.2, 2.9, 0.3, 0.8, 0.3, 15.0, colonnade_white);
    }
    mesh.block(0.0, 14.0, 2.9, 22.4, 0.25, 0.45, 15.0, colonnade_white).solid(0.0, 1.7, 23.0, 3.6);
    place_between(mesh, [-630.6, 4559.6], [-640.0, 4541.6]);
    mesh.block(0.0, 0.0, 1.8, 18.0, 1.2, 4.4, 2.0, [176.0, 170.0, 160.0])
        .columns([-7.4, 3.0], [7.4, 3.0], 6, 1.2, 0.58, 9.8, 15.0, colonnade_white)
        .block(0.0, 11.0, 1.5, 17.0, 1.5, 3.8, 15.0, colonnade_white)
        .pediment(0.0, 12.5, 1.5, 17.4, 3.2, 4.2, 15.0, pediment_yellow, 0.0)
        .solid(0.0, 1.8, 18.0, 4.4);
}
