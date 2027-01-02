use shared::geometry::{Mesh, MeshBuilder, Rgb};
use shared::js;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// Гладкое крашеное железо: столбы, провода, подставки.
pub(super) const METAL: f64 = 23.;
pub(super) const DARK_METAL: Rgb = [60., 62., 68.];
const WIRE_COLOR: Rgb = [40., 42., 46.];
/// Толщина обычного провода.
pub(super) const WIRE: f64 = 0.018;
pub(super) const THIN_WIRE: f64 = 0.012;

pub(super) type Point = [f64; 3];

/// Цвет лампочки, номер знает шейдер.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum BulbColor {
    #[default]
    Warm = 0,
    Cold = 1,
    Blue = 2,
    Red = 3,
    Gold = 4,
    Cyan = 6,
    Pink = 7,
}

/// Как лампочка горит, номер знает шейдер.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum BulbMode {
    #[default]
    Steady = 0,
    /// волна бежит вдоль нитки
    Running = 1,
    Blinking = 2,
    /// вспышка срывается и гаснет, как сосулька
    Falling = 3,
}

/// Нитка лампочек.
#[derive(Clone, Copy, Debug)]
pub(super) struct Strand {
    pub color: BulbColor,
    pub mode: BulbMode,
    /// метров между лампочками
    pub gap: f64,
    pub phase: f64,
    /// на сколько каждый метр отстаёт от предыдущего
    pub phase_per_meter: f64,
    pub size: f64,
}

impl Default for Strand {
    fn default() -> Self {
        Self { color: BulbColor::Warm, mode: BulbMode::Steady, gap: 0.34, phase: 0., phase_per_meter: 0.05, size: 0.4 }
    }
}

impl Strand {
    pub fn of(color: BulbColor) -> Self {
        Self { color, ..Self::default() }
    }

    pub fn gap(self, gap: f64) -> Self {
        Self { gap, ..self }
    }

    pub fn size(self, size: f64) -> Self {
        Self { size, ..self }
    }

    pub fn mode(self, mode: BulbMode) -> Self {
        Self { mode, ..self }
    }

    pub fn running(self, phase_per_meter: f64) -> Self {
        Self { mode: BulbMode::Running, phase_per_meter, ..self }
    }

    pub fn falling(self, phase_per_meter: f64) -> Self {
        Self { mode: BulbMode::Falling, phase_per_meter, ..self }
    }

    pub fn phase(self, phase: f64) -> Self {
        Self { phase, ..self }
    }
}

/// Лампочки: место в мире и четыре байта: цвет, мигание, вид, размер.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bulbs {
    pub places: Vec<f32>,
    pub looks: Vec<u8>,
}

impl Bulbs {
    pub fn count(&self) -> usize {
        self.places.len() / 3
    }

    pub(super) fn add(&mut self, place: Point, look: [f64; 4]) {
        self.places.extend(place.map(|number| number as f32));
        self.looks.extend(look.map(js::to_u8));
    }
}

/// Украшения города: лампочки и сетка проводов, столбов и подставок.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Decorations {
    pub bulbs: Bulbs,
    pub mesh: Mesh,
    /// стены для столкновений: отрезки на карте
    pub solids: Vec<[f64; 4]>,
}

pub(super) fn fraction(number: f64) -> f64 {
    number - number.floor()
}

fn between(from: Point, to: Point, t: f64) -> Point {
    std::array::from_fn(|axis| from[axis] + (to[axis] - from[axis]) * t)
}

/// Провисающая между двумя точками линия.
pub(super) fn sag_line(from: Point, to: Point, sag: f64, segments: u32) -> Vec<Point> {
    let hang = |i: u32| {
        let t = f64::from(i) / f64::from(segments);
        let [x, y, z] = between(from, to, t);
        [x, y - sag * 4. * t * (1. - t), z]
    };
    (0..=segments).map(hang).collect()
}

/// Собирает украшения в местных метрах вокруг точки, куда поставлено начало координат.
#[derive(Debug)]
pub(super) struct GarlandBuilder {
    pub mesh: MeshBuilder,
    bulbs: Bulbs,
    origin: [f64; 2],
    cos: f64,
    sin: f64,
}

