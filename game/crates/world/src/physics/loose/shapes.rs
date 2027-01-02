//! Модели свободных предметов. Цвет это три доли и блеск.

use std::f64::consts::PI;

use shared::geometry::{Loft, PropMesh};
use shared::js;

use super::Thing;

type Color = [f64; 4];

const ROUND: [f64; 2] = [1.0, 1.0];
const ORANGE: Color = [0.86, 0.2, 0.03, 0.08];
const CERAMIC: Color = [0.82, 0.82, 0.8, 0.08];
const BLACK: Color = [0.03, 0.032, 0.036, 0.1];
const METAL: Color = [0.42, 0.43, 0.44, 0.14];
const WOOD: Color = [0.33, 0.17, 0.07, 0.04];
const PAINT: Color = [0.028, 0.05, 0.04, 0.1];
const MANNEQUIN: Color = [0.74, 0.68, 0.6, 0.12];
const TWIG: Color = [0.09, 0.05, 0.025, 0.0];

/// Чем рисуют предмет.
pub trait ShapeBuilder {
    fn mesh(&mut self) -> &mut PropMesh;

    fn block(&mut self, base: [f64; 3], size: [f64; 3], color: Color) {
        self.mesh().block(base, size, color);
    }

    fn cylinder(&mut self, base: [f64; 3], profile: &[[f64; 2]], color: Color, segments: u32, scale: [f64; 2]) {
        self.mesh().cylinder(base, profile, color, segments, scale);
    }

    fn loft(&mut self, rings: &[Vec<[f64; 3]>], color: Color) {
        self.mesh().loft(Loft { rings, color, with_caps: false });
    }
}

impl ShapeBuilder for PropMesh {
    fn mesh(&mut self) -> &mut PropMesh {
        self
    }
}

/// Сфера или сплюснутый эллипсоид.
#[derive(Clone, Copy)]
struct Ellipsoid {
    radius: f64,
    segments: usize,
    rings: usize,
    center: [f64; 3],
    squash: f64,
}

impl Ellipsoid {
    fn new(radius: f64, segments: usize, rings: usize) -> Self {
        Self { radius, segments, rings, center: [0.0; 3], squash: 1.0 }
    }

    fn at(self, center: [f64; 3]) -> Self {
        Self { center, ..self }
    }

    /// Цвет по номеру на параллели и номеру параллели.
    fn add(self, builder: &mut dyn ShapeBuilder, color: impl Fn(usize, usize) -> Color) {
        let Self { radius, segments, rings, center: [x, y, z], squash } = self;
        let mesh = builder.mesh();
        let first = mesh.positions.len() as u32;
        for j in 0..=rings {
            for i in 0..=segments {
                let phi = (i as f64 / segments as f64) * 2.0 * PI;
                let theta = (j as f64 / rings as f64) * PI;
                let normal = [js::cos(phi) * js::sin(theta), js::cos(theta), js::sin(phi) * js::sin(theta)];
                let place = [x + normal[0] * radius, y + normal[1] * radius * squash, z + normal[2] * radius];
                mesh.add_vertex(place, normal, color(i, j));
            }
        }
        let row = segments as u32 + 1;
        for j in 0..rings as u32 {
            for i in 0..segments as u32 {
                let a = first + j * row + i;
                mesh.add_quad([a, a + 1, a + row + 1, a + row]);
            }
        }
    }
}

fn shaded(color: Color, share: f64) -> Color {
    [color[0] * share, color[1] * share, color[2] * share, color[3]]
}

/// Грязноватый снег: светлота ходит в четыре ступени.
fn snow(base: f64, range: f64, step: usize) -> Color {
    let shade = base + (range * (step % 4) as f64) / 3.0;
    [shade, shade, shade * 1.04, 0.0]
}

fn urn(b: &mut dyn ShapeBuilder, variant: usize) {
    let paint = if variant & 1 == 1 { [0.075, 0.085, 0.082, 0.12] } else { [0.26, 0.27, 0.27, 0.12] };
    let bottom = -0.385;
    b.cylinder([0.0, bottom, 0.0], &[[0.17, 0.0], [0.24, 0.7]], paint, 10, ROUND);
    b.cylinder([0.0, bottom + 0.7, 0.0], &[[0.27, 0.0], [0.27, 0.07], [0.225, 0.07]], shaded(paint, 0.6), 10, ROUND);
    b.cylinder([0.0, bottom + 0.1, 0.0], &[[0.222, 0.5], [0.03, 0.505]], [0.02, 0.02, 0.02, 0.0], 10, ROUND);
    for band in [0.2, 0.42] {
        let profile = [[0.19 + band * 0.1, 0.0], [0.205 + band * 0.1, 0.012], [0.19 + band * 0.1, 0.024]];
        b.cylinder([0.0, bottom + band, 0.0], &profile, shaded(paint, 0.75), 10, ROUND);
    }
}

