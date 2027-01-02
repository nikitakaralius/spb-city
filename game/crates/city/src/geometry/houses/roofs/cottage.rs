use shared::geometry::Rgb;
use shared::math::length2;
use shared::people::pick_at;

use super::super::{House, OutlineMetrics, add_soffit, outline_metrics, variant_palette};
use super::band::{Band, add_band};
use super::{RoofItem, RoofParts, add_flat_top, shrink, without_slivers};
use crate::geometry::clip::{Operation, Path, clip_to_polygons};
use crate::tiles::TileMeshBuilder;

const TRIM: Rgb = [206.0, 202.0, 192.0];

const ROOFS: [Rgb; 6] =
    [[108.0, 70.0, 60.0], [84.0, 98.0, 86.0], [88.0, 90.0, 94.0], [110.0, 86.0, 72.0], [80.0, 86.0, 98.0], [134.0, 128.0, 120.0]];

/// Крыша малого дома: у прямоугольного двускатная с фронтонами, у остальных вальмовая.
pub(super) fn add_cottage_roof(
    mesh: &mut TileMeshBuilder,
    parts: &mut RoofParts,
    house: House<'_>,
    paths: &[Path],
    ring: &[[f64; 2]],
    eave: f64,
) {
    let metrics = outline_metrics(ring);
    let roof_color = house.tagged_roof_color().unwrap_or_else(|| *pick_at(&ROOFS, house.roll(7.0)));
    let OutlineMetrics { area, half_length, half_width, .. } = metrics;
    let fills_box = ring.len() == 4 && area / (4.0 * half_length * half_width) > 0.88 && half_width < 8.0;
    let shape = house.roof_shape();
    let chimney = if fills_box && (shape == 5 || (shape != 6 && house.roll(70.0) < 0.65)) {
        Some(GableRoof::new(house, metrics, eave, roof_color).add(mesh))
    } else {
        add_low_hips(mesh, house, paths, &metrics, eave, roof_color)
    };
    parts.items.extend(chimney.map(|at| RoofItem { at, kind: 0, angle: metrics.angle }));
}

/// Двускатная крыша со свесами.
struct GableRoof<'a> {
    house: House<'a>,
    metrics: OutlineMetrics,
    eave: f64,
    /// От карниза до конька.
    rise: f64,
    roof_color: Rgb,
}

#[derive(Clone, Copy)]
struct Paint {
    normal: [f64; 3],
    color: Rgb,
}

impl<'a> GableRoof<'a> {
    fn new(house: House<'a>, metrics: OutlineMetrics, eave: f64, roof_color: Rgb) -> Self {
        let rise = if house.roof_rise() > 1.0 {
            house.roof_rise().min(metrics.half_width * 1.3)
        } else {
            metrics.half_width * (0.62 + 0.3 * house.roll(71.0))
        };
        Self { house, metrics, eave, rise, roof_color }
    }

    /// Вершина по месту вдоль и поперёк дома. Нормаль: вдоль, поперёк, вверх.
    fn vertex(&self, mesh: &mut TileMeshBuilder, [along, across, y]: [f64; 3], material: i16, paint: Paint, uv: [f64; 2]) -> u32 {
        let OutlineMetrics { cos, sin, .. } = self.metrics;
        let [nu, nv, up] = paint.normal;
        let [x, z] = self.metrics.place(along, across);
        mesh.add_vertex([x, y, -z], material, [nu * cos - nv * sin, up, -(nu * sin + nv * cos)], paint.color, uv)
    }

    fn add_face(&self, mesh: &mut TileMeshBuilder, corners: [[f64; 3]; 4], paint: Paint, is_flipped: bool) {
        let [a, b, c, d] = corners.map(|at| self.vertex(mesh, at, 9, paint, [0.0, 0.0]));
        if is_flipped { mesh.add_quad(b, a, d, c) } else { mesh.add_quad(a, b, c, d) }
    }

    /// Строит крышу и возвращает место трубы.
    fn add(&self, mesh: &mut TileMeshBuilder) -> [f64; 3] {
        const OVERHANG: f64 = 0.5;
        const THICKNESS: f64 = 0.14;
        let OutlineMetrics { half_length, half_width, cos, sin, x, y, .. } = self.metrics;
        let slope = self.rise / half_width;
        let (length, width) = (half_length + OVERHANG, half_width + OVERHANG);
        let slope_length = length2(1.0, slope);
        let low = self.eave - OVERHANG * slope;
        let ridge = self.eave + self.rise;
        for side in [1.0, -1.0] {
            let is_flipped = side < 0.0;
            let up = [0.0, (side * slope) / slope_length, 1.0 / slope_length];
            let paint = Paint { normal: up, color: self.roof_color };
            let top = THICKNESS;
            let slant = width * slope_length;
            let [a, b, c, d] = [
                ([length, side * width, low + top], [length, 0.0]),
                ([-length, side * width, low + top], [-length, 0.0]),
                ([-length, 0.0, ridge + top], [-length, slant]),
                ([length, 0.0, ridge + top], [length, slant]),
            ]
            .map(|(at, uv)| self.vertex(mesh, at, 3, paint, uv));
            if is_flipped {
                mesh.add_quad(b, a, d, c)
            } else {
                mesh.add_quad(a, b, c, d)
            }
            let bottom = [[-length, side * width, low], [length, side * width, low], [length, 0.0, ridge], [-length, 0.0, ridge]];
            self.add_face(mesh, bottom, Paint { normal: up.map(|v| -v), color: TRIM }, is_flipped);
            let edge = [
                [length, side * width, low - 0.03],
                [-length, side * width, low - 0.03],
                [-length, side * width, low + top],
                [length, side * width, low + top],
            ];
            self.add_face(mesh, edge, Paint { normal: [0.0, side, 0.0], color: TRIM }, is_flipped);
            for end in [1.0, -1.0] {
                let board = [
                    [end * length, 0.0, ridge - 0.08],
                    [end * length, side * width, low - 0.08],
                    [end * length, side * width, low + top],
                    [end * length, 0.0, ridge + top],
                ];
                self.add_face(mesh, board, Paint { normal: [end, 0.0, 0.0], color: TRIM }, end * side < 0.0);
            }
        }
        self.add_gables(mesh, ridge);
        [x + half_length * 0.4 * cos + 0.38 * sin, ridge - 1.0, -(y + half_length * 0.4 * sin - 0.38 * cos)]
    }

