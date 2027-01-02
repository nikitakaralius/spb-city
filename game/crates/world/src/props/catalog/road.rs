use shared::geometry::PropMesh;

use super::add_face;

/// светофор
pub fn traffic_light(mesh: &mut PropMesh) {
    let housing_color = [0.03, 0.035, 0.035, 0.0];
    mesh.cylinder([0.0, 0.0, 0.0], &[[0.11, 0.0], [0.075, 0.3], [0.06, 3.4]], [0.16, 0.17, 0.17, 0.0], 7, [1.0, 1.0]);
    mesh.block([0.0, 2.45, 0.12], [0.34, 0.98, 0.2], housing_color);
    for (height, lamp_color) in [(3.12, [1.0, 0.06, 0.03, 0.95]), (2.8, [1.0, 0.62, 0.05, 0.95]), (2.48, [0.06, 1.0, 0.4, 0.95])] {
        mesh.cylinder([0.0, height + 0.12, 0.235], &[[0.105, -0.105], [0.105, 0.105]], lamp_color, 10, [1.0, 0.12]);
        mesh.block([0.0, height + 0.25, 0.3], [0.28, 0.03, 0.2], housing_color);
    }
    for side in [-1.0, 1.0] {
        mesh.block([side * 0.23, 2.4, 0.1], [0.06, 1.1, 0.02], [0.75, 0.75, 0.72, 0.0]);
    }
}

fn add_sign_polygon(mesh: &mut PropMesh, outline: &[[f64; 2]], color: [f64; 4], z: f64) {
    let corners: Vec<_> = outline.iter().map(|&[x, y]| [x, y, z]).collect();
    add_face(mesh, &corners, [0.0, 0.0, 1.0], color);
}

/// знак пешеходного перехода
pub fn crossing_sign(mesh: &mut PropMesh) {
    let sign_blue = [0.03, 0.14, 0.5, 0.0];
    let sign_white = [0.85, 0.86, 0.86, 0.0];
    let sign_black = [0.02, 0.02, 0.025, 0.0];
    mesh.cylinder([0.0, 0.0, -0.05], &[[0.035, 0.0], [0.035, 2.36]], [0.4, 0.41, 0.42, 0.0], 6, [1.0, 1.0]);
    mesh.block([0.0, 2.3, 0.0], [0.68, 0.68, 0.025], sign_blue);
    mesh.block([0.0, 2.3, -0.016], [0.68, 0.68, 0.004], [0.31, 0.33, 0.34, 0.0]);
    add_sign_polygon(mesh, &[[-0.29, 2.35], [0.29, 2.35], [0.0, 2.92]], sign_white, 0.018);
    add_sign_polygon(mesh, &[[-0.035, 2.72], [0.035, 2.72], [0.035, 2.66], [-0.035, 2.66]], sign_black, 0.024);
    add_sign_polygon(mesh, &[[-0.05, 2.65], [0.03, 2.65], [0.045, 2.52], [-0.03, 2.52]], sign_black, 0.024);
    add_sign_polygon(mesh, &[[-0.03, 2.53], [0.02, 2.53], [-0.08, 2.38], [-0.12, 2.38]], sign_black, 0.024);
    add_sign_polygon(mesh, &[[-0.01, 2.53], [0.045, 2.53], [0.1, 2.38], [0.06, 2.38]], sign_black, 0.024);
}

/// остановка с рекламным щитом
pub fn bus_stop(mesh: &mut PropMesh) {
    let frame_color = [0.13, 0.15, 0.16, 0.0];
    for x in [-1.9, 0.0, 1.9] {
        for z in [-0.6, 0.55] {
            if z < 0.0 || x != 0.0 {
                mesh.block([x, 0.0, z], [0.07, 2.35, 0.07], frame_color);
            }
        }
    }
    mesh.block([0.0, 2.35, 0.0], [4.1, 0.1, 1.5], frame_color);
    for height in [0.35, 1.2, 2.05] {
        mesh.block([0.0, height, -0.6], [3.8, 0.05, 0.03], frame_color);
        mesh.block([-1.9, height, -0.1], [0.03, 0.05, 0.8], frame_color);
    }
    mesh.block([0.0, 1.45, -0.6], [3.8, 0.14, 0.012], [0.8, 0.82, 0.82, 0.0]);
    mesh.block([0.0, 0.42, -0.3], [2.4, 0.06, 0.36], [0.3, 0.2, 0.11, 0.0]);
    for x in [-1.0, 1.0] {
        mesh.block([x, 0.0, -0.3], [0.06, 0.42, 0.3], frame_color);
    }
    mesh.block([1.9, 0.25, -0.05], [0.14, 2.05, 1.25], frame_color);
    for side in [1.0, -1.0] {
        let corners = [[1.0, 0.0], [-1.0, 0.0], [-1.0, 1.0], [1.0, 1.0]].map(|[z, y]: [f64; 2]| {
            let place = [1.9 + side * 0.075, 0.35 + y * 1.85, -0.05 + z * side * 0.55];
            let color = [if z > 0.0 { 0.0 } else { 1.0 }, y, if side > 0.0 { 0.0 } else { 1.0 }, 0.66];
            mesh.add_vertex(place, [side, 0.0, 0.0], color)
        });
        mesh.add_quad(corners);
    }
    mesh.cylinder([2.9, 0.0, 0.6], &[[0.04, 0.0], [0.035, 2.8]], frame_color, 6, [1.0, 1.0]);
    mesh.block([2.9, 2.25, 0.6], [0.5, 0.62, 0.04], [0.93, 0.75, 0.08, 0.0]);
}
