use std::f64::consts::PI;

use shared::geometry::Rgb;

use super::Front;
use crate::facades::catalog::{Crown, FacadeHouse, Pattern, PortalShape, Surface};
use crate::facades::pen::{Emit, Pen, arc_from_left, arc_from_right, around, lerp_axes, shade, steps};

const IRON: Rgb = [53.0, 53.0, 52.0];
const WOOD: Rgb = [91.0, 61.0, 49.0];

/// Доходный дом: ворота, тяги, эркеры, балконы и навершие.
pub(super) fn paint(front: &Front<'_>, emit: Emit<'_>) -> f64 {
    let house = front.house;
    let (dark, light) = (shade(house.trim, 0.54), shade(house.trim, 1.08));
    let mut elevation = Elevation {
        pen: Pen::new(emit, |low, high| high - low >= 0.05, light, dark),
        house,
        width: front.width,
        height: front.height,
        x: front.axes(),
        y: front.floors(),
        gate: Gate::new(front),
        dark,
        light,
    };
    elevation.add_ground_floor();
    elevation.add_courses();
    elevation.add_bays();
    elevation.add_windows();
    elevation.add_arcade();
    elevation.add_balconies();
    elevation.add_ornament();
    elevation.add_crown();
    let rise = match house.crown {
        Some(Crown::Gable) => 4.1,
        Some(_) => 2.6,
        None => 0.2,
    };
    front.height + rise
}

/// Ворота или проезд.
struct Gate {
    center: f64,
    radius: f64,
    left: f64,
    right: f64,
    /// Верх проёма и где начинается дуга.
    apex: f64,
    rise: f64,
    spring: f64,
}

impl Gate {
    fn new(front: &Front<'_>) -> Self {
        let portal = front.house.portal;
        let center = front.passage.unwrap_or_else(|| lerp_axes(&front.axes(), portal.axis));
        let widest: f64 = if portal.is_gate() { 1.52 } else { 1.75 };
        let radius = widest.min(center - 0.22).min(front.width - center - 0.22);
        let apex = f64::min(3.95, front.floors()[1] - 0.12);
        let rise = match portal.shape {
            PortalShape::Flat => 0.0,
            PortalShape::Segment => 0.51,
            _ => 1.03,
        };
        Self { center, radius, left: center - radius, right: center + radius, apex, rise, spring: apex - rise }
    }
}

#[derive(Clone, Copy)]
struct Window {
    x: f64,
    bottom: f64,
    width: f64,
    height: f64,
    z: f64,
    is_door: bool,
    has_arch: bool,
    frame: Rgb,
    floor: usize,
}

struct Elevation<'a> {
    pen: Pen<'a>,
    house: &'a FacadeHouse,
    width: f64,
    height: f64,
    x: Vec<f64>,
    y: Vec<f64>,
    gate: Gate,
    dark: Rgb,
    light: Rgb,
}

