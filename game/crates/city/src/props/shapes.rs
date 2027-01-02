//! Простые фигуры, из которых собраны предметы улиц. Порядок вершин тот же, что в старой игре.

use std::f64::consts::PI;

use shared::js::{cos, min, sin};
use shared::math::{length2, length3};

use super::coat::{Coat, Vertex};
use crate::tiles::TileMeshBuilder;

/// Место предмета: точка плитки и поворот.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub cos: f64,
    pub sin: f64,
}

impl Frame {
    pub fn new([x, y]: [f64; 2], yaw: f64) -> Self {
        Self { x, y, yaw, cos: cos(yaw), sin: sin(yaw) }
    }

    pub fn center(&self) -> [f64; 2] {
        [self.x, self.y]
    }

    /// Из координат предмета в координаты плитки: вдоль и поперёк.
    pub fn at(&self, along: f64, across: f64) -> [f64; 2] {
        [self.x + self.cos * along - self.sin * across, self.y + self.sin * along + self.cos * across]
    }

    /// То же с высотой.
    pub fn lift(&self, along: f64, across: f64, height: f64) -> [f64; 3] {
        lift(self.at(along, across), height)
    }
}

pub fn lift([x, y]: [f64; 2], height: f64) -> [f64; 3] {
    [x, y, height]
}

/// Вертикальный щит: середина, поворот, полуширина, низ и верх, отступ от середины.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Panel {
    pub center: [f64; 2],
    pub yaw: f64,
    pub half_width: f64,
    pub bottom: f64,
    pub top: f64,
    pub depth: f64,
}

/// Угол `step` из `steps` по кругу.
pub fn turn(step: f64, steps: f64) -> f64 {
    step / steps * 2.0 * PI
}

/// Фигуры для любой сетки. Точки: восток, север, высота.
pub trait Shapes {
    fn put(&mut self, vertex: Vertex) -> u32;

    fn triangle(&mut self, corners: [u32; 3]);

    fn quad(&mut self, corners: [u32; 4]);

    /// Четырёхугольник против часовой стрелки.
    fn face(&mut self, corners: [Vertex; 4]) {
        let corners = corners.map(|corner| self.put(corner));
        self.quad(corners);
    }

    fn cylinder(&mut self, at: [f64; 3], radii: [f64; 2], height: f64, sides: u32, coat: Coat) {
        self.tube(at, radii, height, sides, coat);
        let [x, y, z] = at;
        let radius = radii[1];
        if radius <= 0.02 {
            return;
        }
        let up = [0.0, 1.0, 0.0];
        let center = self.put(Vertex::new([x, y], z + height, up, coat));
        for i in 0..sides {
            let [from, to] = [i, i + 1].map(|k| {
                let angle = turn(f64::from(k), f64::from(sides));
                self.put(Vertex::new([x + cos(angle) * radius, y + sin(angle) * radius], z + height, up, coat))
            });
            self.triangle([center, from, to]);
        }
    }

    /// Цилиндр без крышки.
    fn tube(&mut self, [x, y, z]: [f64; 3], [bottom, top]: [f64; 2], height: f64, sides: u32, coat: Coat) {
        let mut previous: Option<[u32; 2]> = None;
        let mut quads = Vec::with_capacity(sides as usize);
        for i in 0..=sides {
            let angle = turn(f64::from(i), f64::from(sides));
            let (c, s) = (cos(angle), sin(angle));
            let u = f64::from(i) / f64::from(sides) * 4.0;
            let normal = [c, 0.05, -s];
            let low = self.put(Vertex::new([x + c * bottom, y + s * bottom], z, normal, coat).with_uv(u, 0.0));
            let high = self.put(Vertex::new([x + c * top, y + s * top], z + height, normal, coat).with_uv(u, height));
            if let Some([previous_low, previous_high]) = previous {
                quads.push([previous_low, low, high, previous_high]);
            }
            previous = Some([low, high]);
        }
        for quad in quads {
            self.quad(quad);
        }
    }

    fn panel(&mut self, panel: Panel, coat: Coat) {
        self.panel_side(panel, coat, 1.0);
    }

    fn two_sided_panel(&mut self, panel: Panel, coat: Coat) {
        self.panel_side(panel, coat, 1.0);
        self.panel_side(panel, coat, -1.0);
    }

    fn panel_side(&mut self, panel: Panel, coat: Coat, face: f64) {
        let Panel { center: [x, y], yaw, half_width, bottom, top, depth } = panel;
        let (c, s) = (cos(yaw), sin(yaw));
        let normal = [s * face, -c * face];
        let center = [x + normal[0] * depth, y + normal[1] * depth];
        let corner = |along: f64, z: f64| {
            Vertex::new([center[0] + c * along * face, center[1] + s * along * face], z, [normal[0], 0.0, -normal[1]], coat)
                .with_uv((along + half_width) / (2.0 * half_width), (z - bottom) / (top - bottom))
        };
        self.face([corner(-half_width, bottom), corner(half_width, bottom), corner(half_width, top), corner(-half_width, top)]);
    }

    /// Стоячий круг.
    fn disc(&mut self, [x, y, z]: [f64; 3], yaw: f64, radius: f64, depth: f64, segments: u32, coat: Coat) {
        let (c, s) = (cos(yaw), sin(yaw));
        let normal = [s, -c];
        let center = [x + normal[0] * depth, y + normal[1] * depth];
        let point =
            |along: f64, up: f64| Vertex::new([center[0] + c * along, center[1] + s * along], z + up, [normal[0], 0.0, -normal[1]], coat);
        let middle = self.put(point(0.0, 0.0));
        let rim: Vec<u32> = (0..segments)
            .map(|i| {
                let angle = turn(f64::from(i), f64::from(segments));
                self.put(point(cos(angle) * radius, sin(angle) * radius))
            })
            .collect();
        for (i, &from) in rim.iter().enumerate() {
            self.triangle([middle, from, rim[(i + 1) % rim.len()]]);
        }
    }