fn scooter_wheel(b: &mut dyn ShapeBuilder, [x, y]: [f64; 2], wheel_z: f64) {
    let mesh = b.mesh();
    let rim: Vec<[u32; 2]> = (0..=10)
        .map(|i| {
            let angle = (f64::from(i) / 10.0) * 2.0 * PI;
            let (cos, sin) = (js::cos(angle), js::sin(angle));
            [(-0.022, -0.4), (0.022, 0.4)].map(|(side, normal_x)| {
                let place = [if side < 0.0 { x - 0.022 } else { x + 0.022 }, y + 0.1 + sin * 0.1, wheel_z + cos * 0.1];
                mesh.add_vertex(place, [normal_x, sin, cos], BLACK)
            })
        })
        .collect();
    let left = mesh.add_vertex([x - 0.024, y + 0.1, wheel_z], [-1.0, 0.0, 0.0], METAL);
    let right = mesh.add_vertex([x + 0.024, y + 0.1, wheel_z], [1.0, 0.0, 0.0], METAL);
    for pair in rim.windows(2) {
        let ([a, b], [c, d]) = (pair[0], pair[1]);
        mesh.indices.extend([a, b, d, a, d, c, left, a, c, right, b, d]);
    }
}

fn scooter(b: &mut dyn ShapeBuilder, variant: usize) {
    let paint = if variant % 5 < 3 { [0.86, 0.55, 0.02, 0.1] } else { [0.6, 0.62, 0.6, 0.1] };
    let (x, y) = (-0.04, -0.42);
    b.block([x, y + 0.12, -0.02], [0.17, 0.05, 0.82], BLACK);
    b.block([x, y + 0.17, -0.02], [0.13, 0.008, 0.7], [0.09, 0.09, 0.1, 0.0]);
    b.block([x, y + 0.14, 0.42], [0.06, 0.06, 0.16], paint);
    b.cylinder([x, y + 0.18, 0.47], &[[0.032, 0.0], [0.026, 0.86]], paint, 7, ROUND);
    b.cylinder([x, y + 0.2, 0.47], &[[0.045, 0.0], [0.045, 0.16]], BLACK, 7, ROUND);
    b.block([x, y + 1.03, 0.44], [0.5, 0.035, 0.035], BLACK);
    for side in [-1.0, 1.0] {
        b.block([x + side * 0.21, y + 1.025, 0.435], [0.1, 0.045, 0.045], [0.015, 0.015, 0.015, 0.0]);
    }
    b.block([x, y + 1.05, 0.46], [0.07, 0.05, 0.05], METAL);
    b.block([x + 0.07, y, -0.12], [0.16, 0.015, 0.02], METAL);
    for wheel_z in [0.5, -0.5] {
        scooter_wheel(b, [x, y], wheel_z);
    }
}

fn cone(b: &mut dyn ShapeBuilder) {
    b.block([0.0, -0.21, 0.0], [0.36, 0.045, 0.36], BLACK);
    let radius = |height: f64| 0.145 - (0.112 * height) / 0.66;
    for (from, to, color) in
        [(0.045, 0.24, ORANGE), (0.24, 0.36, CERAMIC), (0.36, 0.48, ORANGE), (0.48, 0.56, CERAMIC), (0.56, 0.7, ORANGE)]
    {
        b.cylinder([0.0, -0.21, 0.0], &[[radius(from), from], [radius(to), to]], color, 12, ROUND);
    }
    b.cylinder([0.0, -0.21, 0.0], &[[radius(0.7), 0.7], [0.001, 0.702]], BLACK, 12, ROUND);
}

