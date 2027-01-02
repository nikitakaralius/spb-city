use shared::geometry::{ArchOptions, LatheOptions, MeshBuilder, OnionOptions};

use super::kit::{add_church_window, add_windowed_drum};

/// Большая хоральная синагога
pub fn add_choral_synagogue(mesh: &mut MeshBuilder) {
    let synagogue_wall = [202.0, 152.0, 124.0];
    let synagogue_trim = [232.0, 214.0, 190.0];
    mesh.at(-1343.6, -1595.8, 22.7);
    mesh.block(0.0, 0.0, 0.0, 50.0, 14.0, 30.0, 15.0, synagogue_wall)
        .block(4.0, 0.0, 0.0, 22.0, 15.0, 42.0, 15.0, synagogue_wall)
        .block(0.0, 14.0, 0.0, 51.0, 0.8, 31.0, 15.0, synagogue_trim)
        .block(4.0, 15.0, 0.0, 23.0, 0.8, 43.0, 15.0, synagogue_trim);
    let mut band_y = 1.6;
    while band_y < 13.6 {
        for side in [1.0, -1.0] {
            mesh.block(0.0, band_y, side * 15.0, 50.1, 0.5, 0.14, 15.0, synagogue_trim)
                .block(4.0, band_y, side * 21.0, 22.1, 0.5, 0.14, 15.0, synagogue_trim)
                .block(side * 25.0, band_y, 0.0, 0.14, 0.5, 30.1, 15.0, synagogue_trim);
        }
        band_y += 1.7;
    }
    for side in [1.0, -1.0] {
        for x in [-22.0, -17.0, -12.0, 18.5, 22.0] {
            add_church_window(mesh, [x, 4.0, side * 15.1], 1.6, 6.0, false, synagogue_trim, true);
        }
        for x in [-3.0, 4.0, 11.0] {
            add_church_window(mesh, [x, 4.0, side * 21.1], 1.8, 7.0, false, synagogue_trim, true);
        }
    }
    for side in [1.0, -1.0] {
        mesh.block(-23.0, 0.0, side * 10.0, 6.0, 20.0, 6.0, 15.0, synagogue_wall)
            .block(-23.0, 20.0, side * 10.0, 6.8, 0.8, 6.8, 15.0, synagogue_trim)
            .onion(
                -23.0,
                20.8,
                side * 10.0,
                2.6,
                5.6,
                17.0,
                [88.0, 112.0, 104.0],
                OnionOptions { without_cross: true, ..OnionOptions::default() },
            );
    }
    mesh.arch(-25.6, 0.0, 0.0, [2.0, 1.0, 1.0], [0.6, 0.8], 15.0, synagogue_trim, ArchOptions::default()).block(
        -25.1,
        0.4,
        0.0,
        0.3,
        8.4,
        5.0,
        18.0,
        [60.0, 46.0, 38.0],
    );
    add_windowed_drum(mesh, [3.0, 15.7, 0.0], 6.2, 11.3, synagogue_wall, 12.0);
    mesh.onion(
        3.0,
        27.0,
        0.0,
        7.4,
        14.0,
        17.0,
        [88.0, 112.0, 104.0],
        OnionOptions { lathe: LatheOptions::segments(32), without_cross: true },
    );
    mesh.solid(0.0, 0.0, 50.0, 30.0).solid(4.0, 0.0, 22.0, 42.0);
}
