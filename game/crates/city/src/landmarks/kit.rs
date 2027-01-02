use std::f64::consts::PI;

use shared::geometry::{LatheOptions, MeshBuilder, Polygon, Rgb, add_flat_polygon};
use shared::js::{atan2, cos, round, sin};
use shared::landmarks::statues::{RoofFigure, add_roof_figure};
use shared::math::length2;

/// Восемь граней, плоскими сторонами по осям.
pub fn octagon() -> LatheOptions {
    LatheOptions { flat: true, start_angle: PI / 8.0, ..LatheOptions::segments(8) }
}

const DEGREE: f64 = PI / 180.0;

/// Ставит сборщик в середину отрезка карты, осью x вдоль него. Отвечает длиной отрезка.
pub fn align_to_edge(builder: &mut MeshBuilder, from: [f64; 2], to: [f64; 2]) -> f64 {
    align_to_edge_with_offset(builder, from, to, 0.0)
}

/// То же со сдвигом вправо от отрезка.
pub fn align_to_edge_with_offset(builder: &mut MeshBuilder, from: [f64; 2], to: [f64; 2], offset: f64) -> f64 {
    let length = length2(to[0] - from[0], to[1] - from[1]);
    let direction = [(to[0] - from[0]) / length, (to[1] - from[1]) / length];
    builder.at(
        (from[0] + to[0]) / 2.0 + direction[1] * offset,
        (from[1] + to[1]) / 2.0 - direction[0] * offset,
        atan2(direction[1], direction[0]) / DEGREE,
    );
    length
}

fn add_disc(builder: &mut MeshBuilder, [x, y, z]: [f64; 3], radius: f64, color: Rgb, material: f64) {
    let outline: [[f64; 2]; 24] = std::array::from_fn(|i| {
        let angle = i as f64 / 24.0 * 6.2832;
        [x + cos(angle) * radius, y + sin(angle) * radius]
    });
    add_flat_polygon(builder, Polygon::new(&outline, z, color).of(material));
}

/// Циферблат с делениями и стрелками.
pub fn add_clock_face(builder: &mut MeshBuilder, x: f64, y: f64, z: f64, radius: f64) {
    const HAND: Rgb = [30.0, 30.0, 32.0];
    add_disc(builder, [x, y, z], radius * 1.16, [74.0, 68.0, 58.0], 15.0);
    add_disc(builder, [x, y, z + 0.05], radius, [240.0, 238.0, 228.0], 19.0);
    for i in 0..12 {
        let angle = f64::from(i) * PI / 6.0;
        let mark = |share: f64| [x + cos(angle) * radius * share, y + sin(angle) * radius * share, z + 0.1];
        builder.bar(mark(0.78), mark(0.94), radius * 0.03, 17.0, HAND);
    }
    builder.bar([x, y, z + 0.12], [x + radius * 0.45, y + radius * 0.3, z + 0.12], radius * 0.045, 17.0, HAND).bar(
        [x, y, z + 0.12],
        [x - radius * 0.15, y + radius * 0.72, z + 0.12],
        radius * 0.035,
        17.0,
        HAND,
    );
}

/// Плоская крыша по контуру на карте, контур может быть невыпуклым. Оси возвращаются в начало карты.
pub fn add_flat_roof(builder: &mut MeshBuilder, outline: &[[f64; 2]], y: f64, material: f64, color: Rgb) {
    builder.at(0.0, 0.0, 0.0);
    let vertices: Vec<u32> =
        outline.iter().map(|&[x, z]| builder.add_vertex([x, y, -z], [0.0, 1.0, 0.0], material, color, [x, z])).collect();
    let cross = |a: usize, b: usize, c: usize| {
        let [a, b, c] = [outline[a], outline[b], outline[c]];
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    };
    let mut remaining: Vec<usize> = (0..outline.len()).collect();
    for _ in 0..400 {
        if remaining.len() <= 2 {
            break;
        }
        let count = remaining.len();
        let corners = |i: usize| [remaining[(i + count - 1) % count], remaining[i], remaining[(i + 1) % count]];
        let is_ear = |&i: &usize| {
            let [previous, current, next] = corners(i);
            let is_inside = |&other: &usize| {
                ![previous, current, next].contains(&other)
                    && cross(previous, current, other) >= 0.0
                    && cross(current, next, other) >= 0.0
                    && cross(next, previous, other) >= 0.0
            };
            cross(previous, current, next) > 0.0 && !remaining.iter().any(is_inside)
        };
        if let Some(ear) = (0..count).find(is_ear) {
            builder.add_indices(&corners(ear).map(|corner| vertices[corner]));
            remaining.remove(ear);
        }
    }
}

/// Фигура на крыше или у стены, в какую сторону смотрит, зависит от места.
pub fn add_guard(builder: &mut MeshBuilder, [x, y, z]: [f64; 3], scale: f64, material: f64, color: Rgb, has_wings: bool) {
    let variant = (round(x * 3.0 + z) as i32 & 1) as u32;
    add_roof_figure(builder, [x, y, z], scale, material, color, RoofFigure { variant, has_wings, ..RoofFigure::default() });
}
