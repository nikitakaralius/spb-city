use std::f64::consts::PI;

use shared::geometry::Rgb;

use super::{Front, elevation};
use crate::facades::catalog::{FacadeHouse, WestStyle};
use crate::facades::pen::{Emit, Pen, arc_from_left, arc_from_right, around, shade, steps};

const GLASS: Rgb = [50.0, 62.0, 73.0];
const WOOD: Rgb = [92.0, 68.0, 53.0];
const IRON: Rgb = [84.0, 83.0, 77.0];
const BAY_DEPTH: f64 = 0.8;

/// Дома западных линий: школа, университет, дома Франка, Коллана, Демидова и Борхова.
pub(super) fn paint(front: &Front<'_>, style: WestStyle, emit: Emit<'_>) -> f64 {
    if style == WestStyle::Kamskaya {
        return elevation::paint(front, emit);
    }
    let (shadow, light) = (shade(front.house.trim, 0.57), shade(front.house.trim, 1.08));
    let (x, y) = (front.axes(), front.floors());
    let mut house = WestHouse {
        pen: Pen::new(emit, |low, high| high - low > 0.025, light, shadow),
        house: front.house,
        style,
        width: front.width,
        height: front.height,
        passage: front.passage.map(|center| Passage { center, radius: f64::min(1.75, center - 0.22).min(front.width - center - 0.22) }),
        depths: vec![vec![0.0; x.len()]; y.len() - 1],
        x,
        y,
        dark: shade(front.house.base, 0.74),
        light,
    };
    house.add_ground_floor();
    house.add_passage();
    house.add_courses();
    house.add_bays();
    house.add_windows();
    house.add_attics();
    let rise = match style {
        WestStyle::School => 2.45,
        WestStyle::Frank => 1.32,
        WestStyle::Demidov => 1.59,
        _ => 0.1,
    };
    front.height + rise
}

#[derive(Clone, Copy)]
struct Passage {
    center: f64,
    radius: f64,
}

struct WestHouse<'a> {
    pen: Pen<'a>,
    house: &'a FacadeHouse,
    style: WestStyle,
    width: f64,
    height: f64,
    passage: Option<Passage>,
    x: Vec<f64>,
    y: Vec<f64>,
    /// Вынос эркера по этажам и осям.
    depths: Vec<Vec<f64>>,
    dark: Rgb,
    light: Rgb,
}

