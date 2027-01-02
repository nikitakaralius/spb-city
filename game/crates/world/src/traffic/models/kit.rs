//! Из чего собраны машины: плавные кривые, изогнутые листы, колёса и скруглённые тела.

use std::f64::consts::PI;

use shared::geometry::{Loft, PropMesh};
use shared::js::{self, cos, hypot, max, min, pow, sign, sin};
use shared::math::lerp;

pub type Point = [f64; 3];
pub type Color = [f64; 4];

pub const UNDERBODY: Color = [0.02, 0.02, 0.022, 0.5];
pub const CLADDING: Color = [0.034, 0.035, 0.038, 0.5];
pub const GLASS_SEAL: Color = [0.009, 0.009, 0.011, 0.451];
pub const CHROME: Color = [0.75, 0.76, 0.78, 0.64];
pub const SEAM: Color = [0.004, 0.004, 0.005, 0.5];
pub const DARK_TRIM: Color = [0.055, 0.056, 0.06, 0.5];

/// Подробность модели: дальняя, обычная и та, что рядом с игроком.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detail {
    Low,
    Medium,
    Full,
}

impl Detail {
    pub fn is_low(self) -> bool {
        self == Self::Low
    }

    pub fn pick<T>(self, full: T, medium: T, low: T) -> T {
        match self {
            Self::Low => low,
            Self::Medium => medium,
            Self::Full => full,
        }
    }
}

/// Чем покрыт лист: одним цветом или рисунком, который шейдер кладёт по месту на листе.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Finish {
    Plain(Color),
    /// доли по листу, сила и вид рисунка
    Picture {
        amount: f64,
        code: f64,
    },
    /// то же, но доли поменяны местами
    Turned {
        amount: f64,
        code: f64,
    },
    /// слева направо наоборот
    Mirrored {
        amount: f64,
        code: f64,
    },
}

impl Finish {
    pub const fn picture(code: f64, amount: f64) -> Self {
        Self::Picture { amount, code }
    }

    pub fn at(self, u: f64, v: f64) -> Color {
        match self {
            Self::Plain(color) => color,
            Self::Picture { amount, code } => [u, v, amount, code],
            Self::Turned { amount, code } => [v, u, amount, code],
            Self::Mirrored { amount, code } => [1.0 - u, v, amount, code],
        }
    }
}

impl From<Color> for Finish {
    fn from(color: Color) -> Self {
        Self::Plain(color)
    }
}

/// Куда сдвинуты добавляемые части: судно на крыльях приподнято, буксир стоит за баржей.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Shift {
    #[default]
    None,
    Up(f64),
    Along(f64),
}

impl Shift {
    fn apply(self, [x, y, z]: Point) -> Point {
        match self {
            Self::None => [x, y, z],
            Self::Up(rise) => [x, y + rise, z],
            Self::Along(offset) => [x, y, z + offset],
        }
    }
}

/// Модель, которую собирают.
#[derive(Clone, Debug, Default)]
pub struct Model {
    pub mesh: PropMesh,
    pub shift: Shift,
}

/// Лист: края по обеим осям, покрытие, середина тела, от которой смотрят нормали, и толщина.
#[derive(Clone, Copy, Debug)]
pub struct Sheet<'a> {
    pub us: &'a [f64],
    pub vs: &'a [f64],
    pub finish: Finish,
    pub center: Point,
    pub inflate: f64,
}

/// Точка листа и соседние по обеим осям, по ним считается нормаль.
struct Sample {
    point: Point,
    across: [Point; 2],
    along: [Point; 2],
}

const NORMAL_STEP: f64 = 0.001;

impl Model {
    pub fn vertex(&mut self, position: Point, normal: Point, color: Color) -> u32 {
        self.mesh.add_vertex(self.shift.apply(position), normal, color)
    }

    /// Брусок: середина низа, ширина, высота, глубина.
    pub fn block(&mut self, base: Point, size: [f64; 3], color: Color) {
        self.mesh.block(self.shift.apply(base), size, color);
    }

    pub fn tapered_block(&mut self, base: Point, size: [f64; 3], color: Color, top: [f64; 2]) {
        self.mesh.tapered_block(self.shift.apply(base), size, color, top);
    }

    pub fn cylinder(&mut self, base: Point, profile: &[[f64; 2]], color: Color, segments: u32) {
        self.stretched_cylinder(base, profile, color, segments, 1.0);
    }

