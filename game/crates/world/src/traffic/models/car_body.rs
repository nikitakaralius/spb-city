//! Кузов легковой по размерам: борта, арки, торцы, колёса и всё, что к нему крепят.

use std::f64::consts::PI;

use shared::geometry::PropMesh;
use shared::js::{acos, cos, hypot, max, min, pow, sign, sin};
use shared::math::{clamp, lerp};

use super::cabin::{Cab, Cabin};
use super::kit::{CLADDING, Color, Curve, Detail, Finish, Model, Point, SEAM, Sheet, UNDERBODY, WheelPair, steps};

/// Точки профиля: координата и значение.
pub type Profile = &'static [[f64; 2]];

/// Размеры и профили кузова в метрах, z к носу.
#[derive(Clone, Copy, Debug)]
pub struct CarSpec {
    pub half_width: f64,
    pub rear_z: f64,
    pub front_z: f64,
    pub rear_overhang: f64,
    pub front_overhang: f64,
    pub axles: &'static [f64],
    pub wheel_radius: f64,
    /// Высота плеча вдоль кузова.
    pub shoulder: Profile,
    pub front_bulge: Profile,
    pub rear_bulge: Profile,
    pub front_top: f64,
    pub rear_top: f64,
    pub cab: Cab,
    pub paint: Color,
    /// Доли ширины вдоль кузова.
    pub widths: Profile,
    /// Доли ширины по высоте борта: до излома и после.
    pub lower: Profile,
    pub upper: Profile,
    pub deck_crown: f64,
    pub hood_bulge: f64,
    pub arch_gap: f64,
    pub arch_flatten: f64,
    pub flare_width: f64,
    pub floor: f64,
    pub squareness: f64,
    pub tyre_width: f64,
    /// Вынос колёс вбок, обычно у самого борта.
    pub wheel_x: Option<f64>,
    pub has_cladding: bool,
    pub has_steel_wheels: bool,
    pub is_old: bool,
    pub has_chrome_handles: bool,
    /// Фары, швы, бамперы и остальное, у каждой модели своё.
    pub details: fn(&mut CarBody),
}

const LOWER_SECTION: Profile = &[[0.0, 0.925], [0.05, 0.955], [0.11, 0.972], [0.2, 0.963], [0.4, 0.977], [0.64, 1.0]];
const UPPER_SECTION: Profile = &[[0.64, 1.0], [0.71, 0.99], [0.82, 0.983], [0.92, 0.975], [0.97, 0.96], [1.0, 0.93]];

impl CarSpec {
    pub(super) const BASE: Self = Self {
        half_width: 0.0,
        rear_z: 0.0,
        front_z: 0.0,
        rear_overhang: 0.0,
        front_overhang: 0.0,
        axles: &[],
        wheel_radius: 0.0,
        shoulder: &[],
        front_bulge: &[],
        rear_bulge: &[],
        front_top: 0.0,
        rear_top: 0.0,
        cab: Cab::BASE,
        paint: [1.0, 1.0, 1.0, 0.0],
        widths: &[],
        lower: LOWER_SECTION,
        upper: UPPER_SECTION,
        deck_crown: 0.05,
        hood_bulge: 0.012,
        arch_gap: 0.05,
        arch_flatten: 1.0,
        flare_width: 0.016,
        floor: 0.22,
        squareness: 3.0,
        tyre_width: 0.2,
        wheel_x: None,
        has_cladding: false,
        has_steel_wheels: false,
        is_old: false,
        has_chrome_handles: false,
        details: |_| {},
    };
}

/// Передний или задний торец.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Front,
    Rear,
}

impl End {
    pub const BOTH: [Self; 2] = [Self::Front, Self::Rear];

    pub fn direction(self) -> f64 {
        match self {
            Self::Front => 1.0,
            Self::Rear => -1.0,
        }
    }
}