fn chair(b: &mut dyn ShapeBuilder, variant: usize) {
    let paint = if variant.is_multiple_of(3) { [0.3, 0.03, 0.03, 0.1] } else { PAINT };
    for x in [-0.17, 0.17] {
        b.block([x, -0.442, 0.18], [0.022, 0.46, 0.022], paint);
        b.block([x, -0.442, -0.18], [0.022, 0.89, 0.022], paint);
    }
    for i in 0..5 {
        b.block([0.0, -0.442 + 0.45, -0.16 + f64::from(i) * 0.08], [0.4, 0.022, 0.062], WOOD);
    }
    for y in [0.6, 0.7, 0.8] {
        b.block([0.0, -0.442 + y, -0.185], [0.34, 0.06, 0.016], WOOD);
    }
    for z in [-0.18, 0.18] {
        b.block([0.0, -0.442 + 0.2, z], [0.34, 0.016, 0.016], paint);
    }
}

fn table(b: &mut dyn ShapeBuilder) {
    let mut part = |[x, lift, z]: [f64; 3], profile: &[[f64; 2]], color, segments| {
        b.cylinder([x, if lift == 0.0 { -0.367 } else { -0.367 + lift }, z], profile, color, segments, ROUND);
    };
    part([0.0, 0.0, 0.0], &[[0.24, 0.0], [0.24, 0.03], [0.05, 0.07]], PAINT, 12);
    part([0.0, 0.05, 0.0], &[[0.028, 0.0], [0.028, 0.66]], PAINT, 7);
    part([0.0, 0.7, 0.0], &[[0.34, 0.0], [0.355, 0.012], [0.35, 0.03], [0.001, 0.031]], [0.55, 0.53, 0.49, 0.12], 16);
    part([0.0, 0.72, 0.0], &[[0.019, 0.0], [0.019, 1.76]], [0.5, 0.42, 0.3, 0.06], 6);
    part([0.14, 0.73, 0.1], &[[0.03, 0.0], [0.036, 0.07], [0.03, 0.07]], CERAMIC, 7);
    part([-0.15, 0.73, -0.05], &[[0.07, 0.0], [0.075, 0.012], [0.001, 0.013]], CERAMIC, 9);
}

fn pin(b: &mut dyn ShapeBuilder) {
    let red = [0.75, 0.05, 0.05, 0.13];
    let profile =
        [[0.055, 0.0], [0.07, 0.03], [0.098, 0.16], [0.092, 0.24], [0.05, 0.38], [0.042, 0.43], [0.056, 0.51], [0.05, 0.57], [0.001, 0.6]];
    b.cylinder([0.0, -0.3, 0.0], &profile, [0.88, 0.87, 0.83, 0.13], 12, ROUND);
    b.cylinder([0.0, 0.1, 0.0], &[[0.0475, 0.0], [0.0445, 0.03]], red, 12, ROUND);
    b.cylinder([0.0, 0.055, 0.0], &[[0.062, 0.0], [0.054, 0.025]], red, 12, ROUND);
}

fn ball(b: &mut dyn ShapeBuilder, variant: usize) {
    let [light, dark] = [
        [[0.8, 0.8, 0.78, 0.1], [0.02, 0.02, 0.022, 0.1]],
        [[0.75, 0.03, 0.03, 0.1], [0.03, 0.08, 0.45, 0.1]],
        [[0.85, 0.6, 0.03, 0.1], [0.04, 0.25, 0.1, 0.1]],
    ][variant % 3];
    Ellipsoid::new(0.115, 14, 9).add(b, |i, j| {
        let is_light = if variant.is_multiple_of(3) { !((i * 5 + j * 3) % 7 < 2 && j > 0 && j < 9) } else { j > 2 && j < 7 };
        if is_light { light } else { dark }
    });
}

fn cardboard(b: &mut dyn ShapeBuilder, variant: usize) {
    let color = [[0.42, 0.27, 0.14, 0.0], [0.46, 0.31, 0.17, 0.0], [0.36, 0.23, 0.12, 0.0]][variant % 3];
    b.block([0.0, -0.2, 0.0], [0.52, 0.4, 0.4], color);
    b.block([0.0, -0.19, 0.0], [0.522, 0.392, 0.06], [0.5, 0.42, 0.26, 0.08]);
    if variant & 1 == 1 {
        b.block([0.12, -0.06, 0.0], [0.1, 0.12, 0.404], [0.7, 0.68, 0.62, 0.0]);
    }
}