impl Default for GarlandBuilder {
    fn default() -> Self {
        Self { mesh: MeshBuilder::new(), bulbs: Bulbs::default(), origin: [0., 0.], cos: 1., sin: 0. }
    }
}

impl GarlandBuilder {
    pub fn finish(self) -> Decorations {
        let Self { mesh, bulbs, .. } = self;
        Decorations { bulbs, mesh: mesh.mesh, solids: mesh.solids }
    }

    pub fn set_origin(&mut self, [x, y]: [f64; 2], angle: f64) {
        self.origin = [x, y];
        (self.sin, self.cos) = (js::sin(angle), js::cos(angle));
        self.mesh.at(x, y, angle * 180. / PI);
    }

    pub fn turn_origin(&mut self, angle: f64) {
        self.set_origin(self.origin, angle);
    }

    pub fn add_bulb(&mut self, [x, height, z]: Point, color: BulbColor, phase: f64, mode: BulbMode, size: f64) {
        let [origin_x, origin_y] = self.origin;
        let place = [origin_x + x * self.cos + z * self.sin, height, -origin_y - x * self.sin + z * self.cos];
        self.bulbs.add(place, [f64::from(color as u8), fraction(phase) * 255., f64::from(mode as u8), size * 255.]);
    }

    pub fn hang(&mut self, path: &[Point], strand: Strand) {
        self.hang_colored(path, strand, |_| strand.color);
    }

    /// Цвет выбирается по расстоянию от начала нитки.
    pub fn hang_colored(&mut self, path: &[Point], strand: Strand, color: impl Fn(f64) -> BulbColor) {
        let mut walked = 0.;
        let mut next = 0.;
        for pair in path.windows(2) {
            let (from, to) = (pair[0], pair[1]);
            let length = js::hypot(&[to[0] - from[0], to[1] - from[1], to[2] - from[2]]);
            while next < walked + length {
                let place = between(from, to, (next - walked) / length);
                self.add_bulb(place, color(next), strand.phase + next * strand.phase_per_meter, strand.mode, strand.size);
                next += strand.gap;
            }
            walked += length;
        }
    }

    /// Провод из трёх граней.
    pub fn add_wire(&mut self, path: &[Point], radius: f64) {
        for pair in path.windows(2) {
            let (dx, dz) = (pair[1][0] - pair[0][0], pair[1][2] - pair[0][2]);
            let length = js::or(js::hypot(&[dx, dz]), 1.);
            let sides = [[0., 1., 0.], [-dz / length * 0.87, -0.5, dx / length * 0.87], [dz / length * 0.87, -0.5, -dx / length * 0.87]];
            let edges = sides.map(|side| {
                [pair[0], pair[1]].map(|point| {
                    let place = std::array::from_fn(|axis| point[axis] + side[axis] * radius);
                    self.mesh.add_vertex(place, side, METAL, WIRE_COLOR, [0., 0.])
                })
            });
            for (at, edge) in edges.iter().enumerate() {
                let next = edges[(at + 1) % 3];
                self.mesh.add_quad([edge[0], next[0], next[1], edge[1]]);
            }
        }
    }

    pub fn add_star(&mut self, center: Point, radius: f64, rays: u32, color: BulbColor) {
        self.add_star_with_gap(center, radius, rays, color, radius * 0.11);
    }

    pub fn add_star_with_gap(&mut self, center: Point, radius: f64, rays: u32, color: BulbColor, gap: f64) {
        let [x, y, z] = center;
        for ray in 0..rays {
            let angle = f64::from(ray) / f64::from(rays) * TAU + FRAC_PI_2;
            let length = if ray % 2 == 1 { radius * 0.45 } else { radius };
            let tip = [x, y + js::sin(angle) * length, z + js::cos(angle) * length];
            self.hang(&[center, tip], Strand::of(color).gap(gap).falling(0.6 / radius));
        }
    }
}
