use std::collections::{HashMap, HashSet};

use shared::geometry::Rgb;
use shared::js::{int32, or, sign};
use shared::math::{length2, length3};

use crate::geometry::clip::{Operation, Path, Point, clip_to_polygons};
use crate::geometry::triangulate;
use crate::tiles::TileMeshBuilder;

/// Наклонный пояс крыши.
#[derive(Clone, Copy, Debug)]
pub(super) struct Band {
    /// Высота внешнего края и внутреннего.
    pub low: f64,
    pub high: f64,
    pub color: Rgb,
    pub material: i16,
    /// Перекидывать диагонали, чтобы скаты вышли ровными.
    pub is_smooth: bool,
}

/// Строит пояс между внешними и внутренними контурами.
pub(super) fn add_band(mesh: &mut TileMeshBuilder, outer: &[Path], inner: &[Path], band: Band) {
    let rim: HashSet<Point> = if band.is_smooth { outer } else { inner }.iter().flatten().copied().collect();
    let mut vertices: HashMap<([i32; 2], [u64; 2]), u32> = HashMap::new();
    for polygon in clip_to_polygons(Operation::Difference, outer, inner) {
        let mut corners = polygon.outer;
        let mut holes = Vec::with_capacity(polygon.holes.len());
        for hole in polygon.holes {
            holes.push(corners.len());
            corners.extend(hole);
        }
        let points: Vec<[f64; 2]> = corners.iter().map(|point| point.to_meters()).collect();
        let heights: Vec<f64> =
            corners.iter().map(|point| if rim.contains(point) != band.is_smooth { band.high } else { band.low }).collect();
        let mut triangles = triangulate(&points, &holes);
        if band.is_smooth {
            flip_diagonals(triangles.as_chunks_mut::<3>().0, &points, &heights);
        }
        for triangle in triangles.as_chunks::<3>().0 {
            let [a, mut b, mut c] = triangle.map(|i| [points[i as usize][0], heights[i as usize], -points[i as usize][1]]);
            let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let w = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let mut normal = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]];
            let length = or(length3(normal[0], normal[1], normal[2]), 1.0);
            if normal[1] < 0.0 {
                normal = normal.map(|v| -v);
                (b, c) = (c, b);
            }
            let normal = normal.map(|v| v / length);
            let [nx, _, nz] = normal;
            let level = or(length2(nx, nz), 1.0);
            let along = [nz / level, -nx / level];
            let facet = [int32(nx * 25.0), int32(nz * 25.0)];
            for point in [a, b, c] {
                let [x, _, z] = point;
                let key = (facet, [(x + 0.0).to_bits(), (z + 0.0).to_bits()]);
                let vertex = *vertices.entry(key).or_insert_with(|| {
                    let uv = [x * along[0] + z * along[1], (x * nx + z * nz) / level];
                    mesh.add_vertex(point, band.material, normal, band.color, uv)
                });
                mesh.indices.push(vertex);
            }
        }
    }
}

/// Перекидывает диагонали соседних треугольников, пока скаты становятся ровнее.
fn flip_diagonals(triangles: &mut [[u32; 3]], points: &[[f64; 2]], heights: &[f64]) {
    let step = |a: u32, b: u32| {
        let (a, b) = (a as usize, b as usize);
        [points[b][0] - points[a][0], points[b][1] - points[a][1], heights[b] - heights[a]]
    };
    let cross = |a: u32, b: u32, c: u32| {
        let ([bx, by, _], [cx, cy, _]) = (step(a, b), step(a, c));
        bx * cy - by * cx
    };
    let cost = |a: u32, b: u32, c: u32| {
        let doubled = cross(a, b, c);
        let ([bx, by, b_rise], [cx, cy, c_rise]) = (step(a, b), step(a, c));
        let x = b_rise * cy - c_rise * by;
        let y = c_rise * bx - b_rise * cx;
        let slope = (x * x + y * y) / (doubled * doubled + 1e-9);
        doubled.abs() * slope * (1.0 + slope)
    };
    for _ in 0..8 {
        let mut is_changed = false;
        let mut owners: HashMap<[u32; 2], usize> = HashMap::new();
        let mut is_touched = vec![false; triangles.len()];
        for i in 0..triangles.len() {
            for side in 0..3 {
                if is_touched[i] {
                    break;
                }
                let [a, b, apex] = [0, 1, 2].map(|k| triangles[i][(side + k) % 3]);
                let other = *owners.entry([a.min(b), a.max(b)]).or_insert(i);
                if other == i || is_touched[other] {
                    continue;
                }
                let Some(opposite) = triangles[other].into_iter().find(|&corner| corner != a && corner != b) else { continue };
                let orientation = sign(cross(a, b, apex));
                let is_worse = cross(a, opposite, apex) * orientation < 0.02
                    || cross(opposite, b, apex) * orientation < 0.02
                    || cost(a, opposite, apex) + cost(opposite, b, apex) > cost(a, b, apex) + cost(a, b, opposite) - 0.01;
                if !is_worse {
                    triangles[i] = [a, opposite, apex];
                    triangles[other] = [opposite, b, apex];
                    is_touched[i] = true;
                    is_touched[other] = true;
                    is_changed = true;
                }
            }
        }
        if !is_changed {
            return;
        }
    }
}
