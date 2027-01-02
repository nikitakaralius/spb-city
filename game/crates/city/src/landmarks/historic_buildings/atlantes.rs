use std::f64::consts::PI;

use shared::geometry::{LatheOptions, MeshBuilder};
use shared::landmarks::statues::{FigureOptions, add_statue};

use super::kit::{PLINTH_GRANITE, WHITE_STONE, WINDOW_GLASS, add_church_window};

fn atlas() -> FigureOptions {
    FigureOptions { is_atlant: true, has_loincloth: true, ..FigureOptions::default() }
}

/// Портик Нового Эрмитажа с десятью атлантами
pub fn add_hermitage_atlantes(mesh: &mut MeshBuilder) {
    mesh.at(66.4, 212.0, 37.2);
    let atlas_granite = [112.0, 116.0, 120.0];
    let portico_stone = [204.0, 196.0, 172.0];
    mesh.block(0.0, 0.0, 2.4, 19.0, 0.45, 5.6, 2.0, PLINTH_GRANITE).block(0.0, 0.45, 2.2, 18.0, 0.4, 4.8, 2.0, PLINTH_GRANITE);
    let atlas_spots =
        [[-7.4, 3.9], [-5.6, 3.9], [-2.0, 3.9], [2.0, 3.9], [5.6, 3.9], [7.4, 3.9], [-7.4, 1.6], [-5.6, 1.6], [5.6, 1.6], [7.4, 1.6]];
    for [x, z] in atlas_spots {
        mesh.block(x, 0.85, z, 1.25, 1.5, 1.25, 2.0, [120.0, 112.0, 108.0]);
        add_statue(mesh, [x, 2.35, z], 2.78, PI / 2.0, 16.0, atlas_granite, atlas());
        mesh.block(x, 7.3, z, 1.2, 0.45, 1.2, 15.0, portico_stone);
    }
    mesh.block(0.0, 7.75, 2.3, 17.6, 1.1, 5.0, 15.0, portico_stone).block(0.0, 8.85, 2.3, 18.4, 0.35, 5.6, 15.0, WHITE_STONE).block(
        0.0,
        9.2,
        4.7,
        17.4,
        0.9,
        0.25,
        15.0,
        portico_stone,
    );
    for side in [1.0, -1.0] {
        mesh.block(side * 8.6, 9.2, 2.4, 0.25, 0.9, 4.8, 15.0, portico_stone);
    }
    for x in [-3.8, 0.0, 3.8] {
        mesh.block(x, 0.85, 0.1, 2.0, 4.6, 0.2, 18.0, [70.0, 52.0, 38.0]);
    }
    mesh.solid(-6.5, 2.8, 3.2, 3.6).solid(6.5, 2.8, 3.2, 3.6).solid(-2.0, 3.9, 1.3, 1.3).solid(2.0, 3.9, 1.3, 1.3);
}

/// Два фасада дворца Белосельских-Белозерских с атлантами
pub fn add_beloselsky_palace(mesh: &mut MeshBuilder) {
    for [x, y, heading, width] in [[1614.9, -684.3, 75.2, 17.0], [1563.0, -698.1, 158.8, 17.0]] {
        mesh.at(x, y, heading + 90.0);
        let cream_trim = [232.0, 212.0, 184.0];
        let palace_pink = [206.0, 128.0, 112.0];
        mesh.block(0.0, 0.0, 0.6, width, 15.2, 1.2, 15.0, palace_pink)
            .block(0.0, 15.2, 0.8, width + 1.0, 0.9, 2.2, 15.0, cream_trim)
            .block(0.0, 5.9, 1.2, width + 0.4, 0.6, 2.6, 15.0, cream_trim);
        for side in [-1.0, 1.0] {
            for share in [0.5, 0.2] {
                let x = side * width * (if share == 0.5 { 0.44 } else { 0.17 });
                mesh.block(x, 0.0, 1.7, 1.1, 1.9, 1.1, 2.0, PLINTH_GRANITE);
                add_statue(mesh, [x, 1.9, 1.75], 2.6, PI / 2.0, 15.0, cream_trim, FigureOptions { is_nude: Some(true), ..atlas() });
                mesh.column(x, 6.5, 1.75, 0.5, 8.7, 15.0, cream_trim);
            }
        }
        for x in [-width * 0.305, 0.0, width * 0.305] {
            add_church_window(mesh, [x, 8.0, 1.25], 1.9, 4.6, false, cream_trim, true);
            mesh.block(
                x,
                0.4,
                1.25,
                if x != 0.0 { 1.8 } else { 2.6 },
                4.4,
                0.2,
                18.0,
                if x != 0.0 { WINDOW_GLASS } else { [70.0, 48.0, 36.0] },
            );
        }
        mesh.pediment(0.0, 16.1, 0.8, width * 0.55, 3.0, 2.0, 15.0, cream_trim, 0.0);
        for side in [-1.0, 1.0] {
            mesh.lathe(
                side * width * 0.42,
                16.1,
                1.0,
                &[[0.6, 0.0], [0.75, 0.9], [0.4, 1.5], [0.1, 2.2]],
                15.0,
                cream_trim,
                LatheOptions::segments(10),
            );
        }
    }
}
