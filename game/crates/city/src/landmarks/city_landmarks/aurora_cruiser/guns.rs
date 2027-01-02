use crate::landmarks::city_landmarks::aurora_cruiser::kit::{FITTINGS_DARK, SHIP_GREY};
use shared::geometry::{LatheOptions, MeshBuilder};

/// Орудия вдоль борта
pub fn add_side_guns(mesh: &mut MeshBuilder, side: f64) {
    for gun_x in [-9.6, 4.4, -17.0, 11.7] {
        mesh.block(gun_x, 7.0, side * 6.2, 1.5, 1.7, 1.3, 40.0, SHIP_GREY).tapered_bar(
            [gun_x, 8.2, side * 6.6],
            [gun_x + 0.6, 8.5, side * 9.6],
            [0.13, 0.09],
            23.0,
            FITTINGS_DARK,
        );
    }
}

/// Носовое орудие и четыре кормовых
pub fn add_deck_guns(mesh: &mut MeshBuilder) {
    mesh.lathe(48.5, 9.4, 0.0, &[[1.5, 0.0], [1.5, 0.4]], 23.0, FITTINGS_DARK, LatheOptions::segments(16))
        .block(48.2, 9.8, 0.0, 2.2, 1.9, 2.6, 40.0, SHIP_GREY)
        .tapered_bar([49.2, 10.9, 0.0], [55.4, 11.7, 0.0], [0.2, 0.12], 23.0, FITTINGS_DARK);
    for anchor_x in [-45.3, -36.8] {
        for anchor_z in [1.9, -1.9] {
            mesh.lathe(anchor_x, 5.5, anchor_z, &[[1.0, 0.0], [1.0, 0.4]], 23.0, FITTINGS_DARK, LatheOptions::segments(12))
                .block(anchor_x, 5.9, anchor_z, 1.8, 1.7, 1.8, 40.0, SHIP_GREY)
                .tapered_bar([anchor_x - 0.8, 6.9, anchor_z], [anchor_x - 5.0, 7.4, anchor_z * 1.25], [0.15, 0.1], 23.0, FITTINGS_DARK);
        }
    }
}
