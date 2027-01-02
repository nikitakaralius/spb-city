//! Автобус, троллейбус, вагоны трамвая, штанга, двери и салон.

use std::f64::consts::PI;

use shared::geometry::PropMesh;
use shared::js::{self, cos, max, min, pow, sign, sin};
use shared::math::{clamp, lerp};

use super::car_body::SIDES;
use super::faces::GRILLE;
use super::kit::{CHROME, Color, DARK_TRIM, Detail, Finish, Model, Point, Sheet, UNDERBODY, WheelPair, steps};

/// Где двери вагона и какой они ширины.
pub const TRAM_DOOR_Z: [f64; 2] = [-3.3, 1.9];
pub const TRAM_DOOR_WIDTH: f64 = 1.2;

const HALF_PI: f64 = PI / 2.0;
const BLACK_GLASS: Color = [0.012, 0.013, 0.015, 0.451];
const ROUTE_SIGN: Finish = Finish::picture(0.55, 0.0);
const HANDLE_ORANGE: Color = [0.75, 0.42, 0.03, 0.5];

/// Стекло: место на рисунке окон одно на весь лист.
const fn glass(u: f64, v: f64) -> Color {
    [u / 8.0, v / 3.0, 0.75, 0.3]
}

/// Скруглённая коробка: полуширина, радиусы углов, высоты юбки, начала ската и крыши.
#[derive(Clone, Copy, Debug)]
struct BoxSize {
    half_width: f64,
    half_length: f64,
    front_radius: f64,
    rear_radius: f64,
    skirt_y: f64,
    curve_y: f64,
    roof_y: f64,
    front_rake: f64,
    rake_start_y: f64,
    front_bulge: f64,
    rear_rake: f64,
}

/// Кузов-коробка. Обход s идёт от середины носа по борту к середине кормы.
struct BoxShell {
    size: BoxSize,
    is_low: bool,
    front_flat: f64,
    front_corner: f64,
    side_end: f64,
    rear_corner: f64,
    outline: f64,
    samples: Vec<f64>,
}

impl BoxShell {
    fn new(size: BoxSize, is_low: bool) -> Self {
        let front_flat = size.half_width - size.front_radius;
        let front_corner = front_flat + size.front_radius * HALF_PI;
        let side_end = front_corner + 2.0 * size.half_length - size.front_radius - size.rear_radius;
        let rear_corner = side_end + size.rear_radius * HALF_PI;
        let outline = rear_corner + size.half_width - size.rear_radius;
        let samples = if is_low {
            vec![0.0, front_flat, (front_flat + front_corner) / 2.0, front_corner, side_end, rear_corner, outline]
        } else {
            let mut samples = steps(0.0, front_flat, 3);
            for (from, to, segments) in
                [(front_flat, front_corner, 5), (front_corner, side_end, 12), (side_end, rear_corner, 4), (rear_corner, outline, 2)]
            {
                samples.extend(&steps(from, to, segments)[1..]);
            }
            samples
        };
        Self { size, is_low, front_flat, front_corner, side_end, rear_corner, outline, samples }
    }

    /// Точка обхода: вбок, вдоль и куда смотрит стенка.
    fn outline_at(&self, s: f64) -> [f64; 4] {
        let BoxSize { half_width, half_length, front_radius, rear_radius, .. } = self.size;
        if s < self.front_flat {
            [s, half_length, 0.0, 1.0]
        } else if s < self.front_corner {
            let angle = (s - self.front_flat) / front_radius;
            [self.front_flat + sin(angle) * front_radius, half_length - front_radius + cos(angle) * front_radius, sin(angle), cos(angle)]
        } else if s < self.side_end {
            [half_width, half_length - front_radius - (s - self.front_corner), 1.0, 0.0]
        } else if s < self.rear_corner {
            let angle = (s - self.side_end) / rear_radius;
            [
                half_width - rear_radius + cos(angle) * rear_radius,
                -half_length + rear_radius - sin(angle) * rear_radius,
                cos(angle),
                -sin(angle),
            ]
        } else {
            [half_width - rear_radius - (s - self.rear_corner), -half_length, 0.0, -1.0]
        }
    }

    fn point(&self, s: f64, y: f64) -> Point {
        let size = &self.size;
        let inset = if y > size.curve_y {
            let rise = size.roof_y - size.curve_y;
            (1.0 - max(0.0, 1.0 - pow((y - size.curve_y) / rise, 2.0)).sqrt()) * rise * 0.9
        } else if y < size.skirt_y + 0.25 {
            (size.skirt_y + 0.25 - y) * 0.18
        } else {
            0.0
        };
        let above = max(0.0, y - size.rake_start_y);
        let side = js::or(sign(s), 1.0);
        let [x, z, across, along] = self.outline_at(min(s.abs(), self.outline));
        let (frontness, rearness) = (max(0.0, along), max(0.0, -along));
        [
            side * (x - across * inset),
            y,
            z - along * inset - frontness * (size.front_rake * pow(above, 1.35) + size.front_bulge * pow(x / size.half_width, 2.0))
                + rearness * size.rear_rake * above,
        ]
    }

