use shared::geometry::Rgb;
use shared::js::{cos, sin};
use shared::math::length2;

use crate::geometry::clip::Polygon;
use crate::geometry::fill_polygon;
use crate::tiles::TileMeshBuilder;

/// Коробка без дна, повёрнутая вокруг своей середины.
#[derive(Clone, Copy, Debug)]
pub struct Boxed {
    pub center: [f64; 2],
    pub base: f64,
    pub angle: f64,
    pub half_length: f64,
    pub half_width: f64,
    pub height: f64,
    pub color: Rgb,
    pub material: i16,
}

/// Углы прямоугольника вокруг середины, против часовой стрелки.
pub(super) fn corners_around([x, y]: [f64; 2], [cos, sin]: [f64; 2], half_length: f64, half_width: f64) -> [[f64; 2]; 4] {
    [[-half_length, -half_width], [half_length, -half_width], [half_length, half_width], [-half_length, half_width]]
        .map(|[along, across]| [x + along * cos - across * sin, y + along * sin + across * cos])
}

pub fn add_box(mesh: &mut TileMeshBuilder, shape: Boxed) {
    let Boxed { center, base, angle, half_length, half_width, height, color, material } = shape;
    let corners = corners_around(center, [cos(angle), sin(angle)], half_length, half_width);
    let top = base + height;
    for i in 0..4 {
        add_wall(mesh, corners[i], corners[(i + 1) % 4], [base, top], color, material);
    }
    let [a, b, c, d] = corners.map(|[x, y]| mesh.add_vertex([x, top, -y], material, [0.0, 1.0, 0.0], color, [0.0, 0.0]));
    mesh.add_quad(a, b, c, d);
}

/// Прямая стенка лицом вправо от направления.
fn add_wall(mesh: &mut TileMeshBuilder, a: [f64; 2], b: [f64; 2], [low, high]: [f64; 2], color: Rgb, material: i16) {
    let length = length2(b[0] - a[0], b[1] - a[1]);
    let normal = [(b[1] - a[1]) / length, 0.0, (b[0] - a[0]) / length];
    let [a, b, c, d] = [(a, low), (b, low), (b, high), (a, high)]
        .map(|([x, y], height)| mesh.add_vertex([x, height, -y], material, normal, color, [0.0, 0.0]));
    mesh.add_quad(a, b, c, d);
}

/// Потолок снизу: те же многоугольники лицом вниз.
pub fn add_soffit(mesh: &mut TileMeshBuilder, polygons: &[Polygon], y: f64, color: Rgb) {
    for polygon in polygons {
        let first = mesh.indices.len();
        fill_polygon(mesh, polygon, |mesh, x, py| mesh.add_vertex([x, y, -py], 9, [0.0, -1.0, 0.0], color, [0.0, 0.0]));
        for triangle in mesh.indices[first..].as_chunks_mut::<3>().0 {
            triangle.swap(1, 2);
        }
    }
}
