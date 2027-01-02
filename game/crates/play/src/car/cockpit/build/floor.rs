use super::colors::BLACK_PLASTIC;
use super::mesh::{CockpitMesh, Skin};

/// пол, коврики и педали
pub(super) fn add_floor(mesh: &mut CockpitMesh) {
    mesh.paint([0.02, 0.02, 0.022], Skin::Cloth);
    mesh.paint([0.036, 0.036, 0.04], Skin::Cloth);
    mesh.surface(|u, v| [(u * 2.0 - 1.0) * 0.74, 0.29, -0.82 + v * 2.42], 1, 1);
    mesh.surface(|u, v| [(u * 2.0 - 1.0) * 0.74, 0.28 + v * 0.64, -0.8 + v * 0.08], 1, 1);
    mesh.surface(|u, v| [(u * 2.0 - 1.0) * 0.7, 0.28 + v * 0.17, -0.6 - v * 0.17], 1, 1);
    for side in [-1.0, 1.0] {
        for [mat_z, mat_half_length] in [[-0.27, 0.27], [0.68, 0.15]] {
            mesh.paint([0.022, 0.022, 0.024], Skin::Plastic);
            mesh.block([side * 0.4, 0.296, mat_z], [0.235, 0.008, mat_half_length], 0.006);
            mesh.paint([0.05, 0.05, 0.054], Skin::Plastic);
            for rib in 0..if mat_half_length > 0.2 { 9 } else { 5 } {
                mesh.block([side * 0.4, 0.305, mat_z - mat_half_length + 0.045 + f64::from(rib) * 0.057], [0.2, 0.003, 0.006], 0.002);
            }
        }
    }
    for [pedal_x, pedal_y] in [[-0.5, 0.46], [-0.38, 0.46], [-0.25, 0.45]] {
        mesh.paint(BLACK_PLASTIC, Skin::Plastic);
        mesh.block([pedal_x, pedal_y, -0.55], if pedal_x > -0.3 { [0.02, 0.05, 0.006] } else { [0.032, 0.028, 0.006] }, 0.004);
        mesh.tube(&[[pedal_x, pedal_y + 0.02, -0.56], [pedal_x, pedal_y + 0.18, -0.62]], 0.006, 5);
    }
}