    /// Место на обходе, где борт проходит через z.
    fn side_at(&self, z: f64) -> f64 {
        self.front_corner + self.size.half_length - self.size.front_radius - z
    }

    /// Накладка на борт от одного места обхода до другого.
    fn on_side(&self, model: &mut Model, side: f64, [from, to]: [f64; 2], [y0, y1]: [f64; 2], finish: impl Into<Finish>, inflate: f64) {
        let mut samples = vec![from];
        if !self.is_low || from < self.front_corner {
            samples.extend(self.samples.iter().copied().filter(|&s| s > from + 0.01 && s < to - 0.01));
        }
        samples.push(to);
        let has_curve = y1 > self.size.curve_y && !self.is_low;
        let rows = if has_curve { vec![y0, min(self.size.curve_y, (y0 + y1) / 2.0), y1] } else { vec![y0, y1] };
        let reach = self.size.half_length - 1.0;
        let middle = clamp(self.outline_at((from + to) / 2.0)[1], -self.size.half_length + 1.0, reach);
        let sheet = Sheet { us: &samples, vs: &rows, finish: finish.into(), center: [0.0, 1.4, middle], inflate };
        model.sheet(sheet, |s, y| self.point(side * s, y));
    }

    fn on_both(&self, model: &mut Model, across: [f64; 2], rows: [f64; 2], finish: impl Into<Finish>, inflate: f64) {
        let finish = finish.into();
        for side in SIDES {
            self.on_side(model, side, across, rows, finish, inflate);
        }
    }

    fn front(&self, model: &mut Model, [x0, x1]: [f64; 2], [y0, y1]: [f64; 2], finish: impl Into<Finish>, inflate: f64) {
        let columns = steps(x0, x1, if self.is_low { 1 } else { 8 });
        let rows = if self.is_low { vec![y0, y1] } else { steps(y0, y1, 3) };
        let sheet = Sheet { us: &columns, vs: &rows, finish: finish.into(), center: [0.0, 1.4, 0.0], inflate };
        model.sheet(sheet, |x, y| self.point(x, y));
    }

    fn rear(&self, model: &mut Model, [x0, x1]: [f64; 2], rows: [f64; 2], finish: impl Into<Finish>, inflate: f64) {
        let sheet = Sheet { us: &steps(x0, x1, 2), vs: &rows, finish: finish.into(), center: [0.0, 1.4, 0.0], inflate };
        model.sheet(sheet, |x, y| self.point(js::or(sign(x), 1.0) * (self.outline - x.abs()), y));
    }

    /// Накладка на нос или на корму.
    fn on_end(&self, model: &mut Model, is_front: bool, across: [f64; 2], rows: [f64; 2], finish: impl Into<Finish>, inflate: f64) {
        if is_front {
            self.front(model, across, rows, finish, inflate);
        } else {
            self.rear(model, across, rows, finish, inflate);
        }
    }

    /// Пояс вокруг всего кузова.
    fn belt(&self, model: &mut Model, [y0, y1]: [f64; 2], color: Color, rows: u32) {
        for side in SIDES {
            let sheet = Sheet { us: &self.samples, vs: &steps(y0, y1, rows), finish: color.into(), center: [0.0, 1.4, 0.0], inflate: 0.0 };
            model.sheet(sheet, |s, y| self.point(side * s, y));
        }
    }

    fn roof(&self, model: &mut Model, color: Color) {
        let BoxSize { half_length, roof_y, .. } = self.size;
        for side in SIDES {
            let sheet = Sheet { us: &self.samples, vs: &[0.0, 0.5, 1.0], finish: color.into(), center: [0.0, 1.0, 0.0], inflate: 0.0 };
            model.sheet(sheet, |s, t| {
                let point = self.point(side * s, roof_y);
                let z = lerp(point[2], clamp(point[2], -half_length + 1.2, half_length - 1.2), t);
                [point[0] * (1.0 - t), roof_y + 0.05 * t * (2.0 - t), z]
            });
        }
    }

    fn arch(&self, model: &mut Model, axle_z: f64, radius: f64) {
        for side in SIDES {
            let sheet = Sheet {
                us: &steps(0.0, PI, if self.is_low { 4 } else { 12 }),
                vs: &steps(0.0, 1.0, if self.is_low { 1 } else { 4 }),
                finish: UNDERBODY.into(),
                center: [0.0, 1.0, axle_z],
                inflate: 0.007,
            };
            model.sheet(sheet, |angle, t| {
                let s = self.side_at(axle_z - cos(angle) * radius * max(t, 0.02));
                self.point(side * s, self.size.skirt_y + max(0.0, sin(angle) * radius * max(t, 0.02)) + 0.002)
            });
        }
    }

