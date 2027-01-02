use std::f64::consts::PI;

use shared::js::{asin, atan2, cos, max, min, or, sin};
use shared::math::length3;

use super::super::atlas::{ATLAS_HEIGHT, ATLAS_WIDTH, Sign};
use crate::car::DRIVER_EYE;

type Point = [f64; 3];

/// Подвижная деталь: её место в кадре задаёт своя матрица.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Part {
    #[default]
    Body,
    Wheel,
    SpeedNeedle,
    RevNeedle,
    GearLever,
    LeftWiper,
    RightWiper,
    Freshener,
}

/// Из чего сделано: по этому шейдер выбирает свет.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Skin {
    #[default]
    Plastic,
    Leather,
    Cloth,
    Chrome,
    BodyPaint,
    /// чёрное снаружи кабины
    Outside,
    /// картинка из атласа приборов
    Picture,
    Needle,
    RearMirror,
    SideMirror,
    Lamp,
}

fn normalize([x, y, z]: Point) -> Point {
    let length = or(length3(x, y, z), 1.0);
    [x / length, y / length, z / length]
}

fn cross(a: Point, b: Point) -> Point {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn subtract(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add_scaled(base: Point, offset: Point, scale: f64) -> Point {
    [base[0] + offset[0] * scale, base[1] + offset[1] * scale, base[2] + offset[2] * scale]
}

/// Куда ставят деталь: крен, наклон, разворот, потом сдвиг.
#[derive(Clone, Copy, Debug)]
pub(super) struct Place {
    origin: Point,
    pitch: f64,
    yaw: f64,
    roll: f64,
}

impl Place {
    pub fn at(origin: Point) -> Self {
        Self { origin, pitch: 0.0, yaw: 0.0, roll: 0.0 }
    }

    pub fn pitch(self, pitch: f64) -> Self {
        Self { pitch, ..self }
    }

    pub fn yaw(self, yaw: f64) -> Self {
        Self { yaw, ..self }
    }

    pub fn roll(self, roll: f64) -> Self {
        Self { roll, ..self }
    }

    /// Зеркало, в котором водитель видит сторону `seen`.
    pub fn mirror(origin: Point, seen: Point) -> Self {
        let [x, y, z] = normalize(add_scaled(normalize(subtract(DRIVER_EYE, origin)), normalize(seen), 1.0));
        Self::at(origin).pitch(-asin(y)).yaw(atan2(x, z))
    }

    fn turn(&self, [x, y, z]: Point) -> Point {
        let (x, y) = (x * cos(self.roll) - y * sin(self.roll), x * sin(self.roll) + y * cos(self.roll));
        let (y, z) = (y * cos(self.pitch) - z * sin(self.pitch), y * sin(self.pitch) + z * cos(self.pitch));
        [x * cos(self.yaw) + z * sin(self.yaw), y, -x * sin(self.yaw) + z * cos(self.yaw)]
    }

    fn put(&self, point: Point) -> Point {
        let [x, y, z] = self.turn(point);
        [x + self.origin[0], y + self.origin[1], z + self.origin[2]]
    }
}

/// Копилка вершин салона: новые берут нынешние краску, деталь и место.
#[derive(Clone, Debug, Default)]
pub struct CockpitMesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    /// Цвет и материал.
    pub colors: Vec<[f32; 4]>,
    /// Номер детали и место на картинке.
    pub details: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
    pub(super) part: Part,
    pub(super) place: Option<Place>,
    color: [f64; 3],
    skin: Skin,
}

impl CockpitMesh {
    pub(super) fn paint(&mut self, color: [f64; 3], skin: Skin) {
        (self.color, self.skin) = (color, skin);
    }

    pub(super) fn add_vertex(&mut self, point: Point, normal: Point, [u, v]: [f64; 2]) -> u32 {
        let (point, normal) = self.place.map_or((point, normal), |place| (place.put(point), place.turn(normal)));
        let [red, green, blue] = self.color;
        self.positions.push(point.map(|value| value as f32));
        self.normals.push(normal.map(|value| value as f32));
        self.colors.push([red, green, blue, f64::from(self.skin as u8)].map(|value| value as f32));
        self.details.push([f64::from(self.part as u8), u, v].map(|value| value as f32));
        self.positions.len() as u32 - 1
    }

    pub(super) fn add_quad(&mut self, [a, b, c, d]: [u32; 4]) {
        self.indices.extend([a, b, c, a, c, d]);
    }

    /// Коробка со скошенными рёбрами.
    pub(super) fn block(&mut self, center: Point, half: Point, bevel: f64) {
        let bevel = min(min(min(bevel, half[0]), half[1]), half[2]);
        // у каждого угла три точки, по одной на грань; знаки угла это биты его номера
        let corners: [[u32; 3]; 8] = std::array::from_fn(|corner| {
            let signs: Point = [4, 2, 1].map(|bit| if corner & bit == 0 { -1.0 } else { 1.0 });
            std::array::from_fn(|face| {
                let point = std::array::from_fn(|axis| center[axis] + signs[axis] * (half[axis] - if axis == face { 0.0 } else { bevel }));
                let mut normal = [0.0; 3];
                normal[face] = signs[face];
                self.add_vertex(point, normal, [0.0; 2])
            })
        });
        for face in 0..3 {
            let bit = [4, 2, 1][face];
            let [(first, first_bit), (second, second_bit)] = [[(1, 2), (2, 1)], [(0, 4), (2, 1)], [(0, 4), (1, 2)]][face];
            for side in [0, bit] {
                let around = [side, side + first_bit, side + first_bit + second_bit, side + second_bit];
                self.add_quad(around.map(|corner: usize| corners[corner][face]));
            }
            for from in [0, second_bit, first_bit, first_bit + second_bit] {
                self.add_quad([corners[from][first], corners[from + bit][first], corners[from + bit][second], corners[from][second]]);
            }
        }
        self.indices.extend(corners.as_flattened());
    }

    /// Поверхность по точке от u и v. `map` говорит, какое место картинки попадёт в точку.
    pub(super) fn striped_surface(
        &mut self,
        point_at: impl Fn(f64, f64) -> Point,
        across: u32,
        along: u32,
        map: impl Fn(f64, f64, Point) -> [f64; 2],
    ) {
        let first = self.positions.len() as u32;
        for j in 0..=along {
            for i in 0..=across {
                let (u, v) = (f64::from(i) / f64::from(across), f64::from(j) / f64::from(along));
                let point = point_at(u, v);
                let side = subtract(point_at(min(1.0, u + 0.004), v), point_at(max(0.0, u - 0.004), v));
                let down = subtract(point_at(u, min(1.0, v + 0.004)), point_at(u, max(0.0, v - 0.004)));
                self.add_vertex(point, normalize(cross(side, down)), map(u, v, point));
            }
        }
        for j in 0..along {
            for i in 0..across {
                let base = first + j * (across + 1) + i;
                self.add_quad([base, base + 1, base + across + 2, base + across + 1]);
            }
        }
    }

    pub(super) fn surface(&mut self, point_at: impl Fn(f64, f64) -> Point, across: u32, along: u32) {
        self.striped_surface(point_at, across, along, |u, v, _| [u, v]);
    }

    pub(super) fn mapped_surface(
        &mut self,
        point_at: impl Fn(f64, f64) -> Point,
        across: u32,
        along: u32,
        [left, top, right, bottom]: [f64; 4],
    ) {
        self.striped_surface(point_at, across, along, |u, v, _| [left + (right - left) * u, top + (bottom - top) * v]);
    }

    /// Профиль из точек (y, z), протянутый вдоль x, с крышками.
    pub(super) fn extrude(&mut self, profile: &[[f64; 2]], [from_x, to_x]: [f64; 2]) {
        let on = |x: f64, [y, z]: [f64; 2]| [x, y, z];
        for pair in profile.windows(2) {
            let (from, to) = (pair[0], pair[1]);
            let normal = normalize([0.0, to[1] - from[1], -(to[0] - from[0])]);
            let corners = [on(from_x, from), on(to_x, from), on(to_x, to), on(from_x, to)];
            let quad = corners.map(|corner| self.add_vertex(corner, normal, [0.0; 2]));
            self.add_quad(quad);
        }
        for (x, side) in [(from_x, -1.0), (to_x, 1.0)] {
            let ring: Vec<u32> = profile.iter().map(|&point| self.add_vertex(on(x, point), [side, 0.0, 0.0], [0.0; 2])).collect();
            for pair in ring[1..].windows(2) {
                self.indices.extend([ring[0], pair[0], pair[1]]);
            }
        }
    }

    fn add_tube(&mut self, path: &[Point], radius_at: impl Fn(f64) -> f64, sides: u32, is_closed: bool) {
        let count = path.len();
        let mut before: Option<(u32, Point)> = None;
        for k in 0..count + usize::from(is_closed) {
            let (next, last) =
                if is_closed { ((k + 1) % count, (k + count - 1) % count) } else { ((k + 1).min(count - 1), k.saturating_sub(1)) };
            let along = normalize(subtract(path[next], path[last]));
            let out = normalize(match before {
                Some((_, axis)) => add_scaled(axis, along, -(axis[0] * along[0] + axis[1] * along[1] + axis[2] * along[2])),
                None => cross(along, if along[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }),
            });
            let side = cross(along, out);
            let radius = radius_at(k as f64 / (count as f64 - 1.0));
            let ring = self.positions.len() as u32;
            for s in 0..=sides {
                let angle = (f64::from(s) / f64::from(sides)) * 2.0 * PI;
                let normal = add_scaled(out.map(|value| value * cos(angle)), side, sin(angle));
                self.add_vertex(add_scaled(path[k % count], normal, radius), normal, [0.0; 2]);
            }
            if let Some((previous, _)) = before {
                for s in 0..sides {
                    self.add_quad([previous + s, previous + s + 1, ring + s + 1, ring + s]);
                }
            }
            before = Some((ring, out));
        }
    }

    /// Трубка вдоль ломаной.
    pub(super) fn tube(&mut self, path: &[Point], radius: f64, sides: u32) {
        self.add_tube(path, |_| radius, sides, false);
    }

    /// Трубка, у которой толщина меняется от начала к концу.
    pub(super) fn tapered_tube(&mut self, path: &[Point], radius_at: impl Fn(f64) -> f64, sides: u32) {
        self.add_tube(path, radius_at, sides, false);
    }

    /// Трубка, замкнутая в кольцо.
    pub(super) fn ring(&mut self, path: &[Point], radius: f64, sides: u32) {
        self.add_tube(path, |_| radius, sides, true);
    }

    /// Тело вращения вокруг оси z из точек (радиус, высота).
    pub(super) fn revolve_at(&mut self, profile: &[[f64; 2]], segments: u32, center: Point) {
        for pair in profile.windows(2) {
            let (from, to) = (pair[0], pair[1]);
            let slope = normalize([to[1] - from[1], 0.0, -(to[0] - from[0])]);
            let first = self.positions.len() as u32;
            for s in 0..=segments {
                let angle = (f64::from(s) / f64::from(segments)) * 2.0 * PI;
                let (sin, cos) = (sin(angle), cos(angle));
                let normal = [cos * slope[0], sin * slope[0], slope[2]];
                for [radius, height] in [from, to] {
                    self.add_vertex([center[0] + cos * radius, center[1] + sin * radius, center[2] + height], normal, [0.0; 2]);
                }
            }
            for s in 0..segments {
                let at = first + s * 2;
                self.add_quad([at, at + 2, at + 3, at + 1]);
            }
        }
    }

    pub(super) fn revolve(&mut self, profile: &[[f64; 2]], segments: u32) {
        self.revolve_at(profile, segments, [0.0; 3]);
    }

    /// Круг с картинкой из атласа.
    pub(super) fn round_picture(&mut self, center: Point, radius: f64, sign: Sign, segments: u32) {
        let [x, y, width, height] = sign.place();
        let (middle_x, middle_y) = (x + width / 2.0, y + height / 2.0);
        self.add_circle(center, radius, segments, |cos, sin| {
            [(middle_x + cos * width * 0.497) / ATLAS_WIDTH, (middle_y - sin * height * 0.497) / ATLAS_HEIGHT]
        });
    }

    pub(super) fn disc(&mut self, center: Point, radius: f64, sign: Sign) {
        self.round_picture(center, radius, sign, 24);
    }

    /// Круглая лампочка.
    pub(super) fn lamp(&mut self, center: Point, radius: f64) {
        self.add_circle(center, radius, 12, |_, _| [0.0; 2]);
    }

    fn add_circle(&mut self, center: Point, radius: f64, segments: u32, map: impl Fn(f64, f64) -> [f64; 2]) {
        let forward = [0.0, 0.0, 1.0];
        let middle = self.add_vertex(center, forward, map(0.0, 0.0));
        for s in 0..=segments {
            let angle = (f64::from(s) / f64::from(segments)) * 2.0 * PI;
            let (sin, cos) = (sin(angle), cos(angle));
            let rim = self.add_vertex([center[0] + cos * radius, center[1] + sin * radius, center[2]], forward, map(cos, sin));
            if s > 0 {
                self.indices.extend([middle, rim - 1, rim]);
            }
        }
    }

    /// Прямоугольник с картинкой из атласа.
    pub(super) fn decal(&mut self, center: Point, half_width: f64, half_height: f64, sign: Sign) {
        let [x, y, width, height] = sign.place();
        let quad = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[right, up]: [f64; 2]| {
            self.add_vertex(
                [center[0] + right * half_width, center[1] + up * half_height, center[2]],
                [0.0, 0.0, 1.0],
                [(x + (right * 0.5 + 0.5) * width) / ATLAS_WIDTH, (y + (0.5 - up * 0.5) * height) / ATLAS_HEIGHT],
            )
        });
        self.add_quad(quad);
    }
}
