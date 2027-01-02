//! Детская площадка: горка и качели с песочницей.

use shared::geometry::PropMesh;

use super::struts::add_strut;

const RED: [f64; 4] = [0.62, 0.07, 0.05, 0.0];

pub(super) fn slide(mesh: &mut PropMesh) {
    let yellow = [0.75, 0.5, 0.04, 0.0];
    let blue = [0.04, 0.2, 0.5, 0.0];
    let wood = [0.34, 0.22, 0.12, 0.0];
    for x in [-0.7, 0.7] {
        for z in [-0.7, 0.7] {
            mesh.block([x, 0.0, z], [0.12, 2.7, 0.12], blue);
        }
    }
    mesh.block([0.0, 1.25, 0.0], [1.6, 0.1, 1.6], wood);
    for (z, color) in [(-0.72, RED), (0.72, yellow)] {
        mesh.block([0.0, 1.35, z], [1.4, 0.65, 0.05], color);
    }
    for corners in [
        [[-0.95, 2.6, 0.95], [0.0, 3.4, 0.95], [0.0, 3.4, -0.95], [-0.95, 2.6, -0.95]],
        [[0.0, 3.4, 0.95], [0.95, 2.6, 0.95], [0.95, 2.6, -0.95], [0.0, 3.4, -0.95]],
    ] {
        let slope = corners.map(|place: [f64; 3]| mesh.add_vertex(place, [if place[0] < 0.0 { -0.6 } else { 0.6 }, 0.8, 0.0], RED));
        mesh.add_quad(slope);
    }
    let chute = |i: i32| (0.95 + f64::from(i) * 0.33, 1.2 - f64::from(i) * 0.155);
    for (x, y) in (0..8).map(chute) {
        mesh.block([x, y, 0.0], [0.36, 0.07, 0.6], yellow);
    }
    for z in [-0.33, 0.33] {
        for (x, y) in (0..8).map(chute) {
            mesh.block([x, y, z], [0.36, 0.22, 0.05], RED);
        }
    }
    for step in (0..5).map(f64::from) {
        mesh.block([-0.85 - step * 0.16, 1.0 - step * 0.25, 0.0], [0.2, 0.07, 0.7], wood);
    }
}

pub(super) fn swing(mesh: &mut PropMesh) {
    let blue = [0.04, 0.28, 0.42, 0.0];
    let wood = [0.4, 0.27, 0.15, 0.0];
    for x in [-1.5, 1.5] {
        for side in [-1.0, 1.0] {
            add_strut(mesh, [x, 0.0, side * 0.8], [x, 2.3, 0.0], 0.05, blue);
        }
    }
    add_strut(mesh, [-1.6, 2.3, 0.0], [1.6, 2.3, 0.0], 0.05, RED);
    for x in [-0.7, 0.7] {
        for dx in [-0.2, 0.2] {
            add_strut(mesh, [x + dx, 2.3, 0.0], [x + dx, 0.55, 0.0], 0.015, [0.2, 0.2, 0.2, 0.0]);
        }
        mesh.block([x, 0.5, 0.0], [0.48, 0.05, 0.22], RED);
    }
    for [x, z, width, depth] in [[0.0, 2.3, 2.0, 0.18], [0.0, 4.3, 2.0, 0.18], [-1.0, 3.3, 0.18, 2.0], [1.0, 3.3, 0.18, 2.0]] {
        mesh.block([x, 0.0, z], [width, 0.3, depth], wood);
    }
}