/// Поверхности кузова: по ним кладут борта, фары, швы и молдинги. z вдоль, t по высоте борта от 0 до 1.
#[derive(Clone, Debug)]
pub struct Shape {
    pub spec: CarSpec,
    pub detail: Detail,
    shoulder: Curve,
    widths: Curve,
    lower: Curve,
    upper: Curve,
    bulges: [Curve; 2],
    /// Где кончаются борта и начинаются торцы.
    pub z_rear: f64,
    pub z_front: f64,
    pub arch_radius: f64,
    pub top_width: f64,
    side_rows: Vec<f64>,
    end_columns: &'static [f64],
}

impl Shape {
    fn new(spec: CarSpec, detail: Detail) -> Self {
        Self {
            spec,
            detail,
            shoulder: Curve::new(spec.shoulder),
            widths: Curve::new(spec.widths),
            lower: Curve::new(spec.lower),
            upper: Curve::new(spec.upper),
            bulges: [Curve::new(spec.front_bulge), Curve::new(spec.rear_bulge)],
            z_rear: spec.rear_z + spec.rear_overhang,
            z_front: spec.front_z - spec.front_overhang,
            arch_radius: spec.wheel_radius + spec.arch_gap,
            top_width: spec.upper[spec.upper.len() - 1][1],
            side_rows: [profile_rows(spec.lower, 0, detail), profile_rows(spec.upper, 1, detail).split_off(1)].concat(),
            end_columns: detail.pick(
                &[-1.0, -0.985, -0.95, -0.89, -0.81, -0.7, -0.55, -0.36, -0.18, 0.0, 0.18, 0.36, 0.55, 0.7, 0.81, 0.89, 0.95, 0.985, 1.0],
                &[-1.0, -0.96, -0.86, -0.7, -0.45, 0.0, 0.45, 0.7, 0.86, 0.96, 1.0],
                &[-1.0, -0.86, -0.5, 0.5, 0.86, 1.0],
            ),
        }
    }

    pub fn half_width_at(&self, z: f64) -> f64 {
        self.spec.half_width * self.widths.at(z)
    }

    /// Нижний край борта: над колесом он поднимается аркой.
    fn sill(&self, z: f64) -> f64 {
        let mut height = self.spec.floor;
        for axle in self.spec.axles {
            let distance = (z - axle).abs();
            if distance <= self.arch_radius {
                let arch = (self.arch_radius * self.arch_radius - distance * distance).sqrt() * self.spec.arch_flatten;
                height = max(height, self.spec.wheel_radius + arch);
            }
        }
        height
    }

    fn width_share(&self, t: f64) -> f64 {
        if t <= self.spec.upper[0][0] { self.lower.at(t) } else { self.upper.at(t) }
    }

    /// Точка борта без выреза под колесо.
    pub fn flat_side(&self, z: f64, t: f64) -> Point {
        let spec = &self.spec;
        let height = lerp(spec.floor, self.shoulder.at(z), t);
        let mut flare = 0.0;
        if spec.flare_width != 0.0 && t < 0.96 {
            for axle in spec.axles {
                let radial = hypot(&[z - axle, max(0.0, height - spec.wheel_radius) / spec.arch_flatten]);
                let k = clamp(1.0 - (radial - self.arch_radius) / 0.13, 0.0, 1.0);
                flare = max(flare, k * k * (3.0 - 2.0 * k));
            }
        }
        let width = self.width_share(t) * self.half_width_at(z);
        [width + flare * spec.flare_width * clamp((0.96 - t) / 0.25, 0.0, 1.0), height, z]
    }

    fn above_arch(&self, z: f64, t: f64) -> f64 {
        max(t, (self.sill(z) - self.spec.floor) / (self.shoulder.at(z) - self.spec.floor))
    }

    /// Точка борта, не ниже арки.
    pub fn side(&self, z: f64, t: f64) -> Point {
        self.flat_side(z, self.above_arch(z, t))
    }

