use shared::js::{cos, exp, min, pow, sin};

use super::colors::{BODY_RED, CHROME, RUBBER_BLACK, WHITE};
use super::mesh::{CockpitMesh, Part, Place, Skin};

fn hood_height(x: f64, z: f64) -> f64 {
    let along = (-0.7 - z) / 1.38;
    let across = x.abs() / 0.7;
    let rib = 0.014 * exp(-pow((x.abs() - 0.34) / 0.035, 2.0)) * (1.0 - 0.3 * along);
    let lip = if along > 0.97 { (0.03 * (along - 0.97)) / 0.03 } else { 0.0 };
    0.895 - 0.05 * along - 0.03 * along * along - 0.035 * pow(across, 6.0) + rib - lip
}

/// капот, крылья и решётка обдува перед стеклом
pub(super) fn add_hood(mesh: &mut CockpitMesh) {
    mesh.paint(BODY_RED, Skin::BodyPaint);
    mesh.surface(
        |u, v| {
            let z = -0.7 - 1.38 * v;
            let x = (u * 2.0 - 1.0) * (0.7 - 0.02 * v);
            [x, hood_height(x, z), z]
        },
        28,
        14,
    );
    for side in [-1.0, 1.0] {
        mesh.surface(
            |u, v| {
                let z = -0.55 - 1.55 * v;
                let bulge_angle = u * 1.5;
                [
                    side * (0.712 - 0.02 * v + 0.075 * sin(min(bulge_angle, 1.57))),
                    0.868 - 0.045 * v - 0.016 * v * v + 0.012 * sin(min(bulge_angle * 2.0, 3.1)) - 0.12 * (1.0 - cos(bulge_angle)),
                    z,
                ]
            },
            6,
            10,
        );
    }
    mesh.paint(RUBBER_BLACK, Skin::Outside);
    mesh.block([0.0, 0.885, -0.69], [0.68, 0.012, 0.035], 0.008);
    mesh.paint([0.03, 0.03, 0.032], Skin::Outside);
    mesh.surface(|u, v| [(u * 2.0 - 1.0) * 0.5, 0.901 - 0.006 * v, -0.7 - 0.05 * v], 1, 1);
    for slot in 0..14 {
        mesh.block([-0.4 + f64::from(slot) * 0.061, 0.9, -0.735], [0.022, 0.003, 0.012], 0.001);
    }
    mesh.paint(CHROME, Skin::Chrome);
    mesh.block([0.0, 0.812, -2.09], [0.68, 0.008, 0.01], 0.004);
}

/// дворники: детали 5 и 6, их поворачивает шейдер
pub(super) fn add_wipers(mesh: &mut CockpitMesh) {
    for wiper in [Part::LeftWiper, Part::RightWiper] {
        mesh.part = wiper;
        mesh.paint(RUBBER_BLACK, Skin::Outside);
        mesh.tube(&[[0.0, 0.0, -0.012], [0.1, 0.012, -0.022], [0.24, 0.012, -0.016]], 0.0045, 6);
        mesh.block([0.265, 0.012, -0.009], [0.18, 0.004, 0.005], 0.002);
        mesh.block([0.265, 0.012, -0.003], [0.182, 0.0022, 0.004], 0.001);
        mesh.revolve(&[[0.0, -0.026], [0.012, -0.026], [0.014, 0.0]], 10);
    }
    mesh.part = Part::Body;
}

/// боковые зеркала, повёрнутые к глазам водителя
pub(super) fn add_side_mirrors(mesh: &mut CockpitMesh) {
    for side in [-1.0, 1.0] {
        let mirror_position = [side * 0.8, 0.99, -0.4];
        mesh.paint(RUBBER_BLACK, Skin::Outside);
        mesh.tube(&[[side * 0.7, 0.925, -0.41], [side * 0.76, 0.925, -0.425], [side * 0.8, 0.945, -0.43]], 0.012, 8);
        mesh.place = Some(Place::mirror(mirror_position, [side * 0.1, -0.05, 1.0]));
        mesh.paint([0.02, 0.02, 0.022], Skin::Plastic);
        mesh.block([0.0, 0.0, -0.022], [0.085, 0.052, 0.022], 0.018);
        mesh.paint(WHITE, Skin::SideMirror);
        mesh.surface(|u, v| [(u * 2.0 - 1.0) * 0.074, (v * 2.0 - 1.0) * 0.043, 0.0015], 1, 1);
        mesh.place = None;
    }
}
