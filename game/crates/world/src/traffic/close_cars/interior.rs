//! Салон: сиденья, подголовники, руль и панель.

use std::f64::consts::PI;

use shared::driving::vehicles::vehicles;
use shared::geometry::PropMesh;
use shared::js::{cos, hypot, sin};

use super::body::BodyMesh;
use crate::physics::driving::{LABELS, seat_of};

const CLOTH: [f64; 4] = [0.047, 0.057, 0.067, 0.0];
const TRIM: [f64; 4] = [0.018, 0.023, 0.029, 0.0];

/// Округлый валик: середина, радиусы, наклон вперёд и граней вокруг.
struct Oval {
    center: [f64; 3],
    radii: [f64; 3],
    color: [f64; 4],
    tilt: f64,
    sides: u32,
}

fn add_oval(mesh: &mut PropMesh, Oval { center: [x, y, z], radii: [rx, ry, rz], color, tilt, sides }: Oval) {
    let (s, c) = (sin(tilt), cos(tilt));
    let mut before = 0;
    for row in 0..=6 {
        let beta = PI * (f64::from(row) / 6.0 - 0.5);
        let (high, radius) = (sin(beta), cos(beta));
        let mut start = 0;
        for side in 0..sides {
            let turn = f64::from(side) * 2.0 * PI / f64::from(sides);
            let (u, v) = (radius * cos(turn), radius * sin(turn));
            let (a, b, d) = (u / rx, high / ry, v / rz);
            let length = hypot(&[a, b, d]);
            let index = mesh.add_vertex(
                [x + rx * u, y + c * high * ry - s * v * rz, z + s * high * ry + c * v * rz],
                [a / length, (c * b - s * d) / length, (s * b + c * d) / length],
                color,
            );
            if side == 0 {
                start = index;
            }
        }
        if row > 0 {
            for side in 0..sides {
                let next = (side + 1) % sides;
                mesh.indices.extend([before + side, start + side, before + next, before + next, start + side, start + next]);
            }
        }
        before = start;
    }
}

fn add_steering_wheel(mesh: &mut PropMesh, x: f64, up: f64, z: f64) {
    for part in 0..12 {
        let turn = f64::from(part) * PI / 6.0;
        add_oval(
            mesh,
            Oval {
                center: [x + 0.157 * sin(turn), up + 0.44 + 0.144 * cos(turn), z + 0.393 + 0.042 * cos(turn)],
                radii: [0.046, 0.044, 0.026],
                color: TRIM,
                tilt: 0.0,
                sides: 6,
            },
        );
    }
    mesh.block([x, up + 0.405, z + 0.42], [0.29, 0.066, 0.12], TRIM);
}

fn add_seat(mesh: &mut PropMesh, model: usize, seat: usize) {
    let place = seat_of(model, seat);
    let (x, z, up) = (place.right, place.forward, place.up);
    let half = if seat < 2 { 0.236 } else { 0.202 };
    mesh.tapered_block([x, up - 0.12, z + 0.08], [half * 2.0, 0.115, 0.48], CLOTH, [0.96, 0.96]);
    mesh.tapered_block([x, up - 0.05, z - 0.19], [half * 2.0, 0.57, 0.125], CLOTH, [0.8, 0.86]);
    add_oval(mesh, Oval { center: [x, up + 0.592, z - 0.214], radii: [0.136, 0.09, 0.062], color: CLOTH, tilt: 0.0, sides: 8 });
    for side in [-1.0, 1.0] {
        let center = [x + side * half * 0.86, up + 0.248, z - 0.153];
        add_oval(mesh, Oval { center, radii: [0.038, 0.246, 0.076], color: TRIM, tilt: -0.1, sides: 8 });
    }
    if seat == 0 {
        add_steering_wheel(mesh, x, up, z);
    }
}

/// У Fiesta салон уже есть в самой модели.
pub(super) fn has_own_interior(model: usize) -> bool {
    vehicles()[model].id == "fiesta"
}

/// Салон машины с этим номером в гараже.
pub fn interior(model: usize) -> BodyMesh {
    let mut mesh = PropMesh::default();
    if !has_own_interior(model) {
        let width = vehicles()[model].width;
        mesh.block([0.0, 0.19, -0.24], [width * 0.86, 0.06, 2.38], TRIM);
        mesh.tapered_block([0.0, 0.68, 0.69], [width * 0.82, 0.18, 0.33], CLOTH, [0.85, 0.96]);
        mesh.block([0.0, 0.42, 0.71], [width * 0.78, 0.26, 0.23], TRIM);
        mesh.block([0.0, 0.23, 0.06], [0.18, 0.21, 0.76], CLOTH);
        (0..LABELS.len()).for_each(|seat| add_seat(&mut mesh, model, seat));
    }
    mesh.into()
}
