use std::f64::consts::PI;

use shared::js::{cos, sin};

use super::Sign;
use super::colors::{BLACK_PLASTIC, CHROME, DARK_GRAY, WHITE};
use super::mesh::{CockpitMesh, Part, Place, Skin};

/// решётки обдува салона
pub(super) fn add_air_vents(mesh: &mut CockpitMesh) {
    mesh.place = Some(Place::at([0.09, 0.862, -0.394]).pitch(-0.1));
    mesh.paint(WHITE, Skin::Picture);
    mesh.decal([-0.075, 0.0, 0.003], 0.066, 0.021, Sign::AirVent);
    mesh.decal([0.075, 0.0, 0.003], 0.066, 0.021, Sign::AirVent);
    mesh.paint(DARK_GRAY, Skin::Plastic);
    mesh.block([0.0, 0.0, -0.004], [0.152, 0.028, 0.006], 0.004);
    mesh.place = Some(Place::at([0.62, 0.862, -0.394]).pitch(-0.1));
    mesh.paint(WHITE, Skin::Picture);
    mesh.decal([-0.03, 0.0, 0.003], 0.05, 0.021, Sign::AirVent);
    mesh.place = None;
}

/// печка, магнитола, часы и кнопки
pub(super) fn add_radio_panel(mesh: &mut CockpitMesh) {
    mesh.place = Some(Place::at([0.09, 0.74, -0.415]).pitch(-0.12));
    mesh.paint([0.034, 0.034, 0.037], Skin::Plastic);
    mesh.block([0.0, -0.02, -0.02], [0.178, 0.115, 0.03], 0.01);
    mesh.paint(WHITE, Skin::Picture);
    mesh.decal([-0.02, 0.052, 0.0115], 0.128, 0.03, Sign::HeaterPanel);
    mesh.decal([-0.02, -0.022, 0.0115], 0.128, 0.036, Sign::Radio);
    mesh.paint([0.04, 0.04, 0.043], Skin::Plastic);
    mesh.block([0.142, 0.05, 0.012], [0.026, 0.026, 0.004], 0.003);
    mesh.paint(WHITE, Skin::Picture);
    mesh.disc([0.142, 0.05, 0.0165], 0.022, Sign::Clock);
    mesh.decal([0.0, -0.083, 0.0115], 0.088, 0.02, Sign::Switches);
    mesh.paint(CHROME, Skin::Chrome);
    for knob_x in [-0.1255, 0.0855] {
        mesh.revolve_at(&[[0.0, 0.034], [0.012, 0.033], [0.0135, 0.012]], 16, [knob_x, -0.022, 0.0]);
    }
    mesh.block([0.0, -0.112, 0.011], [0.09, 0.003, 0.003], 0.001);
    mesh.place = None;
}

/// бардачок
pub(super) fn add_glovebox(mesh: &mut CockpitMesh) {
    mesh.place = Some(Place::at([0.45, 0.735, -0.431]).pitch(-0.09));
    mesh.paint(DARK_GRAY, Skin::Plastic);
    mesh.block([0.0, 0.0, 0.004], [0.165, 0.066, 0.008], 0.006);
    mesh.paint(CHROME, Skin::Chrome);
    mesh.revolve_at(&[[0.0, 0.022], [0.011, 0.021], [0.013, 0.012]], 14, [0.0, 0.042, 0.0]);
    mesh.paint(WHITE, Skin::Picture);
    mesh.decal([0.09, -0.036, 0.0125], 0.05, 0.0125, Sign::Badge);
    mesh.place = None;
}

/// тоннель в полу и гармошка рычага передач
pub(super) fn add_tunnel(mesh: &mut CockpitMesh) {
    mesh.paint([0.03, 0.03, 0.033], Skin::Plastic);
    mesh.surface(
        |u, v| {
            let angle = (u * 2.0 - 1.0) * 1.5;
            [sin(angle) * 0.13, 0.36 + 0.13 * cos(angle), -0.62 + v * 1.35]
        },
        8,
        3,
    );
    mesh.block([0.09, 0.6, -0.47], [0.15, 0.075, 0.06], 0.02);
    mesh.paint([0.018, 0.018, 0.02], Skin::Leather);
    let boot_center = [0.0, 0.485, -0.12];
    for fold in 0..5 {
        let fold_radius = 0.075 - f64::from(fold) * 0.012;
        let fold_y = boot_center[1] + f64::from(fold) * 0.014;
        mesh.place = Some(Place::at([boot_center[0], fold_y, boot_center[2]]).pitch(-PI / 2.0));
        mesh.revolve(&[[fold_radius, 0.0], [fold_radius * 0.93, 0.012], [fold_radius - 0.013, 0.014]], 16);
        mesh.place = None;
    }
}

/// рычаг передач: деталь 4
pub(super) fn add_gear_lever(mesh: &mut CockpitMesh) {
    mesh.part = Part::GearLever;
    mesh.paint(CHROME, Skin::Chrome);
    mesh.tube(&[[0.0, 0.0, 0.0], [0.0, 0.13, 0.0], [0.0, 0.2, 0.012]], 0.0065, 8);
    mesh.paint([0.022, 0.022, 0.024], Skin::Plastic);
    mesh.place = Some(Place::at([0.0, 0.222, 0.014]).pitch(-PI / 2.0 + 0.1));
    mesh.revolve(&[[0.012, -0.03], [0.024, -0.012], [0.027, 0.006], [0.02, 0.02]], 18);
    mesh.paint(WHITE, Skin::Picture);
    mesh.disc([0.0, 0.0, 0.0205], 0.0205, Sign::GearKnob);
    mesh.place = None;
    mesh.part = Part::Body;
}

/// ручник
pub(super) fn add_handbrake(mesh: &mut CockpitMesh) {
    mesh.paint(BLACK_PLASTIC, Skin::Plastic);
    mesh.tube(&[[0.0, 0.5, 0.36], [0.0, 0.58, 0.2], [0.0, 0.605, 0.12]], 0.013, 8);
    mesh.paint(CHROME, Skin::Chrome);
    mesh.tube(&[[0.0, 0.605, 0.12], [0.0, 0.612, 0.1]], 0.007, 8);
}
