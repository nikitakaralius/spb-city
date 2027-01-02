//! Машина издалека: две коробки, кузов и стёкла.

use shared::geometry::PropMesh;

use super::kit::{Color, Point};

const BODY: Color = [1.0, 1.0, 1.0, 0.0];
const GLASS: Color = [0.02, 0.022, 0.026, 0.5];

/// Сечение: полуширина, перед и зад, высота.
type Section = ([f64; 3], f64);

pub fn build_far_car() -> PropMesh {
    let mut mesh = PropMesh::default();
    add_section(&mut mesh, ([1.0, -1.0, 1.0], 0.13), ([0.96, -0.97, 0.97], 0.62), BODY);
    add_lid(&mut mesh, 0.96, 0.62, [0.97, -0.97]);
    add_section(&mut mesh, ([0.93, -0.86, 0.4], 0.62), ([0.74, -0.6, 0.1], 1.0), GLASS);
    add_lid(&mut mesh, 0.74, 1.0, [0.1, -0.6]);
    mesh
}

fn add_lid(mesh: &mut PropMesh, half: f64, y: f64, [rear, front]: [f64; 2]) {
    let corners = [[-half, y, rear], [half, y, rear], [half, y, front], [-half, y, front]];
    add_wall(mesh, corners, [0.0, 1.0, 0.0], BODY);
}

fn add_section(mesh: &mut PropMesh, bottom: Section, top: Section, color: Color) {
    let ([low_half, low_front, low_rear], low_y) = bottom;
    let ([high_half, high_front, high_rear], high_y) = top;
    for side in [1.0, -1.0] {
        let wall = [
            [side * low_half, low_y, low_rear],
            [side * low_half, low_y, low_front],
            [side * high_half, high_y, high_front],
            [side * high_half, high_y, high_rear],
        ];
        add_wall(mesh, wall, [side, 0.0, 0.0], color);
        let (low_end, high_end) = if side > 0.0 { (low_rear, high_rear) } else { (low_front, high_front) };
        let end = [
            [-side * low_half, low_y, low_end],
            [side * low_half, low_y, low_end],
            [side * high_half, high_y, high_end],
            [-side * high_half, high_y, high_end],
        ];
        add_wall(mesh, end, [0.0, 0.3, side * 0.95], color);
    }
}

/// Четырёхугольник лицом по нормали.
fn add_wall(mesh: &mut PropMesh, mut corners: [Point; 4], normal: Point, color: Color) {
    let [origin, b, c, _] = corners;
    let b: Point = std::array::from_fn(|axis| b[axis] - origin[axis]);
    let c: Point = std::array::from_fn(|axis| c[axis] - origin[axis]);
    let facing =
        (b[1] * c[2] - b[2] * c[1]) * normal[0] + (b[2] * c[0] - b[0] * c[2]) * normal[1] + (b[0] * c[1] - b[1] * c[0]) * normal[2];
    if facing < 0.0 {
        corners.reverse();
    }
    let [i, j, k, l] = corners.map(|corner| mesh.add_vertex(corner, normal, color));
    mesh.indices.extend([i, j, k, i, k, l]);
}