    /// Фронтоны с окошком под коньком.
    fn add_gables(&self, mesh: &mut TileMeshBuilder, ridge: f64) {
        let OutlineMetrics { half_length, half_width, .. } = self.metrics;
        let house = self.house;
        let palette = |variant| variant_palette(9, variant).expect("у домиков есть цвета");
        let color = if house.roll(72.0) < 0.5 {
            let variant = self.metrics.style_variant(9, 0.0, house.roll(1.0), 0.0, false);
            house.tagged_wall_color().unwrap_or_else(|| *pick_at(palette(variant), house.roll(2.0)))
        } else {
            *pick_at(palette(1), house.roll(73.0))
        };
        for end in [1.0, -1.0] {
            let paint = |color| Paint { normal: [end, 0.0, 0.0], color };
            let u = end * half_length;
            let [apex, a, b] = [[u, 0.0, ridge], [u, -half_width * end, self.eave], [u, half_width * end, self.eave]]
                .map(|at| self.vertex(mesh, at, 9, paint(color), [0.0, 0.0]));
            mesh.add_quad(a, b, apex, apex);
            if self.rise <= 2.0 {
                continue;
            }
            let panels = [(0.04, 0.58, 0.35, 1.15, [232.0, 230.0, 224.0]), (0.07, 0.46, 0.47, 0.91, [44.0, 52.0, 60.0])];
            for (lift, half, above, height, color) in panels {
                let (u, y) = (end * (half_length + lift), self.eave + above);
                let corners = [[u, -half * end, y], [u, half * end, y], [u, half * end, y + height], [u, -half * end, y + height]];
                self.add_face(mesh, corners, paint(color), false);
            }
        }
    }
}

/// Вальмовая крыша со свесом. Возвращает место трубы.
fn add_low_hips(
    mesh: &mut TileMeshBuilder,
    house: House<'_>,
    paths: &[Path],
    metrics: &OutlineMetrics,
    eave: f64,
    roof_color: Rgb,
) -> Option<[f64; 3]> {
    let mut lower = shrink(paths, -0.45);
    let mut y = eave - 0.25;
    add_soffit(mesh, &clip_to_polygons(Operation::Difference, &lower, paths), y, TRIM);
    for path in &lower {
        for (i, start) in path.iter().enumerate() {
            let end = path[(i + 1) % path.len()];
            let (dx, dy) = ((end.x - start.x) as f64 / 100.0, (end.y - start.y) as f64 / 100.0);
            let length = length2(dx, dy);
            if length < 0.05 {
                continue;
            }
            let normal = [dy / length, 0.0, dx / length];
            let [from, to] = [start.to_meters(), end.to_meters()];
            let [a, b, c, d] = [(from, y), (to, y), (to, y + 0.15), (from, y + 0.15)]
                .map(|([x, z], height)| mesh.add_vertex([x, height, -z], 9, normal, TRIM, [0.0, 0.0]));
            mesh.add_quad(a, b, c, d);
        }
    }
    y += 0.15;
    let step = (metrics.width / 2.6).max(0.9);
    let rise = if house.roof_rise() > 0.0 { house.roof_rise() } else { 9.0 };
    let pitch = (rise / metrics.width.max(2.0)).min(0.75);
    for _ in 0..9 {
        let inner = without_slivers(shrink(&lower, step), 2000.0);
        if inner.is_empty() {
            break;
        }
        let high = y + step * pitch;
        add_band(mesh, &lower, &inner, Band { low: y, high, color: roof_color, material: 3, is_smooth: false });
        lower = inner;
        y = high;
    }
    add_flat_top(mesh, &lower, y, 3, roof_color, 255.0);
    let top = lower.first().filter(|_| metrics.area < 900.0)?;
    let [start_x, start_y] = top[0].to_meters();
    let count = top.len() as f64;
    let middle = top.iter().map(|point| point.to_meters()).fold([0.0, 0.0], |[x, y], point| [x + point[0] / count, y + point[1] / count]);
    let ratio = (length2(middle[0] - start_x, middle[1] - start_y) / 0.6).max(1.0);
    Some([start_x + (middle[0] - start_x) / ratio, y - 1.2, -(start_y + (middle[1] - start_y) / ratio)])
}
