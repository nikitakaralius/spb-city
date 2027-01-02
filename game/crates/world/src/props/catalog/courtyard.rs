use shared::geometry::PropMesh;

use super::IRON;

/// подъезд с козырьком и лавкой
pub fn porch(mesh: &mut PropMesh) {
    let concrete_color = [0.36, 0.35, 0.34, 0.0];
    mesh.block([0.0, 0.0, 0.9], [2.6, 0.18, 1.8], concrete_color);
    mesh.block([0.0, 0.0, 2.0], [2.6, 0.09, 0.5], concrete_color);
    mesh.block([0.0, 2.62, 0.85], [2.7, 0.16, 1.9], concrete_color);
    for x in [-1.2, 1.2] {
        mesh.block([x, 0.18, 1.6], [0.1, 2.45, 0.1], [0.12, 0.14, 0.15, 0.0]);
    }
    mesh.block([1.05, 0.18, 0.5], [0.5, 0.75, 0.5], [0.1, 0.13, 0.11, 0.0]);
    mesh.block([-2.3, 0.0, 1.6], [1.7, 0.42, 0.4], [0.27, 0.17, 0.09, 0.0]);
    mesh.block([0.0, 2.5, 0.6], [0.3, 0.08, 0.3], [1.0, 0.8, 0.5, 0.7]);
}

/// скамейка с урной
pub fn bench(mesh: &mut PropMesh) {
    let wood_color = [0.24, 0.15, 0.08, 0.0];
    for x in [-0.75, 0.75] {
        mesh.block([x, 0.0, 0.0], [0.07, 0.42, 0.42], IRON);
        mesh.block([x, 0.42, -0.2], [0.06, 0.42, 0.06], IRON);
    }
    for slat_index in 0..4 {
        mesh.block([0.0, 0.42, -0.15 + f64::from(slat_index) * 0.115], [1.9, 0.035, 0.09], wood_color);
    }
    for slat_index in 0..3 {
        mesh.block([0.0, 0.52 + f64::from(slat_index) * 0.13, -0.235 - f64::from(slat_index) * 0.02], [1.9, 0.09, 0.03], wood_color);
    }
    mesh.cylinder([1.55, 0.0, 0.0], &[[0.2, 0.0], [0.24, 0.62], [0.26, 0.64]], [0.05, 0.07, 0.06, 0.0], 9, [1.0, 1.0]);
}
