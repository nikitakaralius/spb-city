use std::f64::consts::PI;

use gpu::scene::{Attribute, Geometry};
use shared::js::{cos, hypot, max, or, pow, sin};

pub type Point = [f64; 3];
/// Что угодно для шейдера: у самолётов цвет и вид поверхности.
pub type Look = [f64; 4];

/// Сечение корпуса: где вдоль него, на какой высоте, половины размеров и насколько угловатое.
#[derive(Clone, Copy, Debug)]
pub struct Section {
    pub at: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    /// 2: круг, 4 и больше: скруглённый прямоугольник.
    pub power: f64,
}

pub const fn section(at: f64, y: f64, width: f64, height: f64, power: f64) -> Section {
    Section { at, y, width, height, power }
}

fn minus(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] - b[i])
}

fn cross([a, b, c]: Point, [x, y, z]: Point) -> Point {
    [b * z - c * y, c * x - a * z, a * y - b * x]
}

fn unit(vector: Point) -> Point {
    let length = or(hypot(&vector), 1.0);
    vector.map(|value| value / length)
}

/// Цвет в линейном свете, в котором считают шейдеры.
pub fn paint(color: u32) -> [f64; 3] {
    [16, 8, 0].map(|shift| pow(f64::from(color >> shift & 255) / 255.0, 2.2))
}

/// Круглая труба, которая может сужаться.
#[derive(Clone, Copy, Debug)]
pub struct Tube {
    pub from: Point,
    pub to: Point,
    pub radius: f64,
    pub end: f64,
    pub sides: usize,
}

impl Tube {
    pub const fn new(from: Point, to: Point, radius: f64) -> Self {
        Self { from, to, radius, end: radius, sides: 6 }
    }

    #[must_use]
    pub const fn sides(self, sides: usize) -> Self {
        Self { sides, ..self }
    }

    /// Радиус на дальнем конце.
    #[must_use]
    pub const fn end(self, end: f64) -> Self {
        Self { end, ..self }
    }
}

/// Сетка из простых форм. Оси: x вправо, y вверх, вперёд значит -z.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shape {
    pub position: Vec<Point>,
    pub normal: Vec<Point>,
    pub look: Vec<Look>,
    pub index: Vec<u16>,
}

impl Shape {
    pub fn vertex(&mut self, point: Point, normal: Point, look: Look) -> u16 {
        self.position.push(point);
        self.normal.push(normal);
        self.look.push(look);
        (self.position.len() - 1) as u16
    }

    pub fn quad(&mut self, [a, b, c, d]: [u16; 4]) {
        self.index.extend([a, b, c, a, c, d]);
    }

    /// Гладкая поверхность по рядам точек. `is_closed`: конец ряда сходится с началом.
    pub fn surface(&mut self, rows: &[Vec<Point>], look_at: impl Fn(usize, usize) -> Look, is_closed: bool) {
        let count = rows[0].len();
        let before = |i: usize| if is_closed { (i + count - 1) % count } else { i.saturating_sub(1) };
        let after = |i: usize| if is_closed { (i + 1) % count } else { (i + 1).min(count - 1) };
        let mut ids: Vec<Vec<u16>> = Vec::with_capacity(rows.len());
        for (row, points) in rows.iter().enumerate() {
            let (next, last) = (&rows[(row + 1).min(rows.len() - 1)], &rows[row.saturating_sub(1)]);
            let vertices = points.iter().enumerate().map(|(i, &point)| {
                let (along, across) = (minus(next[i], last[i]), minus(points[after(i)], points[before(i)]));
                self.vertex(point, unit(cross(along, across)), look_at(row, i))
            });
            ids.push(vertices.collect());
        }
        for pair in ids.windows(2) {
            for i in 0..count - usize::from(!is_closed) {
                self.quad([pair[0][i], pair[1][i], pair[1][after(i)], pair[0][after(i)]]);
            }
        }
    }

