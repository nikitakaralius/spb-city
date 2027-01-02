use std::f64::consts::PI;

use crate::landmarks::city_landmarks::colors::LAMP_GOLD;
use shared::geometry::{ArchOptions, LatheOptions, LatheUv, MeshBuilder, Rgb, TubeOptions};
use shared::js::{cos, sin};

/// Соборная мечеть
pub fn add_cathedral_mosque(mesh: &mut MeshBuilder) {
    let mosque_tile = [58.0, 150.0, 170.0];
    let mosque_tile_light = [96.0, 186.0, 196.0];
    let mosque_stone = [150.0, 146.0, 138.0];
    let add_dome_ribs =
        |mesh: &mut MeshBuilder, x: f64, y: f64, z: f64, profile: &[[f64; 2]], rib_count: f64, rib_radius: f64, color: Rgb| {
            for i in (0..rib_count as i32).map(f64::from) {
                let angle = (i / rib_count) * PI * 2.0;
                mesh.tube(
                    &profile
                        .iter()
                        .map(|[radius, height]| {
                            [
                                x + cos(angle) * radius,
                                y + height,
                                z + sin(angle) * radius,
                                rib_radius * (0.25 + (0.75 * radius) / profile[1][0]),
                                rib_radius * (0.25 + (0.75 * radius) / profile[1][0]),
                            ]
                        })
                        .collect::<Vec<_>>(),
                    15.0,
                    color,
                    TubeOptions { segments: Some(6), steps: Some(1), open: true, ..TubeOptions::default() },
                );
            }
        };
    mesh.at(455.1, 1792.3, 17.0);
    mesh.lathe(
        0.0,
        16.0,
        0.0,
        &[[8.5, 0.0], [8.5, 9.6]],
        21.0,
        mosque_tile,
        LatheOptions { uv: LatheUv::Turn { u_repeats: 14.0, v_repeats: 3.0 }, ..LatheOptions::segments(40) },
    )
    .lathe(0.0, 25.6, 0.0, &[[8.9, 0.0], [8.9, 0.9], [8.2, 1.0]], 15.0, mosque_tile_light, LatheOptions::segments(40));
    let main_dome_profile = [[8.1, 0.0], [8.7, 1.6], [8.6, 3.4], [7.7, 6.0], [5.9, 8.7], [3.6, 10.9], [1.5, 12.4], [0.15, 13.1]];
    mesh.lathe(0.0, 26.6, 0.0, &main_dome_profile, 15.0, mosque_tile, LatheOptions::segments(40));
    add_dome_ribs(mesh, 0.0, 26.6, 0.0, &main_dome_profile, 36.0, 0.52, mosque_tile_light);
    mesh.lathe(0.0, 39.6, 0.0, &[[0.25, 0.0], [0.12, 2.4], [0.4, 2.8], [0.05, 3.4]], 11.0, LAMP_GOLD, LatheOptions::segments(8));
    {
        let wall_granite = [158.0, 154.0, 148.0];
        let cornice_granite = [134.0, 130.0, 124.0];
        mesh.at(453.1, 1798.8, 17.0);
        mesh.block(0.5, 0.0, 3.8, 32.0, 17.0, 39.0, 2.0, wall_granite)
            .block(0.5, 0.0, 3.8, 32.8, 1.4, 39.8, 2.0, cornice_granite)
            .block(0.5, 15.2, 3.8, 32.3, 1.1, 39.3, 21.0, mosque_tile)
            .block(0.5, 16.6, 3.8, 33.2, 0.8, 40.2, 2.0, cornice_granite)
            .block(-17.0, 0.0, -12.5, 4.0, 13.5, 12.0, 2.0, wall_granite)
            .block(-17.0, 13.5, -12.5, 4.6, 0.5, 12.6, 2.0, cornice_granite)
            .solid(0.5, 3.8, 32.0, 39.0)
            .solid(-17.0, -12.5, 4.0, 12.0);
        let add_arched_window =
            |mesh: &mut MeshBuilder, x: f64, y: f64, z: f64, window_width: f64, window_height: f64, is_side_face: bool| {
                let glass_size = if is_side_face { [0.24, window_height, window_width] } else { [window_width, window_height, 0.24] };
                let frame_size = if is_side_face {
                    [0.16, window_height + 0.5, window_width + 0.7]
                } else {
                    [window_width + 0.7, window_height + 0.5, 0.16]
                };
                mesh.block(x, y - 0.3, z, frame_size[0], frame_size[1], frame_size[2], 2.0, [158.0, 152.0, 144.0]).block(
                    x,
                    y,
                    z,
                    glass_size[0],
                    glass_size[1],
                    glass_size[2],
                    18.0,
                    [34.0, 42.0, 50.0],
                );
                mesh.pediment(
                    x,
                    y + window_height,
                    z,
                    window_width + 0.7,
                    window_width * 0.95,
                    0.2,
                    18.0,
                    [34.0, 42.0, 50.0],
                    if is_side_face { PI / 2.0 } else { 0.0 },
                );
            };
        for [y, window_height, window_width] in [[2.0, 2.6, 1.1], [6.6, 3.0, 1.1], [11.2, 2.4, 0.9]] {
            for i in (0..8).map(f64::from) {
                for x in [-15.5, 16.5] {
                    let z = -13.0 + i * 4.7;
                    if !(x < 0.0 && z < -5.0 && z > -20.0) {
                        add_arched_window(mesh, x, y, z, window_width, window_height, true);
                    }
                }
            }
            for i in (0..6).map(f64::from) {
                add_arched_window(mesh, -11.5 + i * 4.8, y, 23.3, window_width, window_height, false);
            }
            for i in (0..3).map(f64::from) {
                add_arched_window(mesh, -19.0, y * 0.86, -16.2 + i * 3.7, window_width, window_height * 0.85, true);
            }
        }
    }
    mesh.at(448.4, 1816.7, 15.7);
    mesh.arch(
        0.0,
        0.0,
        -2.2,
        [13.6, 22.6, 3.0],
        [7.6, 17.6],
        15.0,
        mosque_stone,
        ArchOptions { inner: Some(mosque_tile), ..ArchOptions::default() },
    )
    .block(0.0, 0.0, -0.5, 8.0, 18.0, 0.4, 21.0, mosque_tile)
    .block(0.0, 22.6, -2.2, 14.4, 0.8, 3.8, 15.0, [172.0, 168.0, 158.0]);
    for side in [1.0, -1.0] {
        mesh.block(side * 5.2, 1.6, -3.75, 1.3, 19.6, 0.12, 21.0, mosque_tile);
    }
    mesh.block(0.0, 18.6, -3.75, 9.0, 2.6, 0.12, 21.0, mosque_tile);
}
