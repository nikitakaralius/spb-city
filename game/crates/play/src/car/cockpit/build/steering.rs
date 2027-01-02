use std::f64::consts::PI;

use shared::js::{cos, min, pow, sin};

use super::colors::{BLACK_PLASTIC, CHROME};
use super::mesh::{CockpitMesh, Part, Place, Skin};
use super::{STEERING_WHEEL, STEERING_WHEEL_TILT};

fn add_spoke(mesh: &mut CockpitMesh, spoke_angle: f64) {
    let sin_spoke = sin(spoke_angle);
    let cos_spoke = cos(spoke_angle);
    mesh.paint([0.022, 0.022, 0.024], Skin::Plastic);
    let spoke_half_width = if spoke_angle == PI { 0.021 } else { 0.024 };
    mesh.surface(
        |u, v| {
            let radial = 0.03 + v * 0.155;
            let lateral = (u * 2.0 - 1.0) * spoke_half_width * (1.0 - 0.25 * v);
            [
                sin_spoke * radial + cos_spoke * lateral,
                cos_spoke * radial - sin_spoke * lateral,
                -0.034 * pow(1.0 - v, 1.6) + 0.007 * cos((u * 2.0 - 1.0) * 1.5),
            ]
        },
        5,
        8,
    );
    mesh.paint(CHROME, Skin::Chrome);
    for strip_offset in [-0.008, 0.008] {
        mesh.tube(
            &[
                [sin_spoke * 0.07 + cos_spoke * strip_offset, cos_spoke * 0.07 - sin_spoke * strip_offset, -0.008],
                [sin_spoke * 0.16 + cos_spoke * strip_offset, cos_spoke * 0.16 - sin_spoke * strip_offset, 0.004],
            ],
            0.0018,
            5,
        );
    }
}

/// руль: деталь 1, его поворачивает шейдер
pub(super) fn add_steering_wheel(mesh: &mut CockpitMesh) {
    mesh.part = Part::Wheel;
    mesh.paint([0.018, 0.018, 0.02], Skin::Plastic);
    let on_rim = |angle: f64| [sin(angle) * 0.19, cos(angle) * 0.19, 0.0];
    let rim: [_; 48] = std::array::from_fn(|k| on_rim((k as f64 / 48.0) * 2.0 * PI));
    mesh.ring(&rim, 0.0118, 10);
    for side in [-1.0, 1.0] {
        let grip: [_; 9] = std::array::from_fn(|k| on_rim(side * (1.25 + k as f64 * 0.07)));
        mesh.tapered_tube(&grip, |t| 0.0106 + 0.0038 * min(1.0, 9.0 * t * (1.0 - t)), 10);
    }
    for spoke_angle in [PI / 2.0, -PI / 2.0, PI] {
        add_spoke(mesh, spoke_angle);
    }
    mesh.paint([0.026, 0.026, 0.029], Skin::Plastic);
    mesh.block([0.0, -0.004, -0.012], [0.062, 0.046, 0.02], 0.017);
    mesh.paint(CHROME, Skin::Chrome);
    mesh.block([0.0, -0.004, 0.0075], [0.034, 0.0025, 0.0015], 0.001);
    mesh.paint([0.03, 0.03, 0.033], Skin::Plastic);
    mesh.revolve(&[[0.034, -0.1], [0.034, -0.03]], 16);
    mesh.part = Part::Body;
}

/// рулевая колонка с подрулевыми рычагами и замок зажигания
pub(super) fn add_steering_column(mesh: &mut CockpitMesh) {
    mesh.place = Some(Place::at(STEERING_WHEEL).pitch(-STEERING_WHEEL_TILT));
    mesh.paint(BLACK_PLASTIC, Skin::Plastic);
    mesh.block([0.0, -0.012, -0.14], [0.052, 0.045, 0.085], 0.022);
    for side in [-1.0, 1.0] {
        mesh.tapered_tube(
            &[[side * 0.045, 0.004, -0.085], [side * 0.13, 0.022, -0.07], [side * 0.172, 0.03, -0.058]],
            |t| 0.005 + 0.0025 * t,
            7,
        );
    }
    mesh.place = None;
    mesh.paint(CHROME, Skin::Chrome);
    mesh.place = Some(Place::at([-0.27, 0.775, -0.245]).pitch(-0.3));
    mesh.revolve(&[[0.0, 0.012], [0.012, 0.01], [0.013, -0.01]], 14);
    mesh.place = None;
}
