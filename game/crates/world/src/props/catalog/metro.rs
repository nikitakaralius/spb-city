use shared::geometry::PropMesh;
use shared::js;

use super::add_face;

const LETTER_COLOR: [f64; 4] = [0.02, 0.13, 0.62, 0.7];

/// Штрих буквы: низ и верх, по два края x и общая высота.
struct Stroke {
    bottom: [f64; 2],
    bottom_y: f64,
    top: [f64; 2],
    top_y: f64,
}

/// Плоская буква М, видна с двух сторон.
fn add_letter(mesh: &mut PropMesh, [x, y, z]: [f64; 3], half_depth: f64, strokes: [Stroke; 4]) {
    for Stroke { bottom, bottom_y, top, top_y } in strokes {
        for side in [1.0, -1.0] {
            let z = z + side * half_depth;
            let corners = [
                [x + bottom[0], bottom_y + y, z],
                [x + bottom[1], bottom_y + y, z],
                [x + top[0], top_y + y, z],
                [x + top[1], top_y + y, z],
            ];
            add_face(mesh, &corners, [0.0, 0.0, side], LETTER_COLOR);
        }
    }
}

/// Буква над входом.
fn add_entrance_letter(mesh: &mut PropMesh, place: [f64; 3]) {
    let strokes = [
        Stroke { bottom: [-0.75, -0.5], bottom_y: 0.0, top: [-0.32, -0.5], top_y: 1.25 },
        Stroke { bottom: [-0.5, -0.32], bottom_y: 1.25, top: [0.08, -0.08], top_y: 0.35 },
        Stroke { bottom: [0.5, 0.32], bottom_y: 1.25, top: [-0.08, 0.08], top_y: 0.35 },
        Stroke { bottom: [0.75, 0.5], bottom_y: 0.0, top: [0.32, 0.5], top_y: 1.25 },
    ];
    add_letter(mesh, place, 0.03, strokes);
}

/// вход в метро через двери дома
pub fn metro_doors(mesh: &mut PropMesh) {
    let stone = [0.36, 0.34, 0.32, 0.55];
    let glow_color = [0.05, 0.043, 0.032, 0.7];
    let metal_color = [0.3, 0.31, 0.32, 0.0];
    for x in [-2.45, 2.45] {
        mesh.block([x, -0.1, 0.18], [0.5, 3.2, 0.42], stone);
    }
    mesh.block([0.0, 2.62, 0.18], [4.5, 0.48, 0.42], stone);
    mesh.block([0.0, 3.1, 0.9], [5.5, 0.22, 1.85], [0.12, 0.13, 0.14, 0.0]);
    mesh.block([0.0, -0.15, 1.0], [5.6, 0.22, 1.7], stone);
    mesh.block([0.0, 0.07, 0.1], [4.5, 2.55, 0.12], glow_color);
    for post_index in 0..=4 {
        mesh.block([-2.2 + f64::from(post_index) * 1.1, 0.07, 0.18], [0.08, 2.55, 0.1], metal_color);
    }
    mesh.block([0.0, 2.05, 0.18], [4.4, 0.07, 0.1], metal_color);
    for handle_index in 0..4 {
        mesh.block([-1.65 + f64::from(handle_index) * 1.1, 1.02, 0.2], [0.9, 0.07, 0.05], [0.75, 0.55, 0.05, 0.0]);
    }
    mesh.block([0.0, 2.95, 1.1], [4.6, 0.1, 0.12], [1.0, 0.86, 0.62, 0.7]);
    add_entrance_letter(mesh, [0.0, 3.36, 1.45]);
}

/// лестница в подземный вестибюль
pub fn metro_stairs(mesh: &mut PropMesh) {
    let wall_color = [0.33, 0.28, 0.25, 0.0];
    let coping_color = [0.42, 0.37, 0.34, 0.0];
    for x in [-1.95, 1.95] {
        mesh.block([x, -0.1, 0.0], [0.36, 1.1, 7.4], wall_color);
        mesh.block([x, 1.0, 0.0], [0.46, 0.1, 7.5], coping_color);
    }
    mesh.block([0.0, -0.1, -3.52], [3.6, 1.1, 0.36], wall_color);
    mesh.block([0.0, 1.0, -3.52], [3.6, 0.1, 0.46], coping_color);
    for step_index in 0..16 {
        let step = f64::from(step_index);
        let brightness = 0.3 * js::pow(1.0 - step / 15.0, 1.7) + 0.004;
        let z = 3.4 - step * 0.42;
        let corners = [(-1.77, z, 1.0), (1.77, z, 1.0), (1.77, z - 0.42, 0.45), (-1.77, z - 0.42, 0.45)].map(|(x, z, light)| {
            let color = [brightness * light, brightness * 0.93 * light, brightness * 0.88 * light, 0.0];
            mesh.add_vertex([x, 0.03, z], [0.0, 1.0, 0.0], color)
        });
        mesh.add_quad(corners);
    }
    for x in [-1.72, 1.72] {
        mesh.block([x * 0.97, 0.75, 1.7], [0.05, 0.05, 3.6], [0.3, 0.31, 0.32, 0.0]);
    }
    mesh.cylinder([1.95, 1.0, 3.45], &[[0.06, 0.0], [0.05, 1.9]], [0.2, 0.21, 0.22, 0.0], 8, [1.0, 1.0]);
    add_entrance_letter(mesh, [1.95, 2.85, 3.45]);
}

/// столб с буквой М
pub fn metro_sign(mesh: &mut PropMesh) {
    mesh.cylinder([0.0, 0.0, 0.0], &[[0.1, 0.0], [0.08, 3.1]], [0.2, 0.21, 0.22, 0.0], 8, [1.0, 1.0]);
    let strokes = [
        Stroke { bottom: [-0.86, -0.52], bottom_y: 0.0, top: [-0.32, -0.6], top_y: 1.35 },
        Stroke { bottom: [-0.6, -0.32], bottom_y: 1.35, top: [0.12, -0.12], top_y: 0.3 },
        Stroke { bottom: [0.6, 0.32], bottom_y: 1.35, top: [-0.12, 0.12], top_y: 0.3 },
        Stroke { bottom: [0.86, 0.52], bottom_y: 0.0, top: [0.32, 0.6], top_y: 1.35 },
    ];
    add_letter(mesh, [0.0, 3.0, 0.0], 0.05, strokes);
    mesh.block([0.0, 3.0, 0.0], [1.9, 0.05, 0.16], [0.2, 0.21, 0.22, 0.0]);
}
