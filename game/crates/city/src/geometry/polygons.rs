//! Многоугольники в сетку плитки.

use super::clip::{Point, Polygon};
use super::triangulation::triangulate;
use crate::tiles::TileMeshBuilder;

/// Заливает многоугольник с дырами треугольниками лицом вверх. `add_vertex` ставит вершину в точку x, y.
pub fn fill_polygon(mesh: &mut TileMeshBuilder, polygon: &Polygon, mut add_vertex: impl FnMut(&mut TileMeshBuilder, f64, f64) -> u32) {
    let mut points: Vec<[f64; 2]> = polygon.outer.iter().copied().map(Point::to_meters).collect();
    let mut holes = Vec::with_capacity(polygon.holes.len());
    for hole in &polygon.holes {
        holes.push(points.len());
        points.extend(hole.iter().copied().map(Point::to_meters));
    }
    let triangles = triangulate(&points, &holes);
    let vertices: Vec<u32> = points.iter().map(|&[x, y]| add_vertex(mesh, x, y)).collect();
    for &[a, b, c] in triangles.as_chunks::<3>().0 {
        add_upward_triangle(mesh, [a, b, c].map(|point| vertices[point as usize]));
    }
}

/// Треугольник, повёрнутый лицом вверх в любом порядке вершин.
pub fn add_upward_triangle(mesh: &mut TileMeshBuilder, [a, b, c]: [u32; 3]) {
    let positions = mesh.positions();
    let place = |vertex: u32| [0, 2].map(|axis| i64::from(positions[vertex as usize * 4 + axis]));
    let ([ax, az], [bx, bz], [cx, cz]) = (place(a), place(b), place(c));
    if (bx - ax) * (cz - az) - (bz - az) * (cx - ax) > 0 {
        mesh.add_triangle(a, c, b);
    } else {
        mesh.add_triangle(a, b, c);
    }
}