fn bottle(b: &mut dyn ShapeBuilder, variant: usize) {
    let glass = [[0.03, 0.13, 0.05, 0.14], [0.16, 0.07, 0.02, 0.14], [0.4, 0.5, 0.48, 0.14]][variant % 3];
    let profile = [[0.03, 0.0], [0.036, 0.01], [0.036, 0.15], [0.014, 0.2], [0.014, 0.25], [0.001, 0.252]];
    b.cylinder([0.0, -0.13, 0.0], &profile, glass, 9, ROUND);
    b.cylinder([0.0, -0.09, 0.0], &[[0.0368, 0.0], [0.0368, 0.07]], [0.7, 0.66, 0.5, 0.0], 9, ROUND);
    b.cylinder([0.0, 0.115, 0.0], &[[0.0155, 0.0], [0.0155, 0.015], [0.001, 0.016]], [0.5, 0.4, 0.1, 0.12], 7, ROUND);
}

/// Стаканчик, банка или скомканная бумага.
fn litter(b: &mut dyn ShapeBuilder, variant: usize) {
    match variant % 4 {
        0 => {
            let profile = [[0.03, 0.0], [0.04, 0.1], [0.036, 0.1], [0.028, 0.02]];
            b.cylinder([0.0, -0.05, 0.0], &profile, [0.75, 0.74, 0.7, 0.0], 8, ROUND);
        }
        1 => {
            let profile = [[0.026, 0.0], [0.032, 0.006], [0.032, 0.1], [0.026, 0.11], [0.001, 0.108]];
            let color = [[0.6, 0.04, 0.04, 0.14], [0.05, 0.2, 0.5, 0.14]][(variant >> 2) & 1];
            b.cylinder([0.0, -0.055, 0.0], &profile, color, 8, ROUND);
        }
        kind => Ellipsoid::new(0.055, 6, 4).add(b, |i, j| {
            let shade = 0.5 + (0.22 * ((i * 7 + j * 5) % 4) as f64) / 3.0;
            if kind == 2 { [shade, shade, shade * 0.96, 0.0] } else { [shade * 0.75, shade * 0.5, shade * 0.28, 0.0] }
        }),
    }
}

fn bag_body(b: &mut dyn ShapeBuilder, variant: usize, color: Color, stripe: Color) {
    const SEGMENTS: u32 = 16;
    const RINGS: u32 = 7;
    let mesh = b.mesh();
    let first = mesh.positions.len() as u32;
    for j in 0..=RINGS {
        for i in 0..=SEGMENTS {
            let angle = (f64::from(i) / f64::from(SEGMENTS)) * 2.0 * PI;
            let t = f64::from(j) / f64::from(RINGS);
            let crease = f64::from(i % SEGMENTS) * 1.7 + f64::from(j) * 2.3 + variant as f64;
            let bulge =
                (if j == 0 { 0.55 } else { 0.86 + 0.2 * js::sin(t * 2.6) }) * (1.0 + 0.1 * js::sin(crease) + 0.07 * js::sin(crease * 2.7));
            let (cos, sin) = (js::cos(angle), js::sin(angle));
            let squarish = |c: f64| js::sign(c) * js::pow(c.abs(), 0.6);
            let top = if j == RINGS { 0.3 } else { 1.0 };
            let place =
                [squarish(cos) * 0.145 * bulge, -0.23 + t * 0.35 + 0.012 * js::sin(crease * 1.3), squarish(sin) * 0.06 * bulge * top];
            let normal = [cos + 0.5 * js::sin(crease * 1.9), (t - 0.5) * -0.8 + 0.4 * js::cos(crease), sin + 0.5 * js::cos(crease * 2.3)];
            mesh.add_vertex(place, normal, if j > 2 && j < 5 { stripe } else { color });
        }
    }
    for j in 0..RINGS {
        for i in 0..SEGMENTS {
            let a = first + j * (SEGMENTS + 1) + i;
            mesh.indices.extend([a, a + SEGMENTS + 2, a + 1, a, a + SEGMENTS + 1, a + SEGMENTS + 2]);
        }
    }
}