    /// Брусок квадратного сечения между двумя точками.
    fn bar(&mut self, from: [f64; 3], to: [f64; 3], radius: f64, coat: Coat) {
        let delta = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
        let length = match length3(delta[0], delta[1], delta[2]) {
            0.0 => 1.0,
            length => length,
        };
        let direction = delta.map(|channel| channel / length);
        let side = if direction[2].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [-direction[1], direction[0], 0.0] };
        let side_length = length3(side[0], side[1], side[2]);
        let side = side.map(|channel| channel / side_length);
        let up = [
            direction[1] * side[2] - direction[2] * side[1],
            direction[2] * side[0] - direction[0] * side[2],
            direction[0] * side[1] - direction[1] * side[0],
        ];
        let back = |axis: [f64; 3]| axis.map(|channel| -channel);
        for (face, width) in [(side, up), (up, side), (back(side), up), (back(up), side)] {
            let corner = |point: [f64; 3], sign: f64| {
                let [x, y, z] = [0, 1, 2].map(|i| point[i] + (face[i] + width[i] * sign) * radius);
                Vertex::new([x, y], z, [face[0], face[2], -face[1]], coat)
            };
            self.face([corner(from, -1.0), corner(from, 1.0), corner(to, 1.0), corner(to, -1.0)]);
        }
    }

    /// Плоское кольцо, стоящее на ребре.
    fn ring(&mut self, [x, y, z]: [f64; 3], yaw: f64, radius: f64, band: f64, segments: u32, coat: Coat) {
        let (c, s) = (cos(yaw), sin(yaw));
        let point = |angle: f64, radius: f64| {
            Vertex::new([x + c * cos(angle) * radius, y + s * cos(angle) * radius], z + sin(angle) * radius, [s, 0.2, c], coat)
        };
        for i in 0..segments {
            let [from, to] = [i, i + 1].map(|k| turn(f64::from(k), f64::from(segments)));
            self.face([point(from, radius - band), point(to, radius - band), point(to, radius), point(from, radius)]);
        }
    }

    /// Куст или цветок: три неровных яруса и макушка.
    fn foliage(&mut self, [x, y, z]: [f64; 3], radius: f64, height: f64, sides: u32, seed: f64, coat: Coat) {
        const WIDTHS: [f64; 3] = [0.8, 1.0, 0.62];
        const HEIGHTS: [f64; 3] = [0.0, 0.45, 0.85];
        let rings = [0, 1, 2].map(|level| {
            let step = level as f64;
            (0..sides)
                .map(|k| {
                    let k = f64::from(k);
                    let angle = turn(k + step * 0.5, f64::from(sides));
                    let wobble = 0.82 + 0.36 * (sin(k * 2.7 + step * 4.1 + seed * 40.0) * 0.5 + 0.5);
                    let ring_radius = radius * WIDTHS[level] * wobble;
                    let (c, s) = (cos(angle), sin(angle));
                    let shade = 0.62 + 0.2 * step + 0.16 * sin(k * 5.0 + step * 3.0 + seed * 20.0);
                    self.put(Vertex::new(
                        [x + c * ring_radius, y + s * ring_radius],
                        z + height * HEIGHTS[level] * wobble,
                        [c * 0.8, 0.3 + step * 0.35, -s * 0.8],
                        Coat { color: coat.color.map(|channel| min(255.0, channel * shade)), ..coat },
                    ))
                })
                .collect::<Vec<_>>()
        });
        let tip = self.put(Vertex::new([x, y], z + height, [0.0, 1.0, 0.0], coat));
        let sides = sides as usize;
        for k in 0..sides {
            let next = (k + 1) % sides;
            for level in 0..2 {
                self.quad([rings[level][k], rings[level][next], rings[level + 1][next], rings[level + 1][k]]);
            }
            self.triangle([rings[2][k], rings[2][next], tip]);
        }
    }

    /// Ящик: середина низа, поворот, полудлина и полуширина, высота.
    fn block(&mut self, [x, y, z]: [f64; 3], yaw: f64, [along, across]: [f64; 2], height: f64, coat: Coat) {
        let (c, s) = (cos(yaw), sin(yaw));
        let corners = [[-along, -across], [along, -across], [along, across], [-along, across]]
            .map(|[along, across]| [x + along * c - across * s, y + along * s + across * c]);
        for i in 0..4 {
            let (from, to) = (corners[i], corners[(i + 1) % 4]);
            let length = length2(to[0] - from[0], to[1] - from[1]);
            let normal = [(to[1] - from[1]) / length, 0.0, (to[0] - from[0]) / length];
            self.face([(from, z), (to, z), (to, z + height), (from, z + height)].map(|(p, z)| Vertex::new(p, z, normal, coat)));
        }
        self.face(corners.map(|corner| Vertex::new(corner, z + height, [0.0, 1.0, 0.0], coat)));
    }
}

impl Shapes for TileMeshBuilder {
    fn put(&mut self, Vertex { position, normal, coat, uv, alpha }: Vertex) -> u32 {
        self.add_vertex_with_alpha(position, coat.material, normal, coat.color, uv, alpha)
    }

    fn triangle(&mut self, [a, b, c]: [u32; 3]) {
        self.add_triangle(a, b, c);
    }

    fn quad(&mut self, [a, b, c, d]: [u32; 4]) {
        self.add_quad(a, b, c, d);
    }
}
