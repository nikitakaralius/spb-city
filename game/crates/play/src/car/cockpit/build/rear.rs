use std::f64::consts::PI;

use shared::js::{min, pow, sin};

use super::colors::{BLACK_PLASTIC, CHROME, TRIM_BEIGE};
use super::mesh::{CockpitMesh, Place, Skin};

/// подголовники передних кресел
pub(super) fn add_headrests(mesh: &mut CockpitMesh) {
    for seat_x in [-0.36, 0.36] {
        mesh.paint([0.11, 0.072, 0.05], Skin::Leather);
        mesh.place = Some(Place::at([seat_x, 1.135, 0.665]).pitch(-0.2));
        mesh.block([0.0, 0.0, 0.0], [0.125, 0.056, 0.035], 0.028);
        mesh.place = None;
        mesh.paint(CHROME, Skin::Chrome);
        for side in [-1.0, 1.0] {
            mesh.tube(&[[seat_x + side * 0.06, 1.03, 0.655], [seat_x + side * 0.06, 1.1, 0.66]], 0.005, 6);
        }
    }
}

/// задний диван
pub(super) fn add_rear_seat(mesh: &mut CockpitMesh) {
    mesh.paint([0.12, 0.078, 0.053], Skin::Leather);
    mesh.mapped_surface(
        |u, v| {
            let across = u * 2.0 - 1.0;
            [across * 0.69, 0.47 + 0.09 * pow(1.0 - pow(across.abs(), 10.0), 0.5) + 0.02 * v, 0.82 + v * 0.46]
        },
        14,
        4,
        [0.0, 0.0, 2.0, 1.0],
    );
    mesh.mapped_surface(
        |u, v| {
            let across = u * 2.0 - 1.0;
            let angle = (v * PI) / 2.0;
            [
                across * 0.69,
                0.29 + 0.18 * sin(angle) + 0.09 * pow(1.0 - pow(across.abs(), 10.0), 0.5) * pow(v, 4.0),
                0.84 - 0.045 * sin(v * PI) - 0.02 * v,
            ]
        },
        14,
        5,
        [0.0, 2.5, 1.0, 2.5],
    );
    mesh.mapped_surface(
        |u, v| {
            let across = u * 2.0 - 1.0;
            [
                across * 0.685,
                0.48 + v * 0.47,
                1.2 + v * 0.14 - 0.07 * pow(1.0 - pow(across.abs(), 10.0), 0.5) * sin(min(1.0, v * 1.02) * PI * 0.62 + 0.3),
            ]
        },
        16,
        7,
        [0.0, 0.0, 2.0, 1.0],
    );
}

/// полка с динамиками и стойки заднего стекла
pub(super) fn add_rear_shelf(mesh: &mut CockpitMesh) {
    mesh.paint([0.05, 0.045, 0.04], Skin::Cloth);
    mesh.surface(|u, v| [(u * 2.0 - 1.0) * 0.7, 0.95 - 0.012 * v, 1.3 + v * 0.3], 2, 1);
    mesh.surface(|u, v| [(u * 2.0 - 1.0) * 0.74, 0.28 + v * 0.68, 1.585], 1, 1);
    for side in [-1.0, 1.0] {
        mesh.paint(BLACK_PLASTIC, Skin::Plastic);
        mesh.place = Some(Place::at([side * 0.42, 0.947, 1.42]).pitch(-PI / 2.0));
        mesh.revolve(&[[0.0, 0.012], [0.06, 0.012], [0.075, 0.0]], 20);
        mesh.place = None;
    }
    mesh.paint(TRIM_BEIGE, Skin::Cloth);
    for side in [-1.0, 1.0] {
        mesh.surface(
            |u, v| {
                let y = 0.93 + v * 0.4;
                [side * (0.63 - (y - 0.93) * 0.3 - 0.05 * u), y, 1.5 - (y - 0.92) * 0.7 - 0.05 * (1.0 - u)]
            },
            2,
            4,
        );
    }
    mesh.surface(|u, v| [(u * 2.0 - 1.0) * 0.58, 1.28 + 0.06 * v, 1.22 - v * 0.16], 4, 3);
}