    /// Капот и багажник: z вдоль, x поперёк.
    pub fn top(&self, z: f64, x: f64) -> Point {
        let half_width = self.half_width_at(z) * self.top_width;
        let ratio = min(1.0, x.abs() / half_width);
        let bulge = if z > 0.0 {
            self.spec.hood_bulge * clamp((0.74 - ratio) / 0.1, 0.0, 1.0) * clamp((self.z_front + 0.1 - z) / 0.4, 0.0, 1.0)
        } else {
            0.0
        };
        [x, self.shoulder.at(z) + self.spec.deck_crown * (1.0 - pow(ratio, 2.6)) + bulge, z]
    }

    fn base_z(&self, end: End) -> f64 {
        match end {
            End::Front => self.z_front,
            End::Rear => self.z_rear,
        }
    }

    /// Точка торца: x в долях от -1 до 1, y высота в метрах.
    pub fn end(&self, end: End, x: f64, y: f64) -> Point {
        let (overhang, bulge) = match end {
            End::Front => (self.spec.front_overhang, &self.bulges[0]),
            End::Rear => (self.spec.rear_overhang, &self.bulges[1]),
        };
        let base_z = self.base_z(end);
        let angle = ((1.0 - x.abs()) * PI) / 2.0;
        let t = clamp((y - self.spec.floor) / (self.shoulder.at(base_z) - self.spec.floor), 0.0, 1.0);
        let power = 2.0 / self.spec.squareness;
        [
            sign(x) * self.width_share(t) * self.half_width_at(base_z) * pow(cos(angle), power),
            y,
            base_z + end.direction() * max(0.02, overhang + bulge.at(y)) * pow(sin(angle), power),
        ]
    }

    /// Высота верхнего края торца.
    pub fn end_top(&self, end: End, x: f64) -> f64 {
        let top = match end {
            End::Front => self.spec.front_top,
            End::Rear => self.spec.rear_top,
        };
        lerp(self.shoulder.at(self.base_z(end)), top, pow(1.0 - pow(x.abs(), 3.0), 0.8))
    }

    /// Доля ширины торца, на которой лежит точка в `x` метров от середины.
    pub fn end_share(&self, x: f64) -> f64 {
        sign(x) * (1.0 - acos(pow(x.abs(), self.spec.squareness / 2.0)) / (PI / 2.0))
    }

    fn along_samples(&self) -> Vec<f64> {
        let (z_rear, z_front) = (self.z_rear, self.z_front);
        let mut samples = if self.detail.is_low() {
            vec![z_rear, z_front]
        } else {
            steps(z_rear, z_front, ((z_front - z_rear) / self.detail.pick(0.17, 0.3, 1.0)).ceil() as u32)
        };
        let offsets: &[f64] = self.detail.pick(
            &[
                -1.35, -1.15, -1.0006, -0.9994, -0.97, -0.88, -0.74, -0.55, -0.3, 0.0, 0.3, 0.55, 0.74, 0.88, 0.97, 0.9994, 1.0006, 1.15,
                1.35,
            ],
            &[-1.2, -1.0006, -0.9994, -0.94, -0.78, -0.5, 0.0, 0.5, 0.78, 0.94, 0.9994, 1.0006, 1.2],
            &[-1.0006, -0.9994, -0.8, -0.35, 0.35, 0.8, 0.9994, 1.0006],
        );
        for axle in self.spec.axles {
            samples.extend(offsets.iter().map(|offset| axle + offset * self.arch_radius));
        }
        samples.retain(|&z| z >= z_rear - 0.000001 && z <= z_front + 0.000001);
        samples.sort_by(f64::total_cmp);
        keep_apart(&samples, |gap, _| gap > 0.0002)
    }

    /// Высоты рядов накладки на борт.
    fn rows_between(&self, from: f64, to: f64) -> Vec<f64> {
        let inner = self.side_rows.iter().copied().filter(|&t| t > from + 0.01 && t < to - 0.01);
        std::iter::once(from).chain(inner).chain([to]).collect()
    }
}

