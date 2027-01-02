use std::f64::consts::PI;

use shared::js;

use super::Species;
use crate::physics::loose::shapes::ShapeBuilder;

type Color = [f64; 4];

/// Поперечники тушки: место вдоль неё, полуширина, полувысота, подъём.
const BODY: [[f64; 4]; 7] = [
    [-0.15, 0.02, 0.012, 0.0],
    [-0.09, 0.034, 0.03, 0.004],
    [-0.02, 0.05, 0.048, 0.0],
    [0.05, 0.046, 0.046, 0.012],
    [0.095, 0.03, 0.034, 0.045],
    [0.12, 0.026, 0.03, 0.07],
    [0.148, 0.018, 0.02, 0.074],
];

fn flat_quad(b: &mut dyn ShapeBuilder, corners: [[f64; 3]; 4], color: Color) {
    let mesh = b.mesh();
    let quad = corners.map(|corner| mesh.add_vertex(corner, [0.0, 1.0, 0.0], color));
    mesh.add_quad(quad);
}

/// Тушка с клювом, хвостом и лапками.
pub(super) fn body(b: &mut dyn ShapeBuilder, species: Species) {
    let is_gull = species == Species::Gull;
    let size = species.size();
    let color = if is_gull { [0.8, 0.8, 0.79, 0.0] } else { [0.2, 0.22, 0.25, 0.0] };
    let rings: Vec<Vec<[f64; 3]>> = BODY
        .iter()
        .map(|&[z, radius_x, radius_y, lift]| {
            let point = |i: u32| {
                let angle = (f64::from(i) / 7.0) * 2.0 * PI;
                [js::cos(angle) * radius_x * size, (lift + js::sin(angle) * radius_y) * size, z * size]
            };
            (0..7).map(point).collect()
        })
        .collect();
    b.loft(&rings[..4], color);
    b.loft(&rings[3..], if is_gull { color } else { [0.06, 0.12, 0.1, 0.1] });
    let beak = if is_gull { [0.85, 0.5, 0.05, 0.0] } else { [0.09, 0.08, 0.08, 0.0] };
    b.block([0.0, 0.07 * size, 0.165 * size], [0.012 * size, 0.01 * size, 0.035 * size], beak);
    let tail = [[-0.022, 0.0, -0.13], [0.022, 0.0, -0.13], [0.04, 0.0, -0.23], [-0.04, 0.0, -0.23]];
    flat_quad(b, tail.map(|point| point.map(|part| part * size)), if is_gull { color } else { [0.1, 0.11, 0.13, 0.0] });
    for side in [-1.0, 1.0] {
        b.block([side * 0.018 * size, -0.085 * size, 0.0], [0.006, 0.05 * size, 0.006], [0.55, 0.12, 0.09, 0.0]);
    }
}

pub(super) fn wing(b: &mut dyn ShapeBuilder, side: f64, species: Species) {
    let (size, color, tip) = match species {
        Species::Gull => (1.6, [0.4, 0.42, 0.46, 0.0], [0.04, 0.04, 0.045, 0.0]),
        Species::Pigeon => (1.0, [0.3, 0.32, 0.35, 0.0], [0.07, 0.075, 0.085, 0.0]),
    };
    let inner = [[0.0, 0.055, 0.0], [0.0, -0.075, 0.0], [0.15, -0.085, 0.01], [0.15, 0.075, 0.01]];
    let outer = [[0.15, 0.075, 0.01], [0.15, -0.085, 0.01], [0.31, -0.075, 0.0], [0.27, 0.02, 0.0]];
    for (corners, color) in [(inner, color), (outer, tip)] {
        flat_quad(b, corners.map(|[x, z, y]| [side * x * size, y, z * size]), color);
    }
}