fn bag_handle(b: &mut dyn ShapeBuilder, side: f64, face: f64, color: Color) {
    let mesh = b.mesh();
    let mut previous: Option<[u32; 2]> = None;
    for i in 0..=8 {
        let angle = (f64::from(i) / 8.0) * PI;
        let (cos, sin) = (js::cos(angle), js::sin(angle));
        let y = 0.09 + sin * 0.17;
        let z = 0.012 * face + side * 0.03 * sin * sin + 0.012 * js::sin(f64::from(i) * 1.9 + side);
        let x = side * (0.088 + 0.02 * sin);
        let pair = [[0.024, 0.03 * sin], [0.05, 0.0]]
            .map(|[out, drop]| mesh.add_vertex([x + cos * out, y - drop, z], [cos * 0.4, 0.3 * sin, face], color));
        if let Some([a, b]) = previous {
            let [c, d] = pair;
            mesh.indices.extend(if face > 0.0 { [a, b, d, a, d, c] } else { [a, d, b, a, c, d] });
        }
        previous = Some(pair);
    }
}

fn bag(b: &mut dyn ShapeBuilder, variant: usize) {
    let (color, stripe) = if variant & 1 == 1 {
        ([0.72, 0.13, 0.11, 0.1], [0.8, 0.78, 0.74, 0.1])
    } else {
        ([0.8, 0.82, 0.84, 0.1], [0.16, 0.32, 0.62, 0.1])
    };
    bag_body(b, variant, color, stripe);
    for side in [-1.0, 1.0] {
        for face in [1.0, -1.0] {
            bag_handle(b, side, face, color);
        }
    }
}

fn goal(b: &mut dyn ShapeBuilder) {
    let post = [0.84, 0.84, 0.82, 0.12];
    let net = [0.62, 0.64, 0.66, 0.0];
    for side in [-1.0, 1.0] {
        b.block([side * 1.2, -0.62, 0.35], [0.07, 1.24, 0.07], post);
        b.block([side * 1.2, -0.62, -0.02], [0.035, 0.035, 0.74], post);
        b.block([side * 1.2, -0.62, -0.38], [0.035, 1.16, 0.035], post);
    }
    b.block([0.0, 0.56, 0.35], [2.47, 0.07, 0.07], post);
    b.block([0.0, -0.62, -0.38], [2.4, 0.035, 0.035], post);
    b.block([0.0, 0.52, -0.38], [2.4, 0.03, 0.03], post);
    for i in -7..=7 {
        b.block([f64::from(i) * 0.15, -0.6, -0.38], [0.008, 1.12, 0.008], net);
    }
    for i in 1..8 {
        let y = -0.6 + f64::from(i) * 0.14;
        b.block([0.0, y, -0.38], [2.36, 0.008, 0.008], net);
        for side in [-1.0, 1.0] {
            b.block([side * 1.2, y, -0.02], [0.008, 0.008, 0.72], net);
        }
    }
    for i in 1..5 {
        for side in [-1.0, 1.0] {
            b.block([side * 1.2, -0.6, 0.35 - f64::from(i) * 0.145], [0.008, 1.12, 0.008], net);
        }
    }
}

fn snowman_torso(b: &mut dyn ShapeBuilder) {
    Ellipsoid::new(0.31, 14, 10).add(b, |i, j| snow(0.77, 0.07, i * 5 + j * 7));
    for y in [-0.1, 0.03, 0.15_f64] {
        Ellipsoid::new(0.026, 6, 4).at([0.0, y, (0.096 - y * y).sqrt() + 0.004]).add(b, |_, _| [0.02, 0.02, 0.022, 0.0]);
    }
    for side in [-1.0, 1.0] {
        for i in 0..5 {
            b.block([side * (0.29 + f64::from(i) * 0.09), 0.08 + f64::from(i) * 0.035, 0.02], [0.1, 0.022, 0.022], TWIG);
        }
        b.block([side * 0.62, 0.25, 0.05], [0.02, 0.12, 0.02], TWIG);
        b.block([side * 0.66, 0.22, -0.02], [0.12, 0.02, 0.02], TWIG);
    }
}

fn snowman_head(b: &mut dyn ShapeBuilder, variant: usize) {
    let coal = |_, _| [0.015, 0.015, 0.017, 0.1];
    Ellipsoid::new(0.22, 14, 9).add(b, |i, j| snow(0.78, 0.07, i * 5 + j * 7));
    for side in [-1.0, 1.0] {
        Ellipsoid::new(0.022, 6, 4).at([side * 0.075, 0.05, 0.205]).add(b, coal);
    }
    for i in 0..4 {
        let i = f64::from(i);
        let thickness = 0.05 - i * 0.012;
        b.block([0.0, -0.012 - i * 0.002, 0.2 + i * 0.05], [thickness, thickness, 0.055], [0.85, 0.28, 0.03, 0.0]);
    }
    for i in -2..3 {
        let (i, away) = (f64::from(i), f64::from(i).abs());
        Ellipsoid::new(0.012, 5, 3).at([i * 0.032, -0.085 + away * 0.012, 0.2 - away * 0.006]).add(b, coal);
    }
    let hat = if variant & 1 == 1 { [0.55, 0.04, 0.04, 0.1] } else { [0.06, 0.14, 0.3, 0.1] };
    b.cylinder([0.0, 0.12, -0.02], &[[0.17, 0.0], [0.165, 0.02], [0.125, 0.25], [0.001, 0.252]], hat, 12, ROUND);
}