    /// Тело вращения, вытянутое вдоль.
    pub fn stretched_cylinder(&mut self, base: Point, profile: &[[f64; 2]], color: Color, segments: u32, scale_z: f64) {
        self.mesh.cylinder(self.shift.apply(base), profile, color, segments, [1.0, scale_z]);
    }

    /// Стержень с сечением по кольцам точек.
    pub fn rod<const N: usize>(&mut self, rings: [[Point; N]; 2], color: Color, with_caps: bool) {
        self.mesh.loft(Loft { rings: &rings, color, with_caps });
    }

    pub fn quad(&mut self, corners: [Point; 4], normal: Point, finish: impl Into<Finish>) {
        let finish = finish.into();
        const AT: [[f64; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let quad = std::array::from_fn(|i| self.vertex(corners[i], normal, finish.at(AT[i][0], AT[i][1])));
        self.mesh.add_quad(quad);
    }

    /// Многоугольник вокруг первой вершины.
    pub fn fan(&mut self, rim: &[u32]) {
        self.mesh.add_fan(rim);
    }

    /// Изогнутый лист с нормалями наружу.
    pub fn sheet(&mut self, sheet: Sheet, surface: impl Fn(f64, f64) -> Point) {
        let ends = |samples: &[f64]| {
            let (first, last) = (samples[0], samples[samples.len() - 1]);
            (min(first, last), max(first, last))
        };
        let ((u_min, u_max), (v_min, v_max)) = (ends(sheet.us), ends(sheet.vs));
        self.add_sheet(sheet, |u, v| Sample {
            point: surface(u, v),
            across: [surface(min(u + NORMAL_STEP, u_max), v), surface(max(u - NORMAL_STEP, u_min), v)],
            along: [surface(u, min(v + NORMAL_STEP, v_max)), surface(u, max(v - NORMAL_STEP, v_min))],
        });
    }

    /// Лист, у которого нормали берут с другой поверхности и на другой высоте.
    pub fn sheet_with_normals(
        &mut self,
        sheet: Sheet,
        surface: impl Fn(f64, f64) -> Point,
        normal_surface: impl Fn(f64, f64) -> Point,
        normal_v: impl Fn(f64, f64) -> f64,
    ) {
        let (first, last) = (sheet.us[0], sheet.us[sheet.us.len() - 1]);
        let (u_min, u_max) = (min(first, last), max(first, last));
        self.add_sheet(sheet, |u, v| {
            let normal_v = normal_v(u, v);
            Sample {
                point: surface(u, v),
                across: [normal_surface(min(u + NORMAL_STEP, u_max), normal_v), normal_surface(max(u - NORMAL_STEP, u_min), normal_v)],
                along: [normal_surface(u, normal_v + NORMAL_STEP), normal_surface(u, normal_v - NORMAL_STEP)],
            }
        });
    }

    fn add_sheet(&mut self, Sheet { us, vs, finish, center, inflate }: Sheet, sample: impl Fn(f64, f64) -> Sample) {
        let first_vertex = self.mesh.positions.len() as u32;
        let share = |samples: &[f64], x: f64| (x - samples[0]) / (samples[samples.len() - 1] - samples[0]);
        for &v in vs {
            for &u in us {
                let Sample { point, across, along } = sample(u, v);
                let [ux, uy, uz] = difference(across[0], across[1]);
                let [vx, vy, vz] = difference(along[0], along[1]);
                let out = difference(point, center);
                let mut normal = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
                let size = |[x, y, z]: Point| (x * x + y * y + z * z).sqrt();
                let mut length = size(normal);
                if length < 1e-10 {
                    normal = [out[0], out[1] * 0.3, out[2] * 0.1];
                    length = js::or(size(normal), 1.0);
                }
                if normal[0] * out[0] + normal[1] * out[1] + normal[2] * out[2] < 0.0 {
                    length = -length;
                }
                let normal = normal.map(|part| part / length);
                let place = std::array::from_fn(|axis| point[axis] + normal[axis] * inflate);
                let color = match finish {
                    Finish::Plain(color) => color,
                    picture => picture.at(share(us, u), share(vs, v)),
                };
                self.vertex(place, normal, color);
            }
        }
        let width = us.len() as u32;
        for row in 0..vs.len() as u32 - 1 {
            for column in 0..width - 1 {
                let base = first_vertex + row * width + column;
                self.mesh.add_quad([base, base + 1, base + width + 1, base + width]);
            }
        }
    }
}

fn difference(a: Point, b: Point) -> Point {
    std::array::from_fn(|axis| a[axis] - b[axis])
}

/// Плавная кривая по точкам, между ними не выходит за их высоту.
#[derive(Clone, Debug)]
pub struct Curve {
    knots: Vec<[f64; 2]>,
    tangents: Vec<f64>,
}

impl Curve {
    pub fn new(knots: &[[f64; 2]]) -> Self {
        let slopes: Vec<f64> = knots.windows(2).map(|pair| (pair[1][1] - pair[0][1]) / (pair[1][0] - pair[0][0])).collect();
        let last = knots.len() - 1;
        let tangent = |i: usize| match i {
            0 => slopes[0],
            _ if i == last => slopes[last - 1],
            _ if slopes[i - 1] * slopes[i] > 0.0 => (2.0 * slopes[i - 1] * slopes[i]) / (slopes[i - 1] + slopes[i]),
            _ => 0.0,
        };
        Self { knots: knots.to_vec(), tangents: (0..knots.len()).map(tangent).collect() }
    }

    pub fn at(&self, x: f64) -> f64 {
        let (first, last) = (self.knots[0], self.knots[self.knots.len() - 1]);
        if x <= first[0] {
            return first[1];
        }
        if x >= last[0] {
            return last[1];
        }
        let i = self.knots[1..].iter().position(|knot| x <= knot[0]).unwrap_or(0);
        let (left, right) = (self.knots[i], self.knots[i + 1]);
        let span = right[0] - left[0];
        let t = (x - left[0]) / span;
        let t2 = t * t;
        let t3 = t2 * t;
        (2.0 * t3 - 3.0 * t2 + 1.0) * left[1]
            + (t3 - 2.0 * t2 + t) * span * self.tangents[i]
            + (3.0 * t2 - 2.0 * t3) * right[1]
            + (t3 - t2) * span * self.tangents[i + 1]
    }
}

/// Равные шаги от одного края до другого.
pub fn steps(from: f64, to: f64, segments: u32) -> Vec<f64> {
    (0..=segments).map(|i| from + ((to - from) * f64::from(i)) / f64::from(segments)).collect()
}

/// Колесо: вынос вбок, радиус, место вдоль и ширина шины.
#[derive(Clone, Copy, Debug)]
pub struct WheelPair {
    pub x: f64,
    pub radius: f64,
    pub z: f64,
    pub tyre_width: f64,
    pub is_steel: bool,
}

/// Место вдоль кузова в долях: по нему шейдер крутит колёса.
fn encode_along(z: f64) -> f64 {
    (z + 4.0) / 8.0
}

impl Model {
    /// Пара колёс на оси: шина, протектор, диск.
    pub fn wheels(&mut self, WheelPair { x, radius, z, tyre_width: width, is_steel }: WheelPair, detail: Detail) {
        let tread = |v: f64| [encode_along(z), v, 0.0, 0.52];
        let segments = detail.pick(26, 15, 9);
        for side in [1.0, -1.0] {
            if detail.is_low() {
                let rim: Vec<u32> = (0..segments)
                    .map(|i| {
                        let angle = ((f64::from(i) + 0.5) / f64::from(segments)) * 2.0 * PI;
                        let place = [side * (x + 0.004), radius + sin(angle) * radius, z + cos(angle) * radius];
                        self.vertex(place, [side, 0.0, 0.0], tread(0.9))
                    })
                    .collect();
                self.fan(&rim);
            } else {
                // вынос вбок, радиус и нормаль: вбок и наружу
                let medium = [
                    [x - width, radius * 0.93, -0.3, 1.0],
                    [x - width * 0.88, radius, 0.0, 1.0],
                    [x - 0.026, radius * 0.995, 0.25, 1.0],
                    [x - 0.002, radius * 0.93, 0.9, 0.45],
                    [x + 0.002, radius * 0.8, 1.0, 0.0],
                    [x - 0.014, radius * 0.69, 1.0, -0.5],
                ];
                let full = [
                    [x - width, radius * 0.92, -0.3, 1.0],
                    [x - width * 0.88, radius, 0.0, 1.0],
                    [x - 0.042, radius, 0.08, 1.0],
                    [x - 0.018, radius * 0.985, 0.4, 0.9],
                    [x - 0.003, radius * 0.945, 0.85, 0.5],
                    [x + 0.003, radius * 0.86, 1.0, 0.08],
                    [x + 0.001, radius * 0.77, 1.0, -0.12],
                    [x - 0.01, radius * 0.705, 0.9, -0.45],
                    [x - 0.022, radius * 0.69, 0.3, -1.0],
                ];
                let profile: &[[f64; 4]] = if detail == Detail::Medium { &medium } else { &full };
                let mut previous: Option<Vec<u32>> = None;
                for &[ring_x, ring_radius, outward, radial] in profile {
                    let length = hypot(&[outward, radial]);
                    let ring: Vec<u32> = (0..=segments)
                        .map(|i| {
                            let angle = (f64::from(i) / f64::from(segments)) * 2.0 * PI;
                            let (cos, sin) = (cos(angle), sin(angle));
                            self.vertex(
                                [side * ring_x, radius + sin * ring_radius, z + cos * ring_radius],
                                [(side * outward) / length, (sin * radial) / length, (cos * radial) / length],
                                tread(ring_radius / radius),
                            )
                        })
                        .collect();
                    if let Some(previous) = previous {
                        for i in 0..segments as usize {
                            self.mesh.add_quad([previous[i], previous[i + 1], ring[i + 1], ring[i]]);
                        }
                    }
                    previous = Some(ring);
                }
            }
            let rim_radius = radius * if detail.is_low() { 0.7 } else { 0.705 };
            let face_x = if detail.is_low() { x + 0.01 } else { x - 0.016 };
            let face = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[u, v]: [f64; 2]| {
                let color = [(u + 1.0) / 2.0, (v + 1.0) / 2.0, encode_along(z), if is_steel { 0.533 } else { 0.53 }];
                self.vertex([side * face_x, radius + v * rim_radius, z + u * rim_radius], [side, 0.0, 0.0], color)
            });
            self.mesh.add_quad(face);
        }
    }

    pub fn super_ellipsoid(&mut self, shape: SuperEllipsoid) {
        let SuperEllipsoid { center: [x, y, z], radii: [rx, ry, rz], color, segments: [around, rows], exponent, shear } = shape;
        let turn = PI / f64::from(around);
        let sheet = Sheet {
            us: &steps(turn, 2.0 * PI + turn, around),
            vs: &steps(-PI / 2.0 + 0.03, PI / 2.0 - 0.03, rows),
            finish: color.into(),
            center: [x, y, z],
            inflate: 0.0,
        };
        let power = |value: f64| sign(value) * pow(value.abs(), exponent);
        self.sheet(sheet, |longitude, latitude| {
            let (flat, rise) = (power(cos(latitude)), power(sin(latitude)));
            [x + power(cos(longitude)) * flat * rx, y + rise * ry, z + power(sin(longitude)) * flat * rz + rise * shear]
        });
    }

    pub fn ellipsoid(&mut self, [x, y, z]: Point, [rx, ry, rz]: [f64; 3], color: Color, [around, rows]: [u32; 2]) {
        let sheet = Sheet {
            us: &steps(0.0, 2.0 * PI, around),
            vs: &steps(-PI / 2.0 + 0.02, PI / 2.0 - 0.02, rows),
            finish: color.into(),
            center: [x, y, z],
            inflate: 0.0,
        };
        self.sheet(sheet, |longitude, latitude| {
            [x + cos(longitude) * cos(latitude) * rx, y + sin(latitude) * ry, z + sin(longitude) * cos(latitude) * rz]
        });
    }
}

/// Тело между шаром и бруском: чем меньше степень, тем оно угловатее. `shear` клонит верх вперёд.
#[derive(Clone, Copy, Debug)]
pub struct SuperEllipsoid {
    pub center: Point,
    pub radii: [f64; 3],
    pub color: Color,
    pub segments: [u32; 2],
    pub exponent: f64,
    pub shear: f64,
}

/// Ближе к `to` тем сильнее, чем ближе `x` к `high`.
pub fn blend(from: f64, to: f64, x: f64, [low, high]: [f64; 2]) -> f64 {
    lerp(from, to, (x - low) / (high - low))
}
