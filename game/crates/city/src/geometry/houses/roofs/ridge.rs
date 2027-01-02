use shared::geometry::Rgb;
use shared::math::length2;

use super::super::outline::{edges, longest_edge};
use crate::geometry::{add_upward_triangle, triangulate};
use crate::tiles::TileMeshBuilder;

/// Двускатная, сводчатая или односкатная крыша вдоль длинной стороны. `shape`: 7 свод, 8 один скат, иначе два.
pub(super) fn add_ridge_roof(
    mesh: &mut TileMeshBuilder,
    ring: &[[f64; 2]],
    [base, height]: [f64; 2],
    shape: u8,
    color: Rgb,
    material: i16,
) {
    let axis = longest_edge(ring).map_or([1.0, 0.0], |(length, step)| step.map(|v| v / length));
    let across = |[x, y]: [f64; 2]| x * -axis[1] + y * axis[0];
    let (low, high) = ring.iter().map(|&point| across(point)).fold((1e9, -1e9), |(low, high): (f64, f64), v| (low.min(v), high.max(v)));
    let middle = (low + high) / 2.0;
    let half = shared::js::or((high - low) / 2.0, 1.0);
    let rise = |offset: f64| {
        let t = (offset - middle) / half;
        match shape {
            8 => height * (t * 0.5 + 0.5),
            7 => height * (1.0 - t * t).max(0.0).sqrt(),
            _ => height * (1.0 - t.abs()),
        }
    };
    let stops: &[f64] = match shape {
        7 => &[-1.0, -0.92, -0.72, -0.4, 0.0, 0.4, 0.72, 0.92, 1.0],
        8 => &[-1.0, 1.0],
        _ => &[-1.0, 0.0, 1.0],
    };
    for pair in stops.windows(2) {
        let [from, to] = [pair[0], pair[1]].map(|stop| middle + half * stop);
        let strip = cut_by_line(&cut_by_line(ring, |point| across(point) - from), |point| -(across(point) - to));
        if strip.len() < 3 {
            continue;
        }
        let slope = (rise(to - 0.001) - rise(from + 0.001)) / (to - from);
        let slope_length = length2(1.0, slope);
        let normal = [(axis[1] * slope) / slope_length, 1.0 / slope_length, (axis[0] * slope) / slope_length];
        let vertices: Vec<u32> = strip
            .iter()
            .map(|&[x, y]| {
                let offset = across([x, y]);
                let uv = [(x * axis[0] + y * axis[1]) % 1000.0, offset % 1000.0];
                mesh.add_vertex([x, base + rise(to.min(from.max(offset))), -y], material, normal, color, uv)
            })
            .collect();
        for triangle in triangulate(&strip, &[]).as_chunks::<3>().0 {
            add_upward_triangle(mesh, triangle.map(|i| vertices[i as usize]));
        }
        for (a, b) in edges(&strip) {
            let (offset_a, offset_b) = (across(a), across(b));
            let (rise_a, rise_b) = (rise(offset_a), rise(offset_b));
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let length = length2(dx, dy);
            let is_seam = (offset_a - offset_b).abs() < 0.02 && (((offset_a - middle) / half).abs() - 1.0).abs() > 0.01;
            if (rise_a < 0.05 && rise_b < 0.05) || length < 0.05 || is_seam {
                continue;
            }
            let normal = [dy / length, 0.0, dx / length];
            let [a, b, c, d] = [(a, base), (b, base), (b, base + rise_b), (a, base + rise_a)]
                .map(|([x, y], height)| mesh.add_vertex([x, height, -y], 9, normal, [210.0, 204.0, 190.0], [0.0, 0.0]));
            mesh.add_quad(a, b, c, d);
        }
    }
}

/// Оставляет часть контура, где `depth` не меньше нуля.
fn cut_by_line(polygon: &[[f64; 2]], depth: impl Fn([f64; 2]) -> f64) -> Vec<[f64; 2]> {
    let mut kept = Vec::new();
    for (a, b) in edges(polygon) {
        let (depth_a, depth_b) = (depth(a), depth(b));
        if depth_a >= 0.0 {
            kept.push(a);
        }
        if depth_a * depth_b < 0.0 {
            let t = depth_a / (depth_a - depth_b);
            kept.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    }
    kept
}
