use shared::js::{atan2, cos, sin};
use shared::math::length2;

/// Рёбра контура по порядку.
pub(super) fn edges(ring: &[[f64; 2]]) -> impl Iterator<Item = ([f64; 2], [f64; 2])> {
    ring.iter().copied().zip(ring.iter().copied().cycle().skip(1))
}

/// Ребро `i` контура.
pub(super) fn edge_at(ring: &[[f64; 2]], i: usize) -> ([f64; 2], [f64; 2]) {
    (ring[i], ring[(i + 1) % ring.len()])
}

pub(super) fn length_of((a, b): ([f64; 2], [f64; 2])) -> f64 {
    length2(b[0] - a[0], b[1] - a[1])
}

pub(super) fn is_inside_ring(count: usize, point: impl Fn(usize) -> [f64; 2], x: f64, y: f64) -> bool {
    let mut is_inside = false;
    let Some(last) = count.checked_sub(1) else { return false };
    let mut before = point(last);
    for here in (0..count).map(point) {
        if (here[1] > y) != (before[1] > y) && x < ((before[0] - here[0]) * (y - here[1])) / (before[1] - here[1]) + here[0] {
            is_inside = !is_inside;
        }
        before = here;
    }
    is_inside
}

/// Размеры контура вдоль его самой длинной стороны.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OutlineMetrics {
    pub area: f64,
    /// Средняя ширина: удвоенная площадь на периметр.
    pub width: f64,
    pub angle: f64,
    pub cos: f64,
    pub sin: f64,
    /// Середина описанного прямоугольника.
    pub x: f64,
    pub y: f64,
    pub half_length: f64,
    pub half_width: f64,
}

impl OutlineMetrics {
    /// Место по отступам вдоль и поперёк от середины.
    pub fn place(&self, along: f64, across: f64) -> [f64; 2] {
        [self.x + along * self.cos - across * self.sin, self.y + along * self.sin + across * self.cos]
    }
}

/// Крайние значения вдоль оси и поперёк неё: u0, u1, v0, v1.
pub(super) fn span_along(ring: &[[f64; 2]], [cos, sin]: [f64; 2]) -> [f64; 4] {
    ring.iter().fold([1e9, -1e9, 1e9, -1e9], |[u0, u1, v0, v1], &[x, y]| {
        let (u, v) = (x * cos + y * sin, y * cos - x * sin);
        [f64::min(u0, u), f64::max(u1, u), f64::min(v0, v), f64::max(v1, v)]
    })
}

pub(super) fn doubled_area(ring: &[[f64; 2]]) -> f64 {
    edges(ring).fold(0.0, |area, (a, b)| area + (a[0] * b[1] - b[0] * a[1]))
}

/// Самая длинная сторона: длина и направление, не единичное. У пустого контура `None`.
pub(super) fn longest_edge(ring: &[[f64; 2]]) -> Option<(f64, [f64; 2])> {
    let sides = edges(ring).map(|(a, b)| (length_of((a, b)), [b[0] - a[0], b[1] - a[1]]));
    sides.fold(None, |best, side| if side.0 > best.map_or(0.0, |(length, _)| length) { Some(side) } else { best })
}

pub fn outline_metrics(ring: &[[f64; 2]]) -> OutlineMetrics {
    let doubled = doubled_area(ring);
    let perimeter = edges(ring).fold(0.0, |sum, edge| sum + length_of(edge));
    let angle = longest_edge(ring).map_or(0.0, |(_, [dx, dy])| atan2(dy, dx));
    let (cos, sin) = (cos(angle), sin(angle));
    let [u0, u1, v0, v1] = span_along(ring, [cos, sin]);
    let (u, v) = ((u0 + u1) / 2.0, (v0 + v1) / 2.0);
    OutlineMetrics {
        area: doubled.abs() / 2.0,
        width: doubled.abs() / perimeter,
        angle,
        cos,
        sin,
        x: u * cos - v * sin,
        y: u * sin + v * cos,
        half_length: (u1 - u0) / 2.0,
        half_width: (v1 - v0) / 2.0,
    }
}

/// Длина и ширина контура и направление длины.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OrientedSize {
    pub direction: [f64; 2],
    pub length: f64,
    pub width: f64,
}

pub fn oriented_size(ring: &[[f64; 2]]) -> OrientedSize {
    let [x, y] = longest_edge(ring).map_or([1.0, 0.0], |(length, step)| step.map(|v| v / length));
    let [u0, u1, v0, v1] = span_along(ring, [x, y]);
    if u1 - u0 >= v1 - v0 {
        OrientedSize { direction: [x, y], length: u1 - u0, width: v1 - v0 }
    } else {
        OrientedSize { direction: [-y, x], length: v1 - v0, width: u1 - u0 }
    }
}
