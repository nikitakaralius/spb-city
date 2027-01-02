use shared::geometry::PropMesh;

use super::add_face;

const FRONT: [f64; 3] = [0.0, 0.0, 1.0];

/// слуховое окно на крыше
pub fn dormer(mesh: &mut PropMesh) {
    let roof_color = [0.13, 0.125, 0.12, 0.0];
    let wall_color = [0.42, 0.38, 0.3, 0.0];
    mesh.block([0.0, -0.35, -0.75], [1.1, 1.07, 1.5], wall_color);
    for side in [1.0, -1.0] {
        let slope = [[side * 0.74, 0.7, 0.14], [0.0, 1.2, 0.14], [0.0, 1.2, -2.8], [side * 0.74, 0.7, -1.7]];
        add_face(mesh, &slope, [side * 0.56, 0.83, 0.0], roof_color);
    }
    add_face(mesh, &[[-0.55, 0.72, 0.005], [0.55, 0.72, 0.005], [0.0, 1.16, 0.005]], FRONT, wall_color);
    let window = [[-0.34, 0.08, 0.012], [0.34, 0.08, 0.012], [0.34, 0.68, 0.012], [-0.34, 0.68, 0.012]];
    add_face(mesh, &window, FRONT, [0.022, 0.026, 0.032, 0.0]);
    mesh.block([0.0, 0.06, 0.02], [0.05, 0.64, 0.03], wall_color);
    mesh.block([0.0, 0.42, 0.02], [0.68, 0.05, 0.03], wall_color);
}

/// телевизионная антенна
pub fn antenna(mesh: &mut PropMesh) {
    let metal_color = [0.16, 0.165, 0.17, 0.0];
    mesh.cylinder([0.0, -0.4, 0.0], &[[0.025, 0.0], [0.018, 3.8]], metal_color, 5, [1.0, 1.0]);
    for [height, width] in [[2.2, 1.1], [2.5, 1.0], [2.8, 0.9], [3.1, 0.8]] {
        mesh.block([0.0, height, 0.0], [width, 0.025, 0.025], metal_color);
    }
    mesh.block([0.0, 2.62, 0.0], [0.025, 0.03, 1.0], metal_color);
}

/// кирпичная труба
pub fn chimney(mesh: &mut PropMesh) {
    let brick_color = [0.33, 0.22, 0.17, 0.4];
    mesh.block([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], brick_color);
    mesh.block([0.0, 1.0, 0.0], [1.12, 0.08, 1.12], [0.45, 0.43, 0.4, 0.0]);
}