/// Первое число и те, что прошли проверку расстояния до соседа слева.
fn keep_apart(sorted: &[f64], is_kept: impl Fn(f64, f64) -> bool) -> Vec<f64> {
    (0..sorted.len()).filter(|&i| i == 0 || is_kept(sorted[i] - sorted[i - 1], sorted[i])).map(|i| sorted[i]).collect()
}

fn profile_rows(profile: Profile, parity: usize, detail: Detail) -> Vec<f64> {
    let last = profile.len() - 1;
    let is_kept = |i: usize| match detail {
        Detail::Low => i == 0 || i == last,
        Detail::Medium => i == 0 || i == last || i % 2 == parity,
        Detail::Full => true,
    };
    (0..=last).filter(|&i| is_kept(i)).map(|i| profile[i][0]).collect()
}

/// Кузов, к которому крепят остальное.
#[derive(Clone, Debug)]
pub struct CarBody {
    pub model: Model,
    pub shape: Shape,
    pub cabin: Cabin,
}

/// Вырез, который зовут для обоих боков: 1 слева, -1 справа.
pub const SIDES: [f64; 2] = [1.0, -1.0];

/// Середина, от которой смотрят наружу накладки на борт и торец.
const PANEL_CENTER: Point = [0.0, 0.6, 0.0];

/// Собирает машину.
pub fn build_car(spec: CarSpec, detail: Detail) -> PropMesh {
    build_car_body(spec, detail).model.mesh
}

pub fn build_car_body(spec: CarSpec, detail: Detail) -> CarBody {
    let mut body = CarBody { model: Model::default(), shape: Shape::new(spec, detail), cabin: Cabin::new(spec.cab) };
    body.add_sides();
    if !detail.is_low() {
        body.add_arches();
    }
    body.add_decks();
    body.model.block(
        [0.0, spec.floor - 0.05, (spec.rear_z + spec.front_z) / 2.0],
        [spec.half_width * 1.6, 0.16, spec.front_z - spec.rear_z - spec.rear_overhang - spec.front_overhang - 0.15],
        UNDERBODY,
    );
    for end in End::BOTH {
        body.add_end(end);
    }
    for &axle in spec.axles {
        let wheels = WheelPair {
            x: spec.wheel_x.unwrap_or(spec.half_width - 0.02),
            radius: spec.wheel_radius,
            z: axle,
            tyre_width: spec.tyre_width,
            is_steel: spec.has_steel_wheels,
        };
        body.model.wheels(wheels, detail);
    }
    body.add_cabin();
    (spec.details)(&mut body);
    body
}

impl CarBody {
    pub fn detail(&self) -> Detail {
        self.shape.detail
    }

    pub fn is_low(&self) -> bool {
        self.shape.detail.is_low()
    }

    pub fn paint(&self) -> Color {
        self.shape.spec.paint
    }

    fn add_sides(&mut self) {
        let Self { model, shape, .. } = self;
        let along = shape.along_samples();
        let rows = [profile_rows(shape.spec.lower, 0, shape.detail), profile_rows(shape.spec.upper, 1, shape.detail)];
        for side in SIDES {
            for rows in &rows {
                let lowest = if rows[0] == 0.0 { 0.0 } else { rows[0] + 0.00001 };
                let to_side = |[x, y, z]: Point| [x * side, y, z];
                model.sheet_with_normals(
                    Sheet { us: &along, vs: rows, finish: shape.spec.paint.into(), center: PANEL_CENTER, inflate: 0.0 },
                    |z, t| to_side(shape.side(z, t)),
                    |z, t| to_side(shape.flat_side(z, clamp(t, lowest, 1.0))),
                    |z, t| shape.above_arch(z, t),
                );
            }
        }
    }

