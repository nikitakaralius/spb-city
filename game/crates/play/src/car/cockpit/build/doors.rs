use std::f64::consts::PI;

use shared::js::{pow, sin};

use super::colors::{BLACK_PLASTIC, CHROME, TRIM_BEIGE};
use super::mesh::{CockpitMesh, Place, Skin};

/// Рама двери на высоте y: борт заваливается внутрь к крыше.
fn frame_x(y: f64, side: f64) -> f64 {
    side * (0.672 - (y - 0.93) * 0.24)
}

fn add_front_door_card(mesh: &mut CockpitMesh, side: f64) {
    mesh.paint([0.07, 0.046, 0.034], Skin::Leather);
    mesh.mapped_surface(
        |u, v| {
            let y = 0.27 + v * 0.65;
            [side * (0.71 - 0.035 * pow(v, 3.0)), y, -0.6 + u * 1.0]
        },
        1,
        8,
        [0.0, 3.0, 1.0, 3.0],
    );
    mesh.paint([0.095, 0.062, 0.044], Skin::Leather);
    mesh.place = Some(Place::at([side * 0.697, 0.665, -0.12]).yaw((-side * PI) / 2.0));
    mesh.block([0.0, 0.0, 0.0], [0.36, 0.13, 0.012], 0.012);
    mesh.place = None;
    for slit in 0..7 {
        mesh.paint([0.05, 0.033, 0.025], Skin::Plastic);
        mesh.block([side * 0.683, 0.665, -0.42 + f64::from(slit) * 0.1], [0.003, 0.11, 0.0025], 0.001);
    }
    mesh.paint(BLACK_PLASTIC, Skin::Plastic);
    mesh.block([side * 0.665, 0.915, -0.11], [0.035, 0.014, 0.5], 0.01);
    mesh.paint(CHROME, Skin::Chrome);
    mesh.block([side * 0.673, 0.931, -0.11], [0.006, 0.003, 0.5], 0.002);
    mesh.paint(BLACK_PLASTIC, Skin::Plastic);
    mesh.block([side * 0.655, 0.725, 0.02], [0.035, 0.018, 0.15], 0.014);
}

fn add_door_handles(mesh: &mut CockpitMesh, side: f64) {
    mesh.paint(CHROME, Skin::Chrome);
    mesh.place = Some(Place::at([side * 0.678, 0.8, -0.27]).yaw((-side * PI) / 2.0));
    mesh.block([0.0, 0.0, 0.004], [0.045, 0.017, 0.004], 0.004);
    mesh.block([-side * 0.01, 0.0, 0.014], [0.03, 0.007, 0.004], 0.004);
    mesh.place = Some(Place::at([side * 0.68, 0.6, -0.2]).yaw((-side * PI) / 2.0));
    mesh.revolve(&[[0.0, 0.022], [0.019, 0.02], [0.022, 0.0]], 16);
    mesh.tube(&[[0.0, 0.0, 0.02], [0.05, 0.055, 0.026], [0.062, 0.07, 0.026]], 0.005, 7);
    mesh.paint(BLACK_PLASTIC, Skin::Plastic);
    mesh.revolve_at(&[[0.0, 0.056], [0.011, 0.053], [0.012, 0.03]], 12, [0.062, 0.07, 0.0]);
    mesh.place = None;
    mesh.paint(BLACK_PLASTIC, Skin::Plastic);
    mesh.tube(&[[side * 0.668, 0.93, 0.3], [side * 0.668, 0.968, 0.3]], 0.005, 6);
}

fn add_front_window_frame(mesh: &mut CockpitMesh, side: f64) {
    mesh.paint([0.03, 0.03, 0.032], Skin::Plastic);
    mesh.tube(&[[frame_x(0.93, side), 0.93, -0.4], [frame_x(1.23, side), 1.23, -0.33]], 0.007, 6);
    mesh.tube(
        &[
            [frame_x(0.93, side), 0.93, -0.63],
            [frame_x(1.29, side), 1.29, -0.2],
            [frame_x(1.315, side), 1.315, -0.13],
            [frame_x(1.318, side), 1.318, 0.3],
        ],
        0.011,
        6,
    );
}

fn add_middle_pillar(mesh: &mut CockpitMesh, side: f64) {
    mesh.paint(TRIM_BEIGE, Skin::Cloth);
    mesh.surface(
        |u, v| {
            let y = 0.88 + v * 0.46;
            let across = u * 2.0 - 1.0;
            [frame_x(y, side) + side * 0.012 - side * 0.05 * pow(1.0 - pow(across.abs(), 4.0), 0.5), y, 0.41 + across * 0.062]
        },
        10,
        5,
    );
    mesh.paint([0.03, 0.03, 0.032], Skin::Plastic);
    mesh.block([side * 0.675, 0.6, 0.425], [0.02, 0.32, 0.06], 0.012);
    mesh.paint([0.045, 0.045, 0.05], Skin::Plastic);
    mesh.place = Some(Place::at([frame_x(1.17, side) - side * 0.047, 1.17, 0.41]).yaw((-side * PI) / 2.0));
    mesh.block([0.0, 0.0, 0.0], [0.02, 0.032, 0.007], 0.005);
    mesh.paint(CHROME, Skin::Chrome);
    mesh.revolve(&[[0.0, 0.012], [0.009, 0.011], [0.011, 0.006]], 12);
    mesh.place = None;
    mesh.paint([0.045, 0.045, 0.05], Skin::Plastic);
    mesh.block([side * 0.655, 0.5, 0.41], [0.012, 0.05, 0.022], 0.005);
}