    /// Задний фонарь: от и до, считая от середины кормы.
    fn tail_lamp(&self, model: &mut Model, side: f64, [outer, inner]: [f64; 2], rows: [f64; 2]) {
        let columns =
            if side > 0.0 { [self.outline - outer, self.outline - inner] } else { [-self.outline + outer, -self.outline + inner] };
        let finish = Finish::Turned { amount: 0.6, code: 0.96 };
        model.sheet(Sheet { us: &columns, vs: &rows, finish, center: [0.0, 1.0, 0.0], inflate: 0.014 }, |s, y| self.point(s, y));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BusKind {
    Bus,
    Trolleybus,
}

pub fn build_bus(kind: BusKind, is_low: bool) -> PropMesh {
    const TEAL: Color = [0.016, 0.2, 0.28, 0.451];
    let is_trolleybus = kind == BusKind::Trolleybus;
    let (upper, lower) = if is_trolleybus { ([0.56, 0.57, 0.57, 0.451], [0.02, 0.06, 0.2, 0.451]) } else { (TEAL, TEAL) };
    let glass = glass(4.75, 3.0);
    let shell = BoxShell::new(
        BoxSize {
            half_width: 1.265,
            half_length: 5.8,
            front_radius: 0.42,
            rear_radius: 0.2,
            skirt_y: 0.3,
            curve_y: 2.72,
            roof_y: 3.02,
            front_rake: 0.16,
            rake_start_y: 1.05,
            front_bulge: 0.1,
            rear_rake: 0.03,
        },
        is_low,
    );
    let mut model = Model::default();
    let m = &mut model;
    let between = |front: f64, rear: f64| [shell.side_at(front), shell.side_at(rear)];
    shell.belt(m, [0.3, if is_trolleybus { 1.02 } else { 2.72 }], lower, if is_low { 1 } else { 3 });
    if is_trolleybus {
        shell.belt(m, [1.02, 2.72], upper, if is_low { 1 } else { 2 });
    }
    shell.belt(m, [2.72, 3.02], upper, if is_low { 2 } else { 4 });
    shell.roof(m, upper);
    m.block([0.0, 0.2, 0.0], [2.1, 0.16, 10.9], UNDERBODY);
    shell.on_both(m, between(5.38, -5.45), [1.12, 2.62], BLACK_GLASS, 0.005);
    const WINDOWS: [[f64; 2]; 7] = [[5.3, 4.1], [4.02, 2.62], [2.54, 1.14], [1.06, -0.34], [-0.42, -1.82], [-1.9, -3.3], [-3.38, -4.78]];
    for [front, rear] in WINDOWS {
        shell.on_both(m, between(front, rear), [1.2, 2.5], glass, 0.009);
    }
    if !is_low {
        for &[front, rear] in &WINDOWS[1..6] {
            shell.on_both(m, between(front, rear), [2.12, 2.14], UNDERBODY, 0.014);
        }
        shell.on_both(m, between(5.3, -5.4), [0.98, 1.0], UNDERBODY, 0.008);
        shell.on_both(m, between(5.2, -5.5), [0.42, 0.5], DARK_TRIM, 0.012);
    }
    shell.front(m, [-1.24, 1.24], [1.08, 2.92], BLACK_GLASS, 0.006);
    shell.front(m, [-1.2, 1.2], [1.16, 2.44], glass, 0.011);
    shell.front(m, [-0.82, 0.82], [2.52, 2.8], ROUTE_SIGN, 0.014);
    shell.front(m, [-1.0, 1.0], [0.32, 0.52], DARK_TRIM, 0.012);
    if !is_low {
        shell.front(m, [-0.26, 0.26], [0.56, 0.67], Finish::picture(0.56, 0.0), 0.02);
        for side in SIDES {
            shell.front(m, [side * 0.1, side * 0.95], [1.17, 1.185], UNDERBODY, 0.03);
        }
    }
    for side in SIDES {
        let sheet = Sheet {
            us: &if side > 0.0 { steps(0.72, 1.3, 3) } else { steps(-0.72, -1.3, 3) },
            vs: &[0.62, 0.9],
            finish: Finish::picture(0.93, 0.3),
            center: [0.0, 1.0, 0.0],
            inflate: 0.012,
        };
        m.sheet(sheet, |x, y| shell.point(x, y + 0.1 * (x.abs() - 0.72)));
    }
    shell.rear(m, [-1.1, 1.1], [1.5, 2.5], glass, 0.01);
    shell.rear(m, [-0.95, 0.95], [0.62, 1.18], Finish::picture(GRILLE, 0.3), 0.012);
    shell.rear(m, [-0.4, 0.4], [2.58, 2.8], ROUTE_SIGN, 0.012);
    shell.rear(m, [-0.26, 0.26], [0.42, 0.53], Finish::Mirrored { amount: 0.0, code: 0.56 }, 0.02);
    for side in SIDES {
        shell.tail_lamp(m, side, [1.22, 1.0], [0.75, 1.35]);
    }
    for door_z in [4.62, -0.1, -4.05] {
        let half = if door_z > 4.0 { 0.52 } else { 0.64 };
        shell.on_side(m, -1.0, between(door_z + half, door_z - half), [0.36, 2.56], BLACK_GLASS, 0.013);
        for leaf in [[half - 0.05, 0.03], [-0.03, -half + 0.05]] {
            shell.on_side(m, -1.0, between(door_z + leaf[0], door_z + leaf[1]), [0.46, 2.48], glass, 0.018);
        }
        if !is_low {
            for offset in [0.07, -0.07] {
                m.block([-1.295, 1.1, door_z + offset], [0.025, 0.7, 0.03], HANDLE_ORANGE);
            }
        }
    }
    for z in [3.05, -2.75] {
        shell.arch(m, z, 0.6);
        let wheels = WheelPair { x: 1.285, radius: 0.49, z, tyre_width: 0.28, is_steel: false };
        m.wheels(wheels, if is_low { Detail::Low } else { Detail::Medium });
    }
    if !is_low {
        for side in SIDES {
            m.block([side * 1.42, 1.75, 5.86], [0.16, 0.42, 0.1], UNDERBODY);
            m.block([side * 1.33, 2.2, 5.72], [0.22, 0.05, 0.3], UNDERBODY);
            m.block([side * 1.42, 1.79, 5.805], [0.12, 0.34, 0.01], CHROME);
        }
    }
    if is_trolleybus {
        m.tapered_block([0.0, 3.02, 1.5], [1.7, 0.26, 2.8], upper, [0.94, 0.96]);
        m.block([0.0, 3.05, -1.2], [1.0, 0.3, 1.6], DARK_TRIM);
        for side in SIDES {
            m.block([side * 0.3, 3.3, -0.6], [0.1, 0.14, 0.5], UNDERBODY);
        }
        m.block([0.0, 3.04, -5.1], [1.5, 0.05, 0.08], CHROME);
    } else {
        m.tapered_block([0.0, 3.02, -1.4], [1.75, 0.24, 3.2], upper, [0.93, 0.95]);
        m.tapered_block([0.0, 3.02, 3.2], [1.3, 0.14, 1.2], upper, [0.9, 0.9]);
    }
    model.mesh
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TramCar {
    Lead,
    Trailer,
}

const TRAM_RED: Color = [0.25, 0.018, 0.016, 0.451];
const TRAM_CREAM: Color = [0.58, 0.52, 0.39, 0.451];
const TRAM_GLASS: Color = glass(5.3, 3.1);
const ROOF_GRAY: Color = [0.3, 0.29, 0.27, 0.5];
const WINDOW_RUBBER: Color = [0.015, 0.015, 0.017, 0.451];

pub fn build_tram_car(car: TramCar, is_low: bool) -> PropMesh {
    let is_lead = car == TramCar::Lead;
    let shell = BoxShell::new(
        BoxSize {
            half_width: 1.25,
            half_length: 6.5,
            front_radius: 0.55,
            rear_radius: 0.55,
            skirt_y: 0.34,
            curve_y: 2.78,
            roof_y: 3.16,
            front_rake: if is_lead { 0.17 } else { 0.1 },
            rake_start_y: 1.25,
            front_bulge: 0.12,
            rear_rake: 0.06,
        },
        is_low,
    );
    let mut model = Model::default();
    let m = &mut model;
    shell.belt(m, [0.34, 1.22], TRAM_RED, if is_low { 1 } else { 3 });
    shell.belt(m, [1.22, 2.78], [0.6, 0.52, 0.39, 0.451], if is_low { 1 } else { 2 });
    shell.belt(m, [2.78, 3.16], TRAM_CREAM, if is_low { 2 } else { 4 });
    shell.roof(m, ROOF_GRAY);
    m.block([0.0, 0.2, 0.0], [2.1, 0.16, 11.6], UNDERBODY);
    shell.on_both(m, [0.0, shell.outline], [1.2, 1.25], [0.5, 0.4, 0.12, 0.451], 0.008);
    shell.on_both(m, [0.0, shell.outline], [0.5, 0.54], TRAM_CREAM, 0.008);
    add_tram_windows(m, &shell);
    add_tram_doors(m, is_low);
    shell.on_end(m, is_lead, [-1.08, 1.08], [1.36, 2.42], WINDOW_RUBBER, 0.008);
    if is_lead {
        shell.on_end(m, is_lead, [-1.02, -0.03], [1.42, 2.36], TRAM_GLASS, 0.012);
        shell.on_end(m, is_lead, [0.03, 1.02], [1.42, 2.36], TRAM_GLASS, 0.012);
        shell.on_end(m, is_lead, [-0.72, 0.72], [2.5, 2.78], ROUTE_SIGN, 0.014);
    } else {
        shell.on_end(m, is_lead, [-0.95, 0.95], [1.45, 2.32], TRAM_GLASS, 0.012);
    }
    shell.on_end(m, is_lead, [-1.1, 1.1], [0.36, 0.5], DARK_TRIM, 0.02);
    shell.on_end(m, !is_lead, [-0.95, 0.95], [1.42, 2.36], TRAM_GLASS, 0.012);
    if is_lead {
        add_tram_face(m, &shell);
        add_pantograph(m, is_low);
    } else {
        add_gangway(m, &shell);
    }
    add_bogies(m, is_low);
    model.mesh
}

fn add_tram_windows(m: &mut Model, shell: &BoxShell) {
    for side in SIDES {
        for i in 0..8 {
            let mut front = 5.62 - f64::from(i) * 1.5;
            let mut rear = front - 1.36;
            if side < 0.0 {
                // окна уступают место дверям
                for door_z in TRAM_DOOR_Z {
                    let door_rear = door_z - TRAM_DOOR_WIDTH / 2.0 - 0.06;
                    let door_front = door_z + TRAM_DOOR_WIDTH / 2.0 + 0.06;
                    if front > door_rear && rear < door_front {
                        if front > door_front {
                            rear = max(rear, door_front);
                        } else if rear < door_rear {
                            front = min(front, door_rear);
                        } else {
                            front = rear;
                        }
                    }
                }
            }
            if front - rear < 0.25 {
                continue;
            }
            let pane = [shell.side_at(front - 0.05), shell.side_at(rear + 0.05)];
            shell.on_side(m, side, [shell.side_at(front), shell.side_at(rear)], [1.33, 2.5], WINDOW_RUBBER, 0.007);
            shell.on_side(m, side, pane, [1.38, 2.45], TRAM_GLASS, 0.011);
            if !shell.is_low {
                shell.on_side(m, side, pane, [2.05, 2.075], UNDERBODY, 0.016);
            }
        }
    }
}

fn add_tram_doors(m: &mut Model, is_low: bool) {
    const FRAME: Color = [0.16, 0.155, 0.14, 0.5];
    const WIDTH: f64 = TRAM_DOOR_WIDTH;
    for door_z in TRAM_DOOR_Z {
        let mut add = |x: f64, y: f64, height: f64, offset: f64, depth: f64, color: Color| {
            m.block([x, y, door_z + offset], [0.02, height, depth], color);
        };
        add(-1.268, 0.36, 2.14, 0.0, WIDTH, FRAME);
        add(-1.27, 0.48, 0.3, 0.0, WIDTH, [0.07, 0.07, 0.075, 0.5]);
        if !is_low {
            add(-1.27, 1.22, 0.86, 0.0, WIDTH - 0.12, [0.3, 0.4, 0.5, 0.5]);
            add(-1.272, 1.22, 0.86, 0.14, 0.05, FRAME);
            add(-1.272, 0.72, 0.62, 0.3, 0.42, [0.03, 0.09, 0.24, 0.5]);
            add(-1.274, 1.33, 0.03, 0.3, 0.42, HANDLE_ORANGE);
            add(-1.272, 0.36, 0.12, 0.0, WIDTH, [0.3, 0.29, 0.26, 0.5]);
            add(-1.275, 0.9, 1.1, -0.42, 0.04, HANDLE_ORANGE);
        }
        add(-1.272, 2.3, 0.08, 0.0, WIDTH - 0.3, [1.0, 0.86, 0.62, 0.7]);
        m.block([-1.3, 2.5, door_z], [0.09, 0.07, WIDTH * 2.0 + 0.1], UNDERBODY);
    }
}

fn add_tram_face(m: &mut Model, shell: &BoxShell) {
    for side in SIDES {
        let lamp = shell.point(side * 0.78, 0.88);
        let segments = if shell.is_low { 6 } else { 16 };
        for (radius, finish, inflate) in [(0.17, Finish::Plain(CHROME), 0.02), (0.14, Finish::picture(0.93, 0.97), 0.03)] {
            let rim: Vec<u32> = (0..segments)
                .map(|i| {
                    let angle = (f64::from(i) / f64::from(segments)) * 2.0 * PI;
                    let place = [lamp[0] + cos(angle) * radius, 0.88 + sin(angle) * radius, lamp[2] + inflate + 0.02];
                    m.vertex(place, [0.0, 0.0, 1.0], finish.at(0.5 + 0.5 * cos(angle), 0.5 + 0.5 * sin(angle)))
                })
                .collect();
            m.fan(&rim);
        }
        if !shell.is_low {
            m.block([side * 1.38, 1.8, 6.35], [0.07, 0.46, 0.13], UNDERBODY);
            m.block([side * 1.3, 2.1, 6.25], [0.18, 0.04, 0.08], UNDERBODY);
        }
    }
}

fn add_pantograph(m: &mut Model, is_low: bool) {
    m.block([0.0, 3.2, 0.1], [1.3, 0.14, 2.1], DARK_TRIM);
    if !is_low {
        m.block([0.0, 3.2, 3.2], [1.5, 0.22, 1.6], ROOF_GRAY);
        m.block([0.0, 3.2, -3.6], [1.5, 0.2, 2.2], ROOF_GRAY);
    }
    let mut add_rod = |from: Point, to: Point| {
        const R: f64 = 0.028;
        let ring = |[x, y, z]: Point| [[x - R, y, z - R], [x + R, y, z - R], [x + R, y, z + R], [x - R, y, z + R]];
        m.rod([ring(from), ring(to)], UNDERBODY, false);
    };
    for x in [0.55, -0.55] {
        let elbow = [x * 0.92, 4.5, 0.75];
        add_rod([x, 3.34, -0.8], elbow);
        add_rod(elbow, [x * 0.8, 5.6, -0.2]);
    }
    if !is_low {
        for [y, z, width] in [[4.5, 0.75, 1.05], [3.4, -0.8, 1.2], [5.05, 0.28, 0.95]] {
            m.block([0.0, y, z], [width, 0.05, 0.05], UNDERBODY);
        }
    }
    m.block([0.0, 5.6, -0.28], [1.7, 0.05, 0.06], DARK_TRIM);
    m.block([0.0, 5.6, -0.12], [1.7, 0.05, 0.06], DARK_TRIM);
}

/// Гармошка между вагонами и задние фонари.
fn add_gangway(m: &mut Model, shell: &BoxShell) {
    m.block([0.0, 0.45, 6.95], [1.8, 2.5, 1.0], UNDERBODY);
    if !shell.is_low {
        for i in 0..7 {
            m.block([0.0, 0.4, 6.53 + f64::from(i) * 0.14], [2.0, 2.6, 0.06], [0.085, 0.085, 0.09, 0.5]);
        }
    }
    for side in SIDES {
        shell.tail_lamp(m, side, [1.05, 0.82], [0.72, 1.1]);
    }
    m.block([0.0, 3.2, -1.0], [1.5, 0.2, 3.0], ROOF_GRAY);
}

fn add_bogies(m: &mut Model, is_low: bool) {
    for bogie_z in [4.0, -4.0] {
        m.block([0.0, 0.1, bogie_z], [2.2, 0.3, 2.5], UNDERBODY);
        if is_low {
            continue;
        }
        for offset in [0.95, -0.95] {
            for side in SIDES {
                let rim: Vec<u32> = (0..14)
                    .map(|i| {
                        let angle = (f64::from(i) / 14.0) * 2.0 * PI;
                        let place = [side * 1.12, 0.34 + sin(angle) * 0.33, bogie_z + offset + cos(angle) * 0.33];
                        m.vertex(place, [side, 0.0, 0.0], [0.16, 0.155, 0.15, 0.5])
                    })
                    .collect();
                m.fan(&rim);
            }
        }
    }
    if !is_low {
        for side in SIDES {
            for z in [1.2, -1.4] {
                m.block([side * 1.1, 0.16, z], [0.2, 0.26, 1.3], DARK_TRIM);
            }
        }
    }
}

/// Штанга троллейбуса длиной и высотой в метр: шейдер тянет её до провода.
pub fn build_trolley_pole(is_low: bool) -> PropMesh {
    let mut model = Model::default();
    let half = if is_low { 0.045 } else { 0.026 };
    let ring = |half: f64, [low, high]: [f64; 2], z: f64| [[-half, low, z], [half, low, z], [half, high, z], [-half, high, z]];
    model.rod([ring(half, [-0.006, 0.006], 0.0), ring(half * 0.7, [0.996, 1.004], 1.0)], UNDERBODY, false);
    if !is_low {
        model.block([0.0, 0.99, 0.99], [0.07, 0.02, 0.03], CHROME);
    }
    model.mesh
}

/// Створка двери вагона.
pub fn build_tram_door_leaf() -> PropMesh {
    const DARK: Color = [0.05, 0.05, 0.055, 0.5];
    const LEAF: f64 = TRAM_DOOR_WIDTH / 2.0 - 0.01;
    let mut m = Model::default();
    m.block([0.0, 0.36, 0.0], [0.05, 0.92, LEAF], TRAM_RED);
    m.block([0.0, 2.3, 0.0], [0.05, 0.2, LEAF], TRAM_CREAM);
    for side in [-1.0, 1.0] {
        m.block([0.0, 1.28, side * (LEAF / 2.0 - 0.045)], [0.05, 1.02, 0.09], TRAM_CREAM);
    }
    m.block([0.0, 1.28, 0.0], [0.06, 0.04, LEAF], DARK);
    m.block([-0.04, 1.05, 0.2], [0.03, 0.5, 0.03], DARK);
    m.mesh
}

const CAR_LENGTH: f64 = 13.0;
const FLOOR_Y: f64 = 0.42;
const SILL_Y: f64 = 1.28;
const WINDOW_TOP_Y: f64 = 2.46;
const PANEL: Color = [0.6, 0.57, 0.47, 0.55];
const LOWER_PANEL: Color = [0.36, 0.035, 0.03, 0.55];
const CEILING: Color = [0.36, 0.355, 0.33, 0.55];
const HANDRAIL: Color = [0.75, 0.42, 0.03, 0.55];
const SALON_DARK: Color = [0.05, 0.05, 0.055, 0.55];

/// Салон трамвая с пассажирами: его видно, когда игрок едет внутри.
pub fn build_tram_salon() -> PropMesh {
    let mut model = Model::default();
    let m = &mut model;
    m.block([0.0, 0.34, 0.0], [2.44, 0.08, CAR_LENGTH - 0.1], [0.1, 0.095, 0.09, 0.55]);
    m.block([0.0, 2.92, 0.0], [2.4, 0.06, CAR_LENGTH - 0.1], CEILING);
    for door_z in TRAM_DOOR_Z {
        for edge in [-1.0, 1.0] {
            let z = door_z + edge * (TRAM_DOOR_WIDTH / 2.0 + 0.03);
            m.block([-1.2, FLOOR_Y, z], [0.1, WINDOW_TOP_Y - FLOOR_Y, 0.06], PANEL);
        }
    }
    for side in SIDES {
        add_salon_side(m, side);
    }
    for end in SIDES {
        let z = end * (CAR_LENGTH / 2.0 - 0.03);
        m.block([0.0, 0.32, z], [2.44, SILL_Y - 0.42, 0.07], LOWER_PANEL);
        m.block([0.0, WINDOW_TOP_Y, z], [2.44, 0.5, 0.07], PANEL);
        for side in SIDES {
            m.block([side * 1.14, SILL_Y - 0.12, z], [0.16, WINDOW_TOP_Y - SILL_Y + 0.14, 0.08], PANEL);
        }
    }
    add_driver_desk(m);
    add_salon_passengers(m);
    model.mesh
}

/// Панель вдоль салона, справа прерывается у дверей.
fn add_salon_panel(m: &mut Model, side: f64, [x, y]: [f64; 2], [width, height]: [f64; 2], length: f64, color: Color) {
    if side > 0.0 {
        m.block([side * x, y, 0.0], [width, height, length], color);
        return;
    }
    let mut start = -length / 2.0;
    for door_z in [TRAM_DOOR_Z[0], TRAM_DOOR_Z[1], 99.0] {
        let end = min(length / 2.0, door_z - TRAM_DOOR_WIDTH / 2.0);
        m.block([side * x, y, (start + end) / 2.0], [width, height, end - start], color);
        start = door_z + TRAM_DOOR_WIDTH / 2.0;
    }
}

fn add_salon_side(m: &mut Model, side: f64) {
    const SEAT: Color = [0.05, 0.13, 0.26, 0.55];
    let is_in_doorway = |z: f64| side < 0.0 && TRAM_DOOR_Z.iter().any(|door_z| (z - door_z).abs() < TRAM_DOOR_WIDTH / 2.0 + 0.02);
    add_salon_panel(m, side, [1.21, 0.32], [0.06, SILL_Y - 0.32], CAR_LENGTH, LOWER_PANEL);
    add_salon_panel(m, side, [1.17, FLOOR_Y], [0.03, SILL_Y - FLOOR_Y], CAR_LENGTH - 0.1, PANEL);
    m.block([side * 1.21, WINDOW_TOP_Y, 0.0], [0.07, 0.5, CAR_LENGTH], PANEL);
    m.block([side * 1.13, 2.62, 0.0], [0.14, 0.3, CAR_LENGTH - 0.4], CEILING);
    add_salon_panel(m, side, [1.17, SILL_Y], [0.1, 0.045], CAR_LENGTH - 0.1, SALON_DARK);
    for pillar in 0..=8 {
        let z = -CAR_LENGTH / 2.0 + 0.06 + ((CAR_LENGTH - 0.12) * f64::from(pillar)) / 8.0;
        if !is_in_doorway(z) {
            let depth = if pillar == 0 || pillar == 8 { 0.14 } else { 0.1 };
            m.block([side * 1.2, SILL_Y, z], [0.08, WINDOW_TOP_Y - SILL_Y, depth], PANEL);
        }
    }
    add_salon_panel(m, side, [1.21, 2.16], [0.03, 0.03], CAR_LENGTH - 0.12, SALON_DARK);
    m.block([side * 0.42, 2.88, -0.6], [0.12, 0.05, 9.6], [1.0, 0.9, 0.72, 0.7]);
    m.block([side * 0.66, 2.52, -1.1], [0.032, 0.032, 9.2], HANDRAIL);
    for pole in 0..5 {
        let z = -5.4 + f64::from(pole) * 2.1;
        if !is_in_doorway(z) {
            m.block([side * 0.62, FLOOR_Y, z], [0.032, 2.48, 0.032], HANDRAIL);
        }
    }
    for seat in 0..9 {
        let z = -5.4 + f64::from(seat) * 1.04;
        if side < 0.0 && (seat == 2 || seat == 7) {
            continue;
        }
        m.block([side * 0.86, FLOOR_Y + 0.4, z], [0.5, 0.08, 0.46], SEAT);
        m.tapered_block([side * 0.86, FLOOR_Y + 0.44, z - 0.24], [0.48, 0.56, 0.07], SEAT, [1.0, 0.9]);
        m.block([side * 0.98, FLOOR_Y, z], [0.1, 0.4, 0.3], SALON_DARK);
        m.block([side * 0.86, FLOOR_Y + 0.98, z - 0.24], [0.42, 0.035, 0.05], HANDRAIL);
    }
}

fn add_driver_desk(m: &mut Model) {
    m.block([0.0, FLOOR_Y, 6.02], [2.2, 0.62, 0.62], SALON_DARK);
    m.block([0.0, FLOOR_Y + 0.62, 6.08], [2.1, 0.05, 0.5], [0.09, 0.095, 0.1, 0.55]);
    m.block([-0.35, FLOOR_Y + 0.66, 6.02], [0.5, 0.03, 0.24], [0.02, 0.03, 0.035, 0.6]);
    for (x, width, color) in [(-0.45, 0.2, [0.1, 0.5, 0.32, 0.7]), (-0.24, 0.1, [0.85, 0.8, 0.6, 0.7])] {
        for line in 0..3 {
            let line = f64::from(line);
            m.block([x, FLOOR_Y + 0.69, 5.95 + line * 0.06], [width - line * 0.03, 0.006, 0.02], color);
        }
    }
    for button in 0..5 {
        let color = match button {
            1 => [0.7, 0.08, 0.05, 0.6],
            3 => [0.9, 0.5, 0.15, 0.7],
            _ => [0.3, 0.32, 0.34, 0.6],
        };
        m.block([0.02 + f64::from(button) * 0.09, FLOOR_Y + 0.665, 5.93], [0.045, 0.03, 0.045], color);
    }
    m.cylinder([0.2, FLOOR_Y + 0.665, 6.12], &[[0.075, 0.0], [0.075, 0.02], [0.06, 0.025]], [0.7, 0.7, 0.66, 0.6], 12);
    let lever = [[0.03, 0.0], [0.03, 0.16], [0.055, 0.17], [0.05, 0.24], [0.01, 0.25]];
    m.cylinder([0.55, FLOOR_Y + 0.64, 5.95], &lever, SALON_DARK, 8);
    m.block([-0.62, 0.9, 6.44], [0.03, 0.5, 0.02], SALON_DARK);
}

fn add_salon_passengers(m: &mut Model) {
    const DARK_HAIR: Color = [0.16, 0.09, 0.04, 0.55];
    for (side, z, clothes) in [
        (1.0, -4.36, [0.12, 0.1, 0.2, 0.55]),
        (1.0, -3.32, [0.3, 0.06, 0.06, 0.55]),
        (-1.0, -0.2, [0.08, 0.12, 0.1, 0.55]),
        (1.0, -1.24, [0.35, 0.3, 0.2, 0.55]),
        (-1.0, 0.84, [0.05, 0.06, 0.08, 0.55]),
    ] {
        let x = side * 0.86;
        let torso = [[0.17, 0.0], [0.2, 0.2], [0.22, 0.42], [0.13, 0.56], [0.05, 0.6], [0.05, 0.66]];
        m.stretched_cylinder([x, FLOOR_Y + 0.48, z - 0.03], &torso, clothes, 9, 0.72);
        let hair = [[0.02, 0.0], [0.085, 0.05], [0.105, 0.14], [0.09, 0.23], [0.02, 0.28]];
        m.cylinder([x, FLOOR_Y + 1.12, z - 0.01], &hair, DARK_HAIR, 9);
        let head = [[0.01, 0.0], [0.07, 0.04], [0.085, 0.12], [0.05, 0.2]];
        m.cylinder([x, FLOOR_Y + 1.13, z + 0.035], &head, [0.5, 0.31, 0.22, 0.55], 8);
        for leg in [-0.09, 0.09] {
            m.block([x + leg, FLOOR_Y + 0.42, z + 0.2], [0.14, 0.13, 0.46], SALON_DARK);
        }
    }
}

/// Чайка с распахнутыми крыльями.
pub fn build_gull() -> PropMesh {
    const WING: Color = [0.42, 0.44, 0.46, 0.0];
    const TIP: Color = [0.05, 0.05, 0.06, 0.0];
    let mut m = Model::default();
    m.stretched_cylinder([0.0, -0.06, 0.0], &[[0.02, 0.0], [0.075, 0.05], [0.05, 0.12]], [0.78, 0.78, 0.76, 0.0], 6, 3.2);
    for side in SIDES {
        let wing = [[0.0, 0.03, 0.12], [0.0, 0.03, -0.14], [side * 0.42, 0.14, -0.1], [side * 0.42, 0.14, 0.14]];
        let [root_front, root_rear, rear, front] = wing.map(|place| m.vertex(place, [0.0, 1.0, 0.0], WING));
        let tip = m.vertex([side * 0.82, 0.02, -0.16], [0.0, 1.0, 0.0], TIP);
        m.mesh.add_quad([root_front, root_rear, rear, front]);
        m.mesh.indices.extend([front, rear, tip]);
    }
    m.mesh
}
