use std::f64::consts::PI;

use shared::js::{max, min, pow, sin};

use super::REAR_MIRROR;
use super::colors::{BLACK_PLASTIC, CHROME, RUBBER_BLACK, TRIM_BEIGE, WHITE};
use super::mesh::{CockpitMesh, Place, Skin};

fn pillar_x(y: f64, side: f64) -> f64 {
    side * (0.655 - (y - 0.92) * 0.27)
}

fn pillar_z(y: f64) -> f64 {
    -0.67 + (y - 0.92) * 1.2
}

fn roof_height(x: f64) -> f64 {
    1.345 - 0.05 * pow(x.abs() / 0.6, 3.0)
}

/// стойки лобового стекла
pub(super) fn add_windshield_pillars(mesh: &mut CockpitMesh) {
    mesh.paint([0.16, 0.155, 0.145], Skin::Cloth);
    for side in [-1.0, 1.0] {
        mesh.surface(
            |u, v| {
                let y = 0.9 + v * 0.44;
                [pillar_x(y, side) + side * (-0.012 + 0.05 * u), y, pillar_z(y) + 0.05 * u + 0.012 * sin(u * PI)]
            },
            4,
            6,
        );
        mesh.paint(RUBBER_BLACK, Skin::Plastic);
        mesh.tube(
            &[
                [pillar_x(0.915, side) - side * 0.012, 0.915, pillar_z(0.915) + 0.004],
                [pillar_x(1.325, side) - side * 0.012, 1.325, pillar_z(1.325) + 0.004],
            ],
            0.007,
            6,
        );
        mesh.paint([0.16, 0.155, 0.145], Skin::Cloth);
    }
}

/// потолок с закруглениями над дверями
pub(super) fn add_headliner(mesh: &mut CockpitMesh) {
    mesh.paint(TRIM_BEIGE, Skin::Cloth);
    mesh.surface(
        |u, v| {
            let z = -0.185 + v * 1.36;
            let x = (u * 2.0 - 1.0) * (0.56 + 0.02 * sin(v * PI));
            let front_round = min(1.0, v * 9.0);
            [x, roof_height(x) - 0.03 * pow(1.0 - front_round, 2.0) - 0.03 * pow(max(0.0, (v - 0.88) / 0.12), 2.0), z]
        },
        14,
        16,
    );
    for side in [-1.0, 1.0] {
        mesh.surface(
            |u, v| {
                let z = -0.15 + v * 1.3;
                [side * (0.565 + 0.045 * u), roof_height(0.56) - 0.004 - 0.055 * u * u, z]
            },
            4,
            8,
        );
    }
}

/// солнцезащитные козырьки
pub(super) fn add_sun_visors(mesh: &mut CockpitMesh) {
    for side in [-1.0, 1.0] {
        mesh.place = Some(Place::at([side * 0.3, 1.316, -0.165]).pitch(1.18));
        mesh.paint([0.3, 0.29, 0.265], Skin::Leather);
        mesh.block([0.0, 0.055, 0.0], [0.2, 0.062, 0.009], 0.008);
        mesh.place = None;
        mesh.paint(CHROME, Skin::Chrome);
        mesh.tube(&[[side * 0.09, 1.325, -0.172], [side * 0.5, 1.322, -0.168]], 0.004, 6);
    }
}

/// зеркало заднего вида и плафон
pub(super) fn add_rear_mirror(mesh: &mut CockpitMesh) {
    mesh.place = Some(Place::mirror(REAR_MIRROR, [0.0, -0.075, 1.0]));
    mesh.paint(BLACK_PLASTIC, Skin::Plastic);
    mesh.block([0.0, 0.0, -0.016], [0.118, 0.031, 0.014], 0.012);
    mesh.paint(WHITE, Skin::RearMirror);
    mesh.surface(|u, v| [(u * 2.0 - 1.0) * 0.111, (v * 2.0 - 1.0) * 0.0255, 0.0005], 1, 1);
    mesh.place = None;
    mesh.paint(BLACK_PLASTIC, Skin::Plastic);
    mesh.tube(&[[REAR_MIRROR[0], REAR_MIRROR[1] + 0.01, REAR_MIRROR[2] - 0.02], [0.0, 1.3, -0.215], [0.0, 1.335, -0.19]], 0.007, 8);
    mesh.paint([0.5, 0.48, 0.4], Skin::Cloth);
    mesh.block([0.0, 1.336, 0.42], [0.05, 0.008, 0.03], 0.006);
}
