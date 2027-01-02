//! Коробка в сетке плитки: ступени, столбики, изгороди, навесы.

use shared::geometry::Rgb;
use shared::js::{cos, sin};
use shared::math::length2;

use crate::tiles::TileMeshBuilder;

/// Повёрнутая коробка без дна. Место отсчитано от угла плитки.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TileBox {
    pub center: [f64; 2],
    pub base_y: f64,
    pub angle: f64,
    /// Половины длины и ширины.
    pub half: [f64; 2],
    pub height: f64,
    pub color: Rgb,
    pub material: i16,
}

/// Стены по кругу, потом крышка.
pub fn add_box(mesh: &mut TileMeshBuilder, &TileBox { center, base_y, angle, half: [length, width], height, color, material }: &TileBox) {
    let (cos, sin) = (cos(angle), sin(angle));
    let corners = [[-length, -width], [length, -width], [length, width], [-length, width]]
        .map(|[along, across]| [center[0] + along * cos - across * sin, center[1] + along * sin + across * cos]);
    let mut vertex = |[x, y]: [f64; 2], z: f64, normal: [f64; 3]| mesh.add_vertex([x, z, -y], material, normal, color, [0.0, 0.0]);
    let mut quads = [[0; 4]; 5];
    for i in 0..4 {
        let (start, end) = (corners[i], corners[(i + 1) % 4]);
        let side = length2(end[0] - start[0], end[1] - start[1]);
        let normal = [(end[1] - start[1]) / side, 0.0, (end[0] - start[0]) / side];
        quads[i] =
            [(start, base_y), (end, base_y), (end, base_y + height), (start, base_y + height)].map(|(corner, z)| vertex(corner, z, normal));
    }
    quads[4] = corners.map(|corner| vertex(corner, base_y + height, [0.0, 1.0, 0.0]));
    for [a, b, c, d] in quads {
        mesh.add_quad(a, b, c, d);
    }
}