fn limb(b: &mut dyn ShapeBuilder, bottom: f64, top: f64, length: f64) {
    let profile = [
        [0.001, 0.0],
        [bottom * 0.8, 0.01],
        [bottom, bottom * 0.6],
        [top, length - top * 0.6],
        [top * 0.8, length - 0.01],
        [0.001, length],
    ];
    b.cylinder([0.0, -length / 2.0, 0.0], &profile, MANNEQUIN, 9, ROUND);
}

fn mannequin(b: &mut dyn ShapeBuilder, part: usize) {
    match part {
        0 => {
            let profile = [[0.001, 0.0], [0.09, 0.01], [0.15, 0.07], [0.145, 0.13], [0.12, 0.24]];
            b.cylinder([0.0, -0.12, 0.0], &profile, MANNEQUIN, 12, [1.08, 0.75]);
        }
        1 => {
            let body = [[0.11, 0.0], [0.115, 0.06], [0.16, 0.26], [0.17, 0.38], [0.13, 0.45], [0.05, 0.48], [0.045, 0.55]];
            b.cylinder([0.0, -0.24, 0.0], &body, MANNEQUIN, 14, [1.1, 0.68]);
            let shirt = [[0.125, 0.0], [0.13, 0.06], [0.172, 0.26], [0.182, 0.38], [0.14, 0.445]];
            b.cylinder([0.0, -0.245, 0.0], &shirt, [0.5, 0.04, 0.12, 0.05], 14, [1.1, 0.7]);
        }
        2 => Ellipsoid { squash: 1.28, ..Ellipsoid::new(0.1, 12, 9).at([0.0, 0.01, 0.005]) }.add(b, |_, _| MANNEQUIN),
        3 | 5 => limb(b, 0.038, 0.048, 0.3),
        4 | 6 => limb(b, 0.024, 0.038, 0.32),
        7 | 9 => limb(b, 0.054, 0.078, 0.44),
        _ => {
            limb(b, 0.034, 0.052, 0.44);
            b.block([0.0, -0.235, 0.05], [0.08, 0.05, 0.23], MANNEQUIN);
        }
    }
}

/// Рисует предмет вокруг середины его тела. `variant` выбирает окраску.
pub fn draw(thing: Thing, variant: usize, b: &mut dyn ShapeBuilder) {
    match thing {
        Thing::Urn => urn(b, variant),
        Thing::Scooter => scooter(b, variant),
        Thing::Cone => cone(b),
        Thing::Chair => chair(b, variant),
        Thing::Table => table(b),
        Thing::Pin => pin(b),
        Thing::BowlingBall => {
            Ellipsoid::new(0.2, 16, 10).add(b, |_, j| if j == 4 || j == 5 { [0.95, 0.82, 0.2, 0.14] } else { [0.09, 0.1, 0.4, 0.14] })
        }
        Thing::Ball => ball(b, variant),
        Thing::Cardboard => cardboard(b, variant),
        Thing::Bottle => bottle(b, variant),
        Thing::Litter => litter(b, variant),
        Thing::Bag => bag(b, variant),
        Thing::Goal => goal(b),
        Thing::Clod => Ellipsoid { squash: 0.86, ..Ellipsoid::new(0.12, 9, 6) }.add(b, |i, j| snow(0.74, 0.12, i * 7 + j * 3 + variant)),
        Thing::SnowmanBase => Ellipsoid::new(0.43, 16, 11).add(b, |i, j| snow(0.76, 0.07, i * 5 + j * 7)),
        Thing::SnowmanTorso => snowman_torso(b),
        Thing::SnowmanHead => snowman_head(b, variant),
        Thing::Mannequin(part) => mannequin(b, part),
    }
}