impl WestHouse<'_> {
    fn is(&self, style: WestStyle) -> bool {
        self.style == style
    }

    fn has_round_arch(&self) -> bool {
        matches!(self.style, WestStyle::School | WestStyle::Demidov)
    }

    fn pitch(&self, i: usize) -> f64 {
        let x = &self.x;
        let before = if i > 0 { x[i] - x[i - 1] } else { x[i] * 2.0 };
        let after = if i + 1 < x.len() { x[i + 1] - x[i] } else { (self.width - x[i]) * 2.0 };
        before.min(after)
    }

    fn add_band(&mut self, heights: [f64; 2], z: f64, color: Rgb, detail: u8) {
        let gap = self.passage.map(|passage| around(passage.center, passage.radius));
        self.pen.rect_around(gap, [0.0, self.width], heights, z, color, detail);
    }

    /// Закрашенная дуга, при двух сторонах фронтон.
    fn add_fan(&mut self, center: [f64; 2], radii: [f64; 2], z: f64, color: Rgb, detail: u8, sides: u32) {
        let arc = |k: u32| arc_from_left(center, radii, z, PI * f64::from(k) / f64::from(sides));
        for k in 0..sides {
            self.pen.face(&[[center[0], center[1], z], arc(k + 1), arc(k)], color, detail);
        }
    }

    fn add_ground_floor(&mut self) {
        let FacadeHouse { wall, base, .. } = *self.house;
        let first = self.y[1];
        self.add_band([0.0, first], 0.0, base, 2);
        if self.is(WestStyle::Kollan) {
            self.add_band([0.0, 1.8], 0.075, [131.0, 131.0, 127.0], 1);
        } else {
            self.add_band([0.0, 0.61], 0.075, self.dark, 1);
        }
        self.pen.rect([0.0, self.width], [first, self.height], 0.0, wall, 2);
    }

    fn add_passage(&mut self) {
        const BACK: f64 = -0.54;
        const SIDES: u32 = 8;
        let Some(Passage { center, radius }) = self.passage else { return };
        let [left, right] = around(center, radius);
        let FacadeHouse { base, trim, .. } = *self.house;
        let first = self.y[1];
        let apex = f64::min(3.95, first - 0.12);
        let spring = apex - if self.has_round_arch() { 0.92 } else { 0.0 };
        let reveal = if self.is(WestStyle::Borhov) { [235.0, 224.0, 210.0] } else { self.dark };
        self.pen.rect([left, right], [apex, first], 0.0, base, 2);
        self.pen.side(left, [0.0, spring], [0.16, BACK], reveal, 1);
        self.pen.side(right, [0.0, spring], [BACK, 0.16], reveal, 1);
        if self.has_round_arch() {
            let arc = |k: u32| arc_from_left([center, spring], [radius, 0.92], 0.0, PI * f64::from(k) / f64::from(SIDES));
            for k in 0..SIDES {
                let (a, b) = (arc(k), arc(k + 1));
                let mut points = vec![a, b];
                if k != 3 {
                    points.push([b[0], apex, 0.0]);
                }
                if k != 4 {
                    points.push([a[0], apex, 0.0]);
                }
                self.pen.face(&points, base, 2);
                self.pen.face(&[[a[0], a[1], BACK], [b[0], b[1], BACK], b, a], reveal, 1);
            }
        } else {
            self.pen.underside([left, right], apex, [BACK, 0.0], reveal, 1);
            self.pen.rect([left - 0.14, right + 0.14], [apex, apex + 0.16], 0.17, trim, 1);
        }
        self.pen.rect([left - 0.16, left], [0.0, spring], 0.16, trim, 1);
        self.pen.rect([right, right + 0.16], [0.0, spring], 0.16, trim, 1);
    }

    fn add_courses(&mut self) {
        let FacadeHouse { wall, trim, is_inset, .. } = *self.house;
        let (width, height) = (self.width, self.height);
        let whole = [0.0, width];
        let shadow = shade(trim, 0.57);
        if self.is(WestStyle::Frank) || self.has_round_arch() {
            for y in steps(0.8, self.y[1] - 0.14, 0.42) {
                self.add_band([y, y + 0.055], 0.085, self.dark, 0);
            }
            if self.is(WestStyle::Frank) {
                for y in steps(self.y[1] + 0.3, self.y[2] - 0.25, 0.42) {
                    self.pen.rect(whole, [y, y + 0.06], 0.08, shade(wall, 0.8), 0);
                }
            }
        }
        for j in 1..self.y.len() - 1 {
            let has_course = match self.style {
                WestStyle::University => true,
                WestStyle::Frank => j <= 2,
                WestStyle::Demidov | WestStyle::School => j == 1 || j == 4,
                _ => j == 1,
            };
            if has_course {
                let y = self.y[j];
                self.pen.rect(whole, [y - 0.18, y], 0.1, shadow, 1);
                self.pen.rect(whole, [y, y + 0.15], 0.18, trim, 1);
            }
        }
        match self.style {
            WestStyle::BorhovCorner => self.pen.rect(whole, [height - 0.93, height - 0.29], 0.12, [81.0, 125.0, 105.0], 2),
            WestStyle::Demidov => self.pen.rect(whole, [self.y[4], height - 0.64], 0.067, [128.0, 62.0, 69.0], 2),
            WestStyle::University => {
                let low = 0.835 * self.y[1];
                self.pen.sill(around(self.x[1], 1.21), [low, low + 0.14], [0.0, 1.08], IRON, 1);
                for x in steps(0.3, width - 0.2, 0.52) {
                    self.pen.rect(around(x, 0.08), [height - 0.54, height - 0.29], 0.27, self.light, 0);
                }
            }
            _ => {}
        }
        self.pen.sill(whole, [height - 0.3, height], [0.0, if is_inset { 0.26 } else { 0.41 }], trim, 1);
        self.pen.rect(whole, [height, height + 0.1], if is_inset { 0.29 } else { 0.44 }, IRON, 1);
        if self.is(WestStyle::School) {
            for (from, to) in [(4, 4), (8, 10), (14, 14)] {
                for x in [self.x[from] - 1.4, self.x[to] + 1.4] {
                    self.pen.rect(around(x, 0.2), [self.y[2], self.y[4] - 0.14], 0.19, trim, 1);
                    self.pen.sill(around(x, 0.29), [self.y[4] - 0.42, self.y[4] - 0.2], [0.0, 0.28], self.light, 0);
                }
            }
        }
    }

    /// Эркер на осях от и до, с этажа по этаж.
    fn add_bay(&mut self, [first, last]: [usize; 2], [from, to]: [usize; 2], is_round: bool) {
        let trim = self.house.trim;
        let left = f64::max(0.0, self.x[first] - self.pitch(first) * 0.5);
        let right = self.width.min(self.x[last] + self.pitch(last) * 0.5);
        let (low, high) = (self.y[from], self.y[to]);
        let side = ((right - left) * 0.21).min(0.66);
        self.pen.rect([left + side, right - side], [low, high], BAY_DEPTH, trim, 2);
        for (sign, edge) in [(-1.0, left), (1.0, right)] {
            let mut profile = vec![[edge, 0.0], [edge - sign * side, BAY_DEPTH]];
            if is_round {
                profile.insert(1, [edge - sign * side * 0.32, BAY_DEPTH * 0.56]);
            }
            for pair in profile.windows(2) {
                let ([u, z], [v, q]) = (pair[0], pair[1]);
                let mut face = [[u, low, z], [v, low, q], [v, high, q], [u, high, z]];
                if sign > 0.0 {
                    face.reverse();
                }
                self.pen.face(&face, shade(trim, 0.86), 2);
            }
        }
        for floor in &mut self.depths[from..to] {
            floor[first..=last].fill(BAY_DEPTH);
        }
        self.pen.sill([left, right], [low - 0.19, low + 0.04], [0.0, BAY_DEPTH + 0.12], trim, 1);
        self.pen.sill([left, right], [high - 0.18, high], [0.0, BAY_DEPTH + 0.12], IRON, 1);
    }

    fn add_bays(&mut self) {
        let last = self.x.len() - 1;
        match self.style {
            WestStyle::Frank => {
                self.add_bay([0, 0], [2, 5], false);
                self.add_bay([last, last], [2, 5], false);
            }
            WestStyle::Kollan => {
                self.add_bay([2, 2], [2, 4], true);
                self.add_bay([12, 12], [2, 4], true);
                self.add_bay([6, 8], [1, 3], false);
            }
            WestStyle::Demidov => {
                let FacadeHouse { wall, trim, .. } = *self.house;
                let height = self.height;
                self.add_bay([2, 2], [1, 6], true);
                self.add_bay([9, 9], [2, 5], false);
                let (along, floor) = (around(self.x[9], 1.4), self.y[5]);
                self.pen.sill(along, [floor - 0.08, floor + 0.05], [0.0, 1.0], trim, 1);
                self.pen.rect(along, [floor, floor + 0.91], 1.0, trim, 1);
                for i in [2, 9] {
                    let x = self.x[i];
                    self.pen.rect(around(x, 1.5), [height, height + 1.54], 0.41, wall, 2);
                    self.pen.rect(around(x, 0.86), [height + 0.14, height + 1.27], 0.53, GLASS, 2);
                    self.pen.sill(around(x, 1.58), [height + 1.39, height + 1.59], [0.0, 0.66], trim, 1);
                }
            }
            _ => {}
        }
    }

    fn add_windows(&mut self) {
        let (base, trim, levels) = (self.house.base, self.house.trim, self.y.len() - 1);
        for j in 0..levels {
            for i in 0..self.x.len() {
                let (x, z, pitch) = (self.x[i], self.depths[j][i], self.pitch(i));
                let is_door = j == 0 && self.house.doors.contains(&i);
                let widest = match () {
                    () if z > 0.0 => 0.65,
                    () if self.is(WestStyle::BorhovCorner) && j == 0 => 1.12,
                    () => 0.79,
                };
                let radius = (pitch * 0.27).min(widest);
                if j == 0 && self.passage.is_some_and(|gate| (x - gate.center).abs() < gate.radius + radius + 0.2) {
                    continue;
                }
                let (floor, step) = (self.y[j], self.y[j + 1] - self.y[j]);
                let has_arch = self.is(WestStyle::School) && (j == 0 || ((i == 4 || i == 14) && j == 1));
                let low = if is_door { 0.1 } else { floor + step * if j > 0 { 0.215 } else { 0.245 } };
                let high = floor + step * if j == levels - 1 { 0.755 } else { 0.79 } - if has_arch { 0.37 } else { 0.0 };
                let [a, b] = around(x, radius);
                let frame = if matches!(self.style, WestStyle::Borhov | WestStyle::Frank) { WOOD } else { trim };
                let pane = if is_door { WOOD } else { GLASS };
                self.pen.rect([a - 0.105, b + 0.105], [if is_door { 0.0 } else { low - 0.09 }, high + 0.11], z + 0.11, frame, 1);
                self.pen.rect([a, b], [low, high], z + 0.17, pane, 2);
                if has_arch {
                    self.add_fan([x, high], [radius + 0.1, 0.56], z + 0.14, frame, 1, 6);
                    self.add_fan([x, high], [radius, 0.44], z + 0.2, pane, 1, 6);
                }
                if self.is(WestStyle::Kollan) && j == 0 && !is_door {
                    self.add_fan([x, high], [radius, 0.36], z + 0.22, GLASS, 1, 2);
                }
                let bar = high - (high - low) * 0.29;
                if !is_door {
                    self.pen.rect([a, b], [bar, high - 0.08], z + 0.21, shade(GLASS, 1.32), 0);
                    self.pen.rect([a - 0.14, b + 0.14], [low - 0.135, low], z + 0.27, self.light, 0);
                }
                self.pen.rect(around(x, 0.042), [low, high], z + 0.28, frame, 0);
                self.pen.rect([a, b], [bar, bar + 0.079], z + 0.29, frame, 0);
                if self.is(WestStyle::Frank) && j == 2 {
                    self.pen.rect([a - 0.15, b + 0.15], [high + 0.11, high + 0.24], z + 0.32, self.light, 0);
                }
                if self.is(WestStyle::Borhov) && j == 2 && i + 1 < self.x.len() {
                    self.pen.rect([x + pitch * 0.46, x + pitch * 0.54], [floor, self.y[j + 1]], 0.1, base, 1);
                }
            }
        }
    }

    fn add_attics(&mut self) {
        let FacadeHouse { wall, trim, .. } = *self.house;
        let (width, height) = (self.width, self.height);
        if self.is(WestStyle::Frank) {
            for (x, widest) in [(self.x[0], 1.3), (width / 2.0, 4.3), (self.x[self.x.len() - 1], 1.3)] {
                let along = around(x, f64::min(widest, x).min(width - x));
                self.pen.rect(along, [height, height + 1.23], 0.26, wall, 2);
                self.pen.sill(along, [height + 1.12, height + 1.32], [0.0, 0.46], trim, 1);
            }
        }
        if self.is(WestStyle::School) {
            for i in [4, 9, 14] {
                let x = self.x[i];
                let [radius, rise] = if i == 9 { [5.1, 2.45] } else { [2.55, 1.75] };
                self.add_fan([x, height], [radius, rise], 0.29, trim, 2, 2);
                self.add_fan([x, height + 0.06], [radius * 0.86, rise * 0.82], 0.36, wall, 1, 2);
                if i == 9 {
                    self.add_fan([x, height + 0.12], [0.87, 0.8], 0.47, GLASS, 1, 6);
                } else {
                    let point = |k: f64| arc_from_right([x, height + 0.59], [0.35, 0.35], 0.46, k * PI / 4.0);
                    for k in (1..7).map(f64::from) {
                        self.pen.face(&[point(0.0), point(k), point(k + 1.0)], GLASS, 1);
                    }
                }
            }
        }
    }
}