    /// Отогнутый край арки и ниша колеса.
    fn add_arches(&mut self) {
        let Self { model, shape, .. } = self;
        let spec = shape.spec;
        let samples = steps(-1.0, 1.0, shape.detail.pick(18, 10, 1));
        for side in SIDES {
            for &axle in spec.axles {
                let arch_z = |u: f64| axle + u * shape.arch_radius * 0.9995;
                let edge = if spec.has_cladding { CLADDING } else { spec.paint };
                for (insets, color) in [([0.0, 0.028], edge), ([0.028, 0.34], UNDERBODY)] {
                    let mut previous: Option<[u32; 2]> = None;
                    for &u in &samples {
                        let pair = insets.map(|inset| {
                            let point = shape.side(arch_z(u), 0.0);
                            let place = [side * (point[0] - inset), point[1], arch_z(u)];
                            let (dy, dz) = (spec.wheel_radius - place[1], axle - place[2]);
                            let span = shared::js::or(hypot(&[dy, dz]), 1.0);
                            model.vertex(place, [0.0, dy / span, dz / span], color)
                        });
                        if let Some(previous) = previous {
                            model.mesh.add_quad([previous[0], previous[1], pair[1], pair[0]]);
                        }
                        previous = Some(pair);
                    }
                }
                let well = Sheet {
                    us: &samples,
                    vs: &[0.0, 1.0],
                    finish: [0.012, 0.012, 0.013, 0.5].into(),
                    center: [0.0, 0.3, axle],
                    inflate: 0.0,
                };
                model.sheet(well, |u, t| {
                    let z = arch_z(u);
                    [side * (shape.half_width_at(axle) - 0.33), lerp(spec.floor - 0.06, shape.side(z, 0.0)[1], t), z]
                });
            }
        }
    }

    /// Багажник, капот и узкие полки вдоль окон.
    fn add_decks(&mut self) {
        let Self { model, shape, .. } = self;
        let cab = shape.spec.cab;
        let detail = shape.detail;
        let columns: &[f64] = detail.pick(
            &[-1.0, -0.92, -0.76, -0.68, -0.62, -0.35, 0.0, 0.35, 0.62, 0.68, 0.76, 0.92, 1.0],
            &[-1.0, -0.85, -0.7, -0.35, 0.0, 0.35, 0.7, 0.85, 1.0],
            &[-1.0, 0.0, 1.0],
        );
        let mut add = |from: f64, to: f64, segments: u32, columns: &[f64]| {
            let sheet = Sheet {
                us: columns,
                vs: &steps(from, to, segments),
                finish: shape.spec.paint.into(),
                center: [0.0, 0.2, (from + to) / 2.0],
                inflate: 0.0,
            };
            model.sheet(sheet, |u, z| shape.top(z, u * shape.half_width_at(z) * shape.top_width));
        };
        let rear_end = cab.trunk_base[0] + cab.rear_pillar[0] + 0.03;
        let hood_start = cab.hood_base[0] - cab.front_pillar[0] - 0.05;
        if rear_end > shape.z_rear {
            add(shape.z_rear, rear_end, detail.pick(5, 3, 1), columns);
        }
        add(hood_start, shape.z_front, detail.pick(9, 5, 2), columns);
        for side in SIDES {
            add(max(rear_end, shape.z_rear), hood_start, detail.pick(8, 5, 2), &[side, side * 0.84]);
        }
    }