impl Elevation<'_> {
    fn has(&self, pattern: Pattern) -> bool {
        self.house.pattern == pattern
    }

    fn is_brick(&self) -> bool {
        self.house.surface == Surface::Brick
    }

    fn levels(&self) -> usize {
        self.y.len() - 1
    }

    fn axis(&self, axis: f64) -> f64 {
        lerp_axes(&self.x, axis)
    }

    /// Расстояние до соседней оси или до края, удвоенное.
    fn pitch(&self, i: usize) -> f64 {
        let x = &self.x;
        let before = if i > 0 { x[i] - x[i - 1] } else { 2.0 * x[i] };
        let after = if i + 1 < x.len() { x[i + 1] - x[i] } else { 2.0 * (self.width - x[i]) };
        before.min(after)
    }

    fn bay_depth(&self, axis: f64, floor: usize) -> f64 {
        let from = if self.has(Pattern::Dolgopolov) { 2 } else { 1 };
        let is_bay = self.house.bay_axes.iter().any(|&bay| bay as f64 == axis);
        let is_above = floor == self.levels() - 1 && self.has(Pattern::Trambitsky);
        if is_bay && floor >= from && !is_above { 0.82 } else { 0.0 }
    }

    fn add_peak(&mut self, [x, y]: [f64; 2], radius: f64, rise: f64, z: f64, color: Rgb, detail: u8) {
        self.pen.face(&[[x - radius, y, z], [x + radius, y, z], [x, y + rise, z]], color, detail);
    }

    /// Дуга-наличник.
    fn add_bow(&mut self, center: [f64; 2], [radius, rise]: [f64; 2], z: f64, color: Rgb, detail: u8) {
        let arc = |i: f64, inset: f64| arc_from_left(center, [radius - inset, rise - inset], z, i * PI / 10.0);
        for i in (0..10).map(f64::from) {
            self.pen.face(&[arc(i, 0.14), arc(i + 1.0, 0.14), arc(i + 1.0, 0.0), arc(i, 0.0)], color, detail);
        }
    }

    /// Закрашенная дуга.
    fn add_solid_bow(&mut self, center: [f64; 2], radii: [f64; 2], z: f64, color: Rgb, detail: u8) {
        let arc = |i: f64| arc_from_left(center, radii, z, i * PI / 10.0);
        for i in (0..10).map(f64::from) {
            self.pen.face(&[[center[0], center[1], z], arc(i + 1.0), arc(i)], color, detail);
        }
    }

    fn add_roundel(&mut self, center: [f64; 2], radius: f64, z: f64) {
        let point = |i: f64| arc_from_right(center, [radius, radius], z, i * PI / 4.0);
        for i in (1..7).map(f64::from) {
            self.pen.face(&[point(0.0), point(i), point(i + 1.0)], self.house.trim, 0);
        }
        let [x, y] = center;
        self.pen.rect(around(x, radius * 0.43), around(y, radius * 0.43), z + 0.09, self.dark, 0);
    }

    fn add_ground_band(&mut self, heights: [f64; 2], z: f64, color: Rgb, detail: u8) {
        let gap = [self.gate.left, self.gate.right];
        self.pen.rect_around(Some(gap), [0.0, self.width], heights, z, color, detail);
    }

    fn add_ground_floor(&mut self) {
        let FacadeHouse { wall, base, trim, portal, .. } = *self.house;
        let Gate { center, radius, left, right, apex, rise, spring } = self.gate;
        let first = self.y[1];
        self.pen.rect([0.0, self.width], [first, self.height], 0.0, wall, 2);
        self.add_ground_band([0.0, first], 0.0, base, 2);
        self.pen.rect([left, right], [apex, first], 0.0, base, 2);
        if rise > 0.0 {
            let arch = |i: i32| arc_from_left([center, spring], [radius, rise], 0.0, f64::from(i) * PI / 10.0);
            for i in 0..10 {
                let (a, b) = (arch(i), arch(i + 1));
                let mut points = vec![a, b];
                if i != 4 {
                    points.push([b[0], apex, 0.0]);
                }
                if i != 5 {
                    points.push([a[0], apex, 0.0]);
                }
                self.pen.face(&points, base, 1);
                self.pen.face(&[[a[0], a[1], -0.55], [b[0], b[1], -0.55], b, a], self.dark, 1);
            }
            self.add_bow([center, spring], [radius + 0.16, rise + 0.16], 0.17, trim, 1);
        } else {
            self.pen.rect([left - 0.15, right + 0.15], [apex, apex + 0.16], 0.18, trim, 1);
        }
        for (x, jamb, depths) in [(left, [left - 0.2, left], [0.18, -0.55]), (right, [right, right + 0.2], [-0.55, 0.18])] {
            self.pen.rect(jamb, [0.0, spring], 0.18, trim, 1);
            self.pen.side(x, [0.0, spring], depths, self.dark, 1);
        }
        if portal.is_gate() {
            self.pen.rect([left, right], [0.0, apex], -0.3, [44.0, 47.0, 45.0], 2);
            for x in steps(left + 0.15, right, 0.21) {
                self.pen.rect([x, x + 0.07], [0.0, spring], -0.12, shade(trim, 0.62), 0);
            }
            self.pen.rect([left, right], [2.1, 2.2], -0.12, IRON, 0);
        }
    }

    fn add_courses(&mut self) {
        let FacadeHouse { wall, base, trim, surface, .. } = *self.house;
        let (width, height, first) = (self.width, self.height, self.y[1]);
        let whole = [0.0, width];
        self.add_ground_band([0.0, 0.64], 0.09, shade(base, 0.71), 1);
        if surface == Surface::Rusticated || self.has(Pattern::Knoll) {
            for y in steps(0.8, first - 0.25, 0.42) {
                self.add_ground_band([y, y + 0.065], 0.09, shade(base, 0.78), 0);
            }
            for y in steps(first + 0.3, height - 0.4, 0.46) {
                self.pen.rect(whole, [y, y + 0.06], 0.08, shade(wall, 0.89), 0);
            }
        }
        for j in 1..self.levels() {
            if self.is_brick() && j > 1 && j != self.levels() - 1 && !self.has(Pattern::Gedike) {
                continue;
            }
            let y = self.y[j];
            self.pen.rect(whole, [y - 0.21, y], 0.1, self.dark, 1);
            self.pen.rect(whole, [y, y + if j == 1 { 0.2 } else { 0.1 }], 0.18, trim, 1);
        }
        self.pen.shelf(whole, [height - 0.36, height], [0.0, 0.47], trim, 1);
        self.pen.rect(whole, [height - 0.55, height - 0.37], 0.15, self.dark, 1);
        self.pen.rect(whole, [height, height + 0.13], 0.45, [83.0, 83.0, 78.0], 1);
        for x in steps(0.34, width - 0.18, if self.is_brick() { 0.65 } else { 0.91 }) {
            self.pen.rect(around(x, 0.09), [height - 0.57, height - 0.28], 0.29, self.light, 0);
        }
    }

    fn add_bays(&mut self) {
        let trim = self.house.trim;
        for &i in &self.house.bay_axes {
            let x = self.x[i];
            let radius = (self.pitch(i) * 0.56).min(x - 0.06).min(self.width - x - 0.06);
            let low = self.y[if self.has(Pattern::Dolgopolov) { 2 } else { 1 }];
            let high = if self.has(Pattern::Trambitsky) { self.y[self.levels() - 1] } else { self.height };
            let inset = radius * 0.65;
            self.pen.rect(around(x, inset), [low, high], 0.82, trim, 1);
            for side in [-1.0, 1.0] {
                let (near, far) = (x + side * inset, x + side * radius);
                let mut face = [[near, low, 0.82], [far, low, 0.0], [far, high, 0.0], [near, high, 0.82]];
                if side < 0.0 {
                    face.reverse();
                }
                self.pen.face(&face, shade(trim, 0.88), 1);
            }
            self.pen.shelf(around(x, radius), [low - 0.19, low + 0.08], [0.0, 0.99], self.dark, 1);
            self.pen.shelf(around(x, radius), [high - 0.21, high], [0.0, 0.99], trim, 1);
        }
    }

    fn add_window(&mut self, window: Window) {
        let Window { x, bottom, width, height, z, is_door, has_arch, frame, floor } = window;
        let (a, b, top) = (x - width / 2.0, x + width / 2.0, bottom + height);
        let floor = floor as f64;
        let glass = if is_door { WOOD } else { [46.0 + floor * 4.0, 55.0 + floor * 6.0, 63.0 + floor * 7.0] };
        let bar_color = if is_door { self.dark } else { frame };
        let sill = if is_door { 0.0 } else { 0.1 };
        self.pen.rect([a - 0.13, b + 0.13], [bottom - sill, top + 0.12], z + 0.08, frame, 1);
        self.pen.rect([a, b], [bottom, top], z + 0.16, glass, 2);
        let share = match self.house.pattern {
            Pattern::Dolgopolov => 0.22,
            _ if is_door => 0.23,
            _ => 0.32,
        };
        let cross = top - height * share;
        if !is_door {
            self.pen.rect([a, b], [cross, top - 0.16], z + 0.24, shade(glass, 1.31), 0);
        }
        self.pen.rect([a, b], [top - 0.16, top], z + 0.24, shade(glass, 0.63), 0);
        self.pen.rect(around(x, 0.045), [bottom, top - 0.16], z + 0.33, bar_color, 0);
        self.pen.rect([a, b], [cross, cross + 0.09], z + 0.33, bar_color, 0);
        if !is_door {
            self.pen.rect([a - 0.2, b + 0.2], [bottom - 0.13, bottom], z + 0.34, self.light, 0);
        }
        if self.is_brick() || matches!(self.house.pattern, Pattern::Radus | Pattern::Krakau) {
            self.pen.side(a, [bottom, top], [0.35 + z, 0.08 + z], self.dark, 0);
            self.pen.side(b, [bottom, top], [0.08 + z, 0.35 + z], self.dark, 0);
            self.pen.rect([a - 0.13, a], [bottom, top], z + 0.35, frame, 0);
            self.pen.rect([b, b + 0.13], [bottom, top], z + 0.35, frame, 0);
        }
        if has_arch {
            self.add_solid_bow([x, top], [width / 2.0 + 0.18, 0.58], z + 0.26, self.light, 1);
            self.add_solid_bow([x, top], [width / 2.0, 0.45], z + 0.37, glass, 1);
        }
    }

    fn has_arcade(&self) -> bool {
        matches!(self.house.pattern, Pattern::Vrevsky | Pattern::Geschwend)
    }

    fn add_windows(&mut self) {
        let house = self.house;
        let (trim, pattern, levels) = (house.trim, house.pattern, self.levels());
        for j in 0..levels {
            let dy = self.y[j + 1] - self.y[j];
            for i in 0..self.x.len() {
                let (x, z, pitch) = (self.x[i], self.bay_depth(i as f64, j), self.pitch(i));
                let is_gate = || (self.gate.center - x).abs() < self.gate.radius + f64::min(0.78, pitch * 0.285) + 0.14;
                if j == 0 && (self.has_arcade() || is_gate()) {
                    continue;
                }
                let is_door = j == 0 && house.doors.contains(&i);
                let has_balcony = house.balconies.iter().any(|balcony| balcony.axis == i as f64 && balcony.floor == j);
                let is_double = j > 0 && house.double_axes.contains(&i);
                let is_wide = z > 0.0 || house.wide_axes.contains(&i);
                let has_arch = pattern == Pattern::Voevodsky && j == 1;
                let bottom = match () {
                    () if is_door => 0.12,
                    () if has_balcony => self.y[j] + 0.14,
                    () => self.y[j] + dy * if j > 0 { 0.21 } else { 0.24 },
                };
                let top = self.y[j] + dy * if j == levels - 1 { 0.78 } else { 0.8 } - if has_arch { 0.32 } else { 0.0 };
                let width = (pitch * if z > 0.0 { 0.56 } else { 0.57 }).min(if is_wide { 2.16 } else { 1.55 });
                let frame = match pattern {
                    Pattern::Semenov | Pattern::Trambitsky => shade(trim, 0.48),
                    Pattern::Dolgopolov => shade(trim, 0.64),
                    _ => trim,
                };
                if pattern == Pattern::Dolgopolov && j >= 2 && z == 0.0 {
                    self.pen.rect(around(x, width * 0.62), [self.y[j], self.y[j + 1] - 0.12], 0.06, trim, 1);
                    self.pen.rect(around(x, width * 0.6), [self.y[j] + 0.1, self.y[j] + 0.26], 0.17, self.dark, 0);
                }
                if pattern == Pattern::Radus && j >= 2 && j < levels - 1 {
                    self.add_bow([x, top + 0.06], [pitch * 0.39, 0.69], z + 0.38, self.dark, 0);
                }
                let window = Window { x, bottom, width, height: top - bottom, z, is_door, has_arch, frame, floor: j };
                if is_double {
                    for side in [-1.0, 1.0] {
                        self.add_window(Window { x: x + pitch * 0.19 * side, width: pitch * 0.29, is_door: false, ..window });
                    }
                } else {
                    self.add_window(window);
                }
                if j > 0 && z == 0.0 {
                    self.add_window_trim([i, j], x, [self.y[j], top], width, is_double);
                }
            }
        }
    }

    /// Сандрики и розетки над окном.
    fn add_window_trim(&mut self, [i, j]: [usize; 2], x: f64, [floor, top]: [f64; 2], width: f64, is_double: bool) {
        let (light, dark) = (self.light, self.dark);
        match self.house.pattern {
            pattern
                if (pattern == Pattern::Knoll && j == 2 && i == 3)
                    || (pattern == Pattern::Gedike && j == 2 && is_double)
                    || (pattern == Pattern::Orphanage && (9..=11).contains(&i)) =>
            {
                self.add_peak([x, top + 0.1], if is_double { 1.55 } else { width * 0.71 }, 0.46, 0.39, light, 1);
            }
            pattern
                if (pattern == Pattern::Krakau && j == 2 && (2..=4).contains(&i)) || (pattern == Pattern::Semenov && j == 1 && i == 6) =>
            {
                self.add_bow([x, top + 0.05], [width * 0.77, 0.66], 0.42, dark, 0);
            }
            pattern if (!self.is_brick() && j == 1) || (pattern == Pattern::Gedike && j == 2) => {
                self.pen.rect(around(x, width * 0.66), [top + 0.09, top + 0.22], 0.36, light, 0);
            }
            _ => {}
        }
        if self.has(Pattern::Zadler) && j == 1 {
            self.add_roundel([x, floor + 0.49], 0.18, 0.28);
        }
        if self.has(Pattern::Dolgopolov) && j == 3 {
            self.add_roundel([x, floor + 0.23], 0.22, 0.33);
        }
    }

    /// Аркада первого этажа: у неё свой шаг окон.
    fn add_arcade(&mut self) {
        if !self.has_arcade() {
            return;
        }
        let counts = if self.has(Pattern::Vrevsky) { [4.0, 4.0] } else { [3.0, 2.0] };
        let (first, trim) = (self.y[1], self.house.trim);
        for (from, to, count) in [(0.0, self.gate.left, counts[0]), (self.gate.right, self.width, counts[1])] {
            let step = (to - from) / count;
            for i in (0..count as u32).map(f64::from) {
                let window = Window {
                    x: from + step * (i + 0.5),
                    bottom: 0.39,
                    width: step * 0.72,
                    height: first - 1.59,
                    z: 0.08,
                    is_door: false,
                    has_arch: true,
                    frame: trim,
                    floor: 0,
                };
                self.add_window(window);
            }
        }
    }

    fn add_balconies(&mut self) {
        for balcony in &self.house.balconies {
            let (x, y) = (self.axis(balcony.axis), self.y[balcony.floor] + 0.08);
            let depth = self.bay_depth(balcony.axis, balcony.floor) + 1.08;
            let radius = (1.34 * balcony.scale).min(x - 0.08).min(self.width - x - 0.08);
            let along = around(x, radius);
            self.pen.shelf(along, [y - 0.17, y], [0.0, depth], self.house.trim, 1);
            self.pen.rect(along, [y + 0.87, y + 0.98], depth, IRON, 1);
            self.pen.rect(along, [y + 0.19, y + 0.27], depth, IRON, 0);
            for side in [-1.0, 1.0] {
                let end = x + side * radius;
                let mut face = [[end, y + 0.87, depth], [end, y + 0.87, 0.0], [end, y + 0.98, 0.0], [end, y + 0.98, depth]];
                if side < 0.0 {
                    face.reverse();
                }
                self.pen.face(&face, IRON, 0);
            }
            for u in steps(x - radius + 0.06, x + radius, 0.24) {
                self.pen.rect([u, u + 0.075], [y, y + 0.9], depth, IRON, 0);
            }
        }
    }

    /// Пилястры, картуши и розетки отдельных домов.
    fn add_ornament(&mut self) {
        let (trim, dark, height) = (self.house.trim, self.dark, self.height);
        match self.house.pattern {
            Pattern::Knoll => {
                for i in [2, 3] {
                    self.add_roundel([(self.x[i] + self.x[i + 1]) / 2.0, (self.y[3] + height) / 2.0], 0.39, 0.2);
                }
                for side in [-1.0, 1.0] {
                    let x = self.x[3] + side * 1.72;
                    self.pen.rect(around(x, 0.17), [self.y[1], self.y[2]], 0.24, dark, 1);
                    self.pen.rect(around(x, 0.29), [self.y[2] - 0.43, self.y[2]], 0.44, trim, 0);
                }
            }
            Pattern::Vrevsky => {
                for axis in [4.5, 8.5] {
                    self.pen.rect(around(self.axis(axis), 0.12), [self.y[1], height], 0.28, trim, 1);
                }
                for i in 5..=8 {
                    let x = self.x[i];
                    self.add_peak([x, height - 0.87], 0.88, 0.48, 0.34, self.light, 1);
                    self.pen.rect(around(x, 0.72), [self.y[1] + 0.28, self.y[1] + 0.68], 0.22, dark, 0);
                }
                for axis in [2.5, 11.5] {
                    for j in [2, 3] {
                        self.add_roundel([self.axis(axis), self.y[j] + 0.46], 0.36, 0.22);
                    }
                }
            }
            Pattern::Gedike | Pattern::Krakau => {
                let inset = if self.has(Pattern::Krakau) { 0.27 } else { 0.22 };
                for share in [0.025, inset, 1.0 - inset, 0.975] {
                    let x = share * self.width;
                    self.pen.rect(around(x, 0.24), [self.y[1], height - 0.32], 0.18, trim, 1);
                    for y in steps(self.y[1], height - 0.6, 0.58) {
                        self.pen.rect(around(x, 0.25), [y, y + 0.08], 0.25, dark, 0);
                    }
                }
            }
            _ => {}
        }
    }

    fn add_crown(&mut self) {
        let Some(crown) = self.house.crown else { return };
        let FacadeHouse { wall, trim, .. } = *self.house;
        let (width, height, dark) = (self.width, self.height, self.dark);
        match crown {
            Crown::Bow => {
                self.add_bow([self.gate.center, self.y[1] + 0.25], [1.91, 2.24], 0.49, trim, 1);
                for axis in [2.5, 3.5] {
                    let x = self.axis(axis);
                    self.pen.rect(around(x, 0.29), [self.y[2] + 0.32, height - 0.69], 0.19, trim, 1);
                    self.add_roundel([x, self.y[2] + 2.0], 0.25, 0.3);
                }
                self.add_solid_bow([width * 0.5, height], [width * 0.25, 2.44], 0.15, trim, 2);
                self.add_bow([width * 0.5, height], [width * 0.25, 2.44], 0.29, dark, 1);
                self.pen.rect(around(width * 0.5, 0.7), [height + 0.46, height + 1.35], 0.27, IRON, 1);
            }
            Crown::Attic => {
                for i in [0, 6, 12] {
                    let x = self.x[i];
                    let radius = f64::min(if i == 6 { 2.25 } else { 1.53 }, x).min(width - x);
                    self.pen.rect(around(x, radius), [height, height + 1.5], 0.52, wall, 2);
                    self.add_peak([x, height + 1.5], radius, 0.55, 0.52, wall, 2);
                    for k in [-1.0, 0.0, 1.0] {
                        self.pen.rect(around(x + k * 0.55, 0.18), [height + 0.24, height + 1.05], 0.64, dark, 1);
                    }
                }
            }
            Crown::Pediment | Crown::Paired | Crown::Gable => {
                let is_gable = crown == Crown::Gable;
                let axes = match crown {
                    Crown::Paired => vec![0, self.x.len() - 1],
                    Crown::Gable => vec![3],
                    _ => vec![10],
                };
                for i in axes {
                    let x = self.x[i];
                    let radius = f64::min(if is_gable { 2.7 } else { 4.7 }, x).min(width - x);
                    let rise = if is_gable { 4.05 } else { radius * 0.49 };
                    let z = if crown == Crown::Paired { 1.0 } else { 0.5 };
                    self.add_peak([x, height], radius, rise, z, trim, 2);
                    self.add_peak([x, height + 0.09], radius * 0.79, rise * 0.76, z + 0.11, wall, 1);
                    if is_gable {
                        for side in [-1.0, 0.0, 1.0] {
                            let y = height + if side == 0.0 { 1.6 } else { 1.0 };
                            self.add_roundel([x + side * 0.55, y], 0.48, 0.76);
                        }
                    }
                    if crown == Crown::Pediment {
                        self.pen.rect(around(x, 0.27), [height + 0.34, height + 0.96], 0.71, dark, 0);
                    }
                }
            }
        }
    }
}