fn add_rear_side_panel(mesh: &mut CockpitMesh, side: f64) {
    mesh.paint([0.07, 0.046, 0.034], Skin::Leather);
    mesh.mapped_surface(
        |u, v| {
            let y = 0.27 + v * 0.65;
            [side * (0.71 - 0.035 * pow(v, 3.0)), y, 0.45 + u * 0.65]
        },
        1,
        6,
        [0.0, 3.0, 1.0, 3.0],
    );
    mesh.paint([0.095, 0.062, 0.044], Skin::Leather);
    mesh.place = Some(Place::at([side * 0.697, 0.665, 0.74]).yaw((-side * PI) / 2.0));
    mesh.block([0.0, 0.0, 0.0], [0.22, 0.13, 0.012], 0.012);
    mesh.place = None;
    mesh.paint(BLACK_PLASTIC, Skin::Plastic);
    mesh.block([side * 0.665, 0.915, 0.77], [0.035, 0.014, 0.33], 0.01);
}

fn add_sill_and_door_pocket(mesh: &mut CockpitMesh, side: f64) {
    mesh.paint([0.034, 0.034, 0.037], Skin::Plastic);
    mesh.block([side * 0.69, 0.3, 0.02], [0.045, 0.022, 0.66], 0.012);
    mesh.block([side * 0.69, 0.3, 0.78], [0.045, 0.022, 0.34], 0.012);
    mesh.paint(CHROME, Skin::Chrome);
    mesh.block([side * 0.668, 0.323, -0.1], [0.016, 0.002, 0.42], 0.001);
    mesh.paint([0.05, 0.05, 0.055], Skin::Plastic);
    mesh.block([side * 0.682, 0.43, -0.16], [0.022, 0.06, 0.27], 0.014);
    mesh.paint(BLACK_PLASTIC, Skin::Plastic);
    mesh.block([side * 0.675, 0.49, -0.16], [0.02, 0.004, 0.255], 0.003);
    mesh.place = Some(Place::at([side * 0.69, 0.45, 0.255]).yaw((-side * PI) / 2.0));
    mesh.paint([0.03, 0.03, 0.033], Skin::Plastic);
    mesh.revolve(&[[0.0, 0.014], [0.05, 0.014], [0.062, 0.008], [0.066, -0.01]], 20);
    mesh.paint([0.075, 0.075, 0.08], Skin::Plastic);
    for row in -3..4 {
        let height = f64::from(row) * 0.014;
        mesh.block([0.0, height, 0.015], [(0.05 * 0.05 - pow(height, 2.0)).sqrt(), 0.0022, 0.002], 0.001);
    }
    mesh.place = None;
}

fn add_rear_window_frame(mesh: &mut CockpitMesh, side: f64) {
    mesh.paint([0.036, 0.036, 0.039], Skin::Plastic);
    mesh.block([side * 0.705, 0.6, -0.71], [0.025, 0.34, 0.12], 0.012);
    mesh.paint([0.07, 0.046, 0.034], Skin::Leather);
    mesh.block([side * 0.7, 0.6, 1.33], [0.03, 0.34, 0.27], 0.02);
    mesh.tube(&[[frame_x(0.93, side), 0.93, 0.95], [frame_x(1.3, side), 1.3, 0.93], [frame_x(1.31, side), 1.31, 0.45]], 0.01, 6);
    mesh.paint(TRIM_BEIGE, Skin::Cloth);
    mesh.surface(
        |u, v| {
            let y = 0.89 + v * 0.45;
            [frame_x(y, side) * (1.0 - 0.1 * u * u) - side * 0.02 * sin(u * PI), y, 0.94 + u * (0.6 - v * 0.33)]
        },
        6,
        6,
    );
}

/// двери и борта: обивка, ручки, рамы окон, стойки, пороги
pub(super) fn add_doors(mesh: &mut CockpitMesh) {
    for side in [-1.0, 1.0] {
        add_front_door_card(mesh, side);
        add_door_handles(mesh, side);
        add_front_window_frame(mesh, side);
        add_middle_pillar(mesh, side);
        add_rear_side_panel(mesh, side);
        add_sill_and_door_pocket(mesh, side);
        add_rear_window_frame(mesh, side);
    }
}