    fn add_end(&mut self, end: End) {
        let Self { model, shape, .. } = self;
        let spec = shape.spec;
        let detail = shape.detail;
        let (z, bulge, top) = match end {
            End::Front => (shape.z_front, spec.front_bulge, spec.front_top),
            End::Rear => (shape.z_rear, spec.rear_bulge, spec.rear_top),
        };
        let rows = if detail.is_low() {
            vec![0.0, 0.35, 1.0]
        } else {
            let mut rows: Vec<f64> = bulge.iter().map(|knot| clamp((knot[0] - spec.floor) / (top - spec.floor), 0.0, 1.0)).collect();
            rows.extend([0.0, 1.0]);
            if detail == Detail::Full {
                rows.extend(steps(0.0, 1.0, 7));
            }
            rows.sort_by(f64::total_cmp);
            let least = detail.pick(0.02, 0.06, 1.0);
            keep_apart(&rows, |gap, t| gap > least || t == 1.0)
        };
        let columns = shape.end_columns;
        let sheet = |vs, color: Color, center| Sheet { us: columns, vs, finish: color.into(), center, inflate: 0.0 };
        model.sheet(sheet(&rows, spec.paint, [0.0, 0.4, 0.0]), |x, t| shape.end(end, x, lerp(spec.floor, shape.end_top(end, x), t)));
        if !detail.is_low() {
            model.sheet(sheet(&[0.0, 1.0], CLADDING, [0.0, 0.5, 0.0]), |x, t| {
                let point = shape.end(end, x, spec.floor);
                let chin = 1.0 - pow(x.abs(), 6.0);
                [point[0] * (1.0 - 0.05 * t), spec.floor - 0.045 * t * chin, point[2] - end.direction() * 0.03 * t]
            });
        }
        let rows: &[f64] = detail.pick(&[0.0, 0.12, 0.3, 0.55, 0.8, 1.0], &[0.0, 0.25, 0.6, 1.0], &[0.0, 1.0]);
        model.sheet(sheet(rows, spec.paint, [0.0, 0.1, z * 0.8]), |x, t| {
            let point = shape.end(end, x, shape.end_top(end, x));
            let deck = shape.top(z, point[0]);
            let ease = 1.0 - pow(1.0 - t, 1.8);
            [point[0], lerp(point[1], deck[1], ease), lerp(point[2], deck[2], t)]
        });
    }

    /// Накладка на торец от `x0` до `x1` в долях ширины. `heights` это нижний и верхний край в метрах.
    pub fn end_panel(&mut self, end: End, [x0, x1]: [f64; 2], heights: impl Fn(&Shape, f64) -> [f64; 2], look: PanelLook) {
        let Self { model, shape, .. } = self;
        let (low, high) = (min(x0, x1), max(x0, x1));
        let inner = shape.end_columns.iter().copied().filter(|&x| x > low + 0.01 && x < high - 0.01);
        let mut columns: Vec<f64> = std::iter::once(low).chain(inner).chain([high]).collect();
        if x0 >= x1 {
            columns.reverse();
        }
        let rows = steps(0.0, 1.0, if shape.detail.is_low() { 1 } else { look.rows });
        model.sheet(Sheet { us: &columns, vs: &rows, finish: look.finish, center: PANEL_CENTER, inflate: look.inflate }, |x, t| {
            let [bottom, top] = heights(shape, x);
            shape.end(end, x, lerp(bottom, top, t))
        });
    }

    /// Круглая накладка на торец: x и y в метрах.
    pub fn disc(&mut self, end: End, [x, y]: [f64; 2], radius: f64, finish: impl Into<Finish>, inflate: f64) {
        let finish = finish.into();
        let segments = self.detail().pick(20, 12, 7);
        let center = self.shape.end(end, self.shape.end_share(x), y);
        let rim: Vec<u32> = (0..segments)
            .map(|i| {
                let angle = (f64::from(i) / f64::from(segments)) * 2.0 * PI;
                let place = [center[0] + cos(angle) * radius, y + sin(angle) * radius, center[2] + end.direction() * inflate];
                self.model.vertex(place, [0.0, 0.0, end.direction()], finish.at(0.5 + 0.5 * cos(angle), 0.5 + 0.5 * sin(angle)))
            })
            .collect();
        self.model.fan(&rim);
    }

    /// Номерной знак.
    pub fn plate(&mut self, end: End, y: f64) {
        self.plate_of(end, y, 0.26, 0.014);
    }

