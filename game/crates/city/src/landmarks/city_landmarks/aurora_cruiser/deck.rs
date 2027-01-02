use crate::landmarks::city_landmarks::aurora_cruiser::kit::{FITTINGS_DARK, PORTHOLE_COLOR, SHIP_GREY};
use crate::landmarks::city_landmarks::kit::RAIL_COLOR;
use shared::geometry::{LatheOptions, MeshBuilder, TubeOptions};

/// Шлюпки на шлюпбалках
pub fn add_boats(mesh: &mut MeshBuilder, side: f64) {
    for boat_x in [-14.0, -3.0, 7.5, 17.0] {
        mesh.tube(
            &[
                [boat_x - 3.6, 10.6, side * 5.2, 0.12, 0.12],
                [boat_x - 2.4, 10.45, side * 5.2, 0.6, 0.7],
                [boat_x, 10.4, side * 5.2, 0.72, 0.9],
                [boat_x + 2.4, 10.45, side * 5.2, 0.6, 0.7],
                [boat_x + 3.6, 10.7, side * 5.2, 0.12, 0.12],
            ],
            40.0,
            [226.0, 226.0, 218.0],
            TubeOptions { segments: Some(8), ..TubeOptions::default() },
        );
        for davit_x in [-2.2, 2.2] {
            mesh.bar([boat_x + davit_x, 7.0, side * 4.6], [boat_x + davit_x, 11.8, side * 4.9], 0.09, 23.0, SHIP_GREY).bar(
                [boat_x + davit_x, 11.8, side * 4.9],
                [boat_x + davit_x, 12.0, side * 5.6],
                0.07,
                23.0,
                SHIP_GREY,
            );
        }
    }
}

/// Раструбы вентиляции
pub fn add_vents(mesh: &mut MeshBuilder, side: f64) {
    for vent_x in [25.0, -23.5, -18.0, 1.2] {
        mesh.lathe(vent_x, 7.0, side * 3.6, &[[0.45, 0.0], [0.45, 2.6]], 40.0, SHIP_GREY, LatheOptions::segments(10))
            .ball(vent_x + 0.25, 9.8, side * 3.6, [0.6, 0.62, 0.6], 40.0, SHIP_GREY, 10)
            .tapered_bar([vent_x + 0.55, 9.85, side * 3.6], [vent_x + 0.95, 9.95, side * 3.6], [0.5, 0.56], 18.0, [120.0, 40.0, 34.0]);
    }
}

/// Шпиль и якорь на носу
pub fn add_anchor(mesh: &mut MeshBuilder, side: f64) {
    mesh.lathe(54.0, 9.4, side * 1.2, &[[0.4, 0.0], [0.3, 0.4], [0.4, 0.8]], 23.0, FITTINGS_DARK, LatheOptions::segments(8))
        .bar([57.0, 7.4, side * 2.55], [56.8, 4.9, side * 2.75], 0.15, 23.0, FITTINGS_DARK)
        .tube(
            &[
                [55.8, 5.7, side * 3.1, 0.05],
                [56.0, 5.0, side * 3.1, 0.17],
                [56.8, 4.6, side * 2.85, 0.2],
                [57.6, 5.0, side * 2.6, 0.17],
                [57.8, 5.7, side * 2.55, 0.05],
            ],
            23.0,
            FITTINGS_DARK,
            TubeOptions { segments: Some(7), steps: Some(2), ..TubeOptions::default() },
        )
        .bar([56.3, 7.0, side * 2.95], [57.7, 7.0, side * 2.5], 0.1, 23.0, FITTINGS_DARK);
}

/// Ходовая рубка с мостиками
pub fn add_bridge(mesh: &mut MeshBuilder) {
    mesh.block(31.2, 7.0, 0.0, 7.6, 5.0, 8.0, 40.0, SHIP_GREY)
        .block(31.2, 12.0, 0.0, 5.6, 2.6, 6.4, 40.0, SHIP_GREY)
        .block(31.6, 14.6, 0.0, 7.0, 0.25, 12.4, 40.0, SHIP_GREY)
        .block(31.2, 12.0, 0.0, 7.6, 0.2, 13.0, 40.0, SHIP_GREY);
    for side in [1.0, -1.0] {
        for i in (0..5).map(f64::from) {
            mesh.block(34.02, 12.9, -2.4 + i * 1.2, 0.06, 1.0, 0.9, 18.0, PORTHOLE_COLOR);
        }
        for i in (0..4).map(f64::from) {
            mesh.block(29.1 + i * 1.3, 12.9, side * 3.22, 0.95, 1.0, 0.06, 18.0, PORTHOLE_COLOR);
        }
        mesh.rail(&[[27.8, side * 6.3], [34.8, side * 6.1]], 12.2, 1.05, RAIL_COLOR).rail(
            &[[28.2, side * 6.0], [35.0, side * 6.0]],
            14.85,
            1.05,
            RAIL_COLOR,
        );
    }
    mesh.rail(&[[35.0, 6.0], [35.0, -6.0]], 14.85, 1.05, RAIL_COLOR).rail(&[[34.8, 6.1], [34.8, -6.1]], 12.2, 1.05, RAIL_COLOR);
}

/// Надстройки посередине и на корме
pub fn add_cabins(mesh: &mut MeshBuilder) {
    mesh.block(2.0, 7.0, 0.0, 44.0, 2.2, 7.6, 40.0, SHIP_GREY)
        .block(-27.5, 5.5, 0.0, 9.0, 3.6, 7.0, 40.0, SHIP_GREY)
        .block(-28.0, 9.1, 0.0, 6.0, 0.2, 10.0, 40.0, SHIP_GREY)
        .rail(&[[-25.0, 5.0], [-31.0, 5.0], [-31.0, -5.0], [-25.0, -5.0]], 9.3, 1.05, RAIL_COLOR);
    for side in [1.0, -1.0] {
        for i in (0..12).map(f64::from) {
            mesh.tapered_bar([-17.0 + i * 3.4, 8.3, side * 3.8], [-17.0 + i * 3.4, 8.3, side * 3.86], [0.22, 0.02], 18.0, PORTHOLE_COLOR);
        }
    }
}