    /// Плоский выпуклый многоугольник.
    pub fn face(&mut self, points: &[Point], look: Look) {
        let side = unit(cross(minus(points[1], points[0]), minus(points[2], points[0])));
        let ids: Vec<u16> = points.iter().map(|&point| self.vertex(point, side, look)).collect();
        for pair in ids[1..].windows(2) {
            self.index.extend([ids[0], pair[0], pair[1]]);
        }
    }

    pub fn cuboid(&mut self, [x, y, z]: Point, [width, height, length]: Point, look: Look) {
        const SIDES: [[u8; 4]; 6] = [[0, 2, 3, 1], [4, 5, 7, 6], [0, 4, 6, 2], [1, 3, 7, 5], [2, 6, 7, 3], [0, 1, 5, 4]];
        let half = |i: u8, bit: u8| if i & bit != 0 { 0.5 } else { -0.5 };
        let corner = |i: u8| [x + half(i, 1) * width, y + half(i, 2) * height, z + half(i, 4) * length];
        for side in SIDES {
            self.face(&side.map(corner), look);
        }
    }

    pub fn tube(&mut self, Tube { from, to, radius, end, sides }: Tube, look: Look) {
        let along = unit(minus(to, from));
        let right = unit(cross(along, if along[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }));
        let up = cross(right, along);
        let ring = |center: Point, size: f64| -> Vec<Point> {
            let around = (0..sides).map(|i| {
                let angle = i as f64 / sides as f64 * 2.0 * PI;
                let (c, s) = (cos(angle) * size, sin(angle) * size);
                std::array::from_fn(|axis| center[axis] + right[axis] * c + up[axis] * s)
            });
            around.collect()
        };
        let mut rings = [ring(from, radius), ring(to, end)];
        self.surface(&rings, |_, _| look, true);
        if radius > 0.03 {
            rings[0].reverse();
            self.face(&rings[0], look);
        }
        if end > 0.03 {
            self.face(&rings[1], look);
        }
    }

    pub fn geometry(&self) -> Geometry {
        let flat = |points: &[Point]| points.as_flattened().iter().map(|&value| value as f32).collect::<Vec<f32>>();
        let look: Vec<f32> = self.look.as_flattened().iter().map(|&value| value as f32).collect();
        Geometry::new()
            .with("position", Attribute::vertices(flat(&self.position), 3))
            .with("normal", Attribute::vertices(flat(&self.normal), 3))
            .with("aLook", Attribute::vertices(look, 4))
            .with_index(self.index.clone())
    }
}

/// Точки сечения корпуса по кругу.
pub fn outline(Section { at, y, width, height, power }: Section, sides: usize) -> Vec<Point> {
    let point = |i: usize| {
        let angle = i as f64 / sides as f64 * 2.0 * PI;
        let (c, s) = (cos(angle), sin(angle));
        let size = pow(pow(c.abs(), power) + pow(s.abs(), power), -1.0 / power);
        [c * size * width, y + s * size * height, -at]
    };
    (0..sides).map(point).collect()
}

/// Профиль крыла: замкнутый ряд точек. Вдоль хорды от 0 спереди до 1 и вверх в долях хорды.
pub fn wing_section(thickness: f64, points: usize) -> Vec<[f64; 2]> {
    let half = |share: f64| {
        let curve = 0.2969 * share.sqrt() - 0.126 * share - 0.3516 * pow(share, 2.0) + 0.2843 * pow(share, 3.0) - 0.1015 * pow(share, 4.0);
        5.0 * thickness * curve
    };
    let shares: Vec<f64> = (0..=points).map(|i| (1.0 - cos(i as f64 / points as f64 * PI)) / 2.0).collect();
    let top = shares.iter().map(|&share| [share, half(share) * 1.25]);
    let bottom = shares[1..points].iter().rev().map(|&share| [share, -half(share) * 0.75]);
    top.chain(bottom).collect()
}

/// Насколько хорда короче у самого кончика крыла.
pub(super) fn round_tip(share: f64) -> f64 {
    (1.0 - pow(max(0.0, (share.abs() - 0.88) / 0.125), 2.0) * 0.92).sqrt()
}