    pub fn plate_of(&mut self, end: End, y: f64, half_width: f64, inflate: f64) {
        let direction = end.direction();
        let depth = |x: f64, y: f64| self.shape.end(end, x, y)[2] * direction;
        let z = max(max(depth(0.0, y), depth(0.0, y + 0.112)), depth(0.25, y + 0.05)) * direction + direction * inflate;
        const CORNERS: [[f64; 2]; 4] = [[-1.0, 0.0], [1.0, 0.0], [1.0, 1.0], [-1.0, 1.0]];
        let normal = [0.0, 0.0, direction];
        if !self.is_low() {
            let frame = CORNERS.map(|[x, t]| [x * (half_width + 0.012) * direction, y - 0.012 + t * 0.136, z - direction * 0.004]);
            self.model.quad(frame, normal, UNDERBODY);
        }
        let plate = CORNERS.map(|[x, t]| [x * half_width * direction, y + t * 0.112, z]);
        self.model.quad(plate, normal, Finish::picture(0.56, 0.0));
    }

    /// Полоса вдоль борта: от и до по z, от и до по высоте.
    pub fn strip(&mut self, side: f64, [from, to]: [f64; 2], rows: [f64; 2], finish: impl Into<Finish>, inflate: f64, segments: u32) {
        let Self { model, shape, .. } = self;
        let is_low = shape.detail.is_low();
        let rows = if is_low { rows.to_vec() } else { shape.rows_between(rows[0], rows[1]) };
        let sheet = Sheet {
            us: &steps(from, to, segments),
            vs: &rows,
            finish: finish.into(),
            center: PANEL_CENTER,
            inflate: if is_low { inflate + 0.02 } else { inflate },
        };
        model.sheet(sheet, |z, t| {
            let point = shape.side(clamp(z, shape.z_rear, shape.z_front), t);
            [side * point[0], point[1], z]
        });
    }

    /// Шов двери поперёк борта. `seam_z`: где он на каждой высоте.
    pub fn seam(&mut self, side: f64, seam_z: impl Fn(f64) -> f64, color: Color) {
        let Self { model, shape, .. } = self;
        let sheet =
            Sheet { us: &[0.0, 1.0], vs: &shape.rows_between(0.03, 0.995), finish: color.into(), center: PANEL_CENTER, inflate: 0.006 };
        model.sheet(sheet, |u, t| {
            let z = clamp(seam_z(t) + (u - 0.5) * 0.009, shape.z_rear, shape.z_front);
            let point = shape.side(z, t);
            [side * point[0], point[1], z]
        });
    }

    pub fn plain_seam(&mut self, side: f64, seam_z: f64) {
        self.seam(side, |_| seam_z, SEAM);
    }

    /// Накладка вокруг арки колеса.
    pub fn arch_trim(&mut self, side: f64, axle_z: f64, [inner, outer]: [f64; 2], color: Color, inflate: f64) {
        let Self { model, shape, .. } = self;
        let spec = shape.spec;
        let detail = shape.detail;
        let sheet = Sheet {
            us: &steps(-0.06, PI - -0.06, detail.pick(18, 12, 6)),
            vs: &[0.0, 1.0],
            finish: color.into(),
            center: PANEL_CENTER,
            inflate: if detail.is_low() { inflate + 0.02 } else { inflate },
        };
        model.sheet(sheet, |angle, u| {
            let radius = shape.arch_radius + lerp(inner, outer, u);
            let z = clamp(axle_z + cos(angle) * radius, shape.z_rear, shape.z_front);
            let y = spec.wheel_radius + sin(angle) * radius * spec.arch_flatten;
            let t = clamp((y - spec.floor) / (shape.shoulder.at(z) - spec.floor), 0.0, 1.0);
            [side * shape.flat_side(z, t)[0], max(spec.floor, y), z]
        });
    }
}

/// Чем покрыта накладка на торец, насколько приподнята и сколько в ней рядов.
#[derive(Clone, Copy, Debug)]
pub struct PanelLook {
    pub finish: Finish,
    pub inflate: f64,
    pub rows: u32,
}

pub fn look(finish: impl Into<Finish>, inflate: f64, rows: u32) -> PanelLook {
    PanelLook { finish: finish.into(), inflate, rows }
}
