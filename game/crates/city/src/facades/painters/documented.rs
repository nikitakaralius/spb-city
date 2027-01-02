use std::f64::consts::PI;

use shared::geometry::Rgb;
use shared::js::{cos, round, sin};

use super::Front;
use crate::facades::catalog::{FacadeHouse, Pattern};
use crate::facades::pen::{Emit, Pen, Point, arc_from_left, arc_from_right, around, shade, steps};

const METAL: Rgb = [75.0, 80.0, 81.0];
const IRON: Rgb = [55.0, 52.0, 48.0];
const WOOD: Rgb = [96.0, 65.0, 49.0];
const GLASS: Rgb = [55.0, 71.0, 79.0];
const BRICK: Rgb = [158.0, 93.0, 67.0];
const TILE: Rgb = [113.0, 141.0, 137.0];

/// Дома, описанные в актах об охране: у каждого свой рисунок.
pub(super) fn paint(front: &Front<'_>, emit: Emit<'_>) -> f64 {
    let house = front.house;
    let (x, y) = (front.axes(), front.floors());
    let is_corner = house.pattern == Pattern::Corner;
    let cutoff = if is_corner { y[2] } else { y[1] };
    let (radius, apex) = if is_corner { (1.26, cutoff - 0.59) } else { (1.86, 3.98) };
    let rise = if is_corner { radius } else { 0.98 };
    let dark = shade(house.base, 0.72);
    let mut documented = Documented {
        pen: Pen::new(emit, |low, high| high > low + 0.003, house.trim, dark),
        house,
        width: front.width,
        height: front.height,
        gate: Gate { center: front.passage, radius, cutoff, apex, rise, spring: apex - rise },
        x,
        y,
        bays: Vec::new(),
        dark,
        stone: shade(house.trim, 0.86),
    };
    documented.add_walls();
    documented.add_passage();
    documented.add_courses();
    documented.add_mill_piers();
    documented.add_bays();
    documented.add_windows();
    documented.add_wall_panels();
    documented.add_balconies();
    documented.add_crown()
}

#[derive(Clone, Copy)]
struct Gate {
    center: Option<f64>,
    radius: f64,
    /// До какой высоты стена с проездом.
    cutoff: f64,
    apex: f64,
    rise: f64,
    spring: f64,
}

/// Выступ: с оси по ось, с этажа до этажа, вынос и края без скосов.
#[derive(Clone, Copy)]
struct Bay {
    axes: [usize; 2],
    floors: [usize; 2],
    z: f64,
    left: f64,
    right: f64,
}

#[derive(Clone, Copy)]
struct Pane {
    x: f64,
    radius: f64,
    low: f64,
    high: f64,
    z: f64,
    arch: f64,
    is_door: bool,
    has_six_lights: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BalconyStyle {
    Bars,
    Rings,
    Stone,
}

struct Documented<'a> {
    pen: Pen<'a>,
    house: &'a FacadeHouse,
    width: f64,
    height: f64,
    gate: Gate,
    x: Vec<f64>,
    y: Vec<f64>,
    bays: Vec<Bay>,
    dark: Rgb,
    stone: Rgb,
}

impl Documented<'_> {
    fn is(&self, pattern: Pattern) -> bool {
        self.house.pattern == pattern
    }

    fn is_mill(&self) -> bool {
        matches!(self.house.pattern, Pattern::Corner | Pattern::Factory)
    }

    fn last(&self) -> usize {
        self.x.len() - 1
    }

    fn between(&self, a: usize, b: usize) -> f64 {
        (self.x[a] + self.x[b]) * 0.5
    }

    fn add_band(&mut self, heights: [f64; 2], z: f64, color: Rgb, detail: u8) {
        let Gate { center, radius, apex, .. } = self.gate;
        let gap = center.filter(|_| heights[0] < apex + 0.16).map(|center| around(center, radius));
        self.pen.rect_around(gap, [0.0, self.width], heights, z, color, detail);
    }

    /// Закрашенная дуга из пар треугольников.
    fn add_bow(&mut self, center: [f64; 2], [radius, rise]: [f64; 2], z: f64, color: Rgb, detail: u8) {
        let sides = if rise < 0.5 { 4 } else { 6 };
        let point = |i: u32| arc_from_right(center, [radius, rise], z, f64::from(i) * PI / f64::from(sides));
        self.add_cap(sides, point, color, detail);
    }

    fn add_circle(&mut self, center: [f64; 2], radius: f64, z: f64, color: Rgb, detail: u8) {
        let point = |i: u32| arc_from_right(center, [radius, radius], z, f64::from(i) * PI * 2.0 / 12.0);
        self.add_cap(11, point, color, detail);
    }

    fn add_cap(&mut self, count: u32, point: impl Fn(u32) -> Point, color: Rgb, detail: u8) {
        for i in (1..count).step_by(2) {
            let mut face = vec![point(0), point(i), point(i + 1)];
            if i + 2 <= count {
                face.push(point(i + 2));
            }
            self.pen.face(&face, color, detail);
        }
    }

    fn add_peak(&mut self, [x, y]: [f64; 2], radius: f64, rise: f64, z: f64, color: Rgb, detail: u8) {
        self.pen.face(&[[x - radius, y, z], [x + radius, y, z], [x, y + rise, z]], color, detail);
    }

    /// Торец навершия до плоскости крыши, чтобы сбоку не было пустоты.
    fn add_return(&mut self, [x, y]: [f64; 2], [u, t]: [f64; 2], z: f64, color: Rgb) {
        self.pen.face(&[[x, y, z], [u, t, z], [u, t, -0.42], [x, y, -0.42]], color, 1);
    }

    fn add_arch_return(&mut self, center: [f64; 2], radii: [f64; 2], z: f64, color: Rgb) {
        let edge = |i: i32| {
            let [x, y, _] = arc_from_left(center, radii, z, f64::from(i) * PI / 6.0);
            [x, y]
        };
        for i in 0..6 {
            self.add_return(edge(i), edge(i + 1), z, color);
        }
    }

    fn add_attic(&mut self, [left, right]: [f64; 2], top: f64, z: f64, color: Rgb) {
        let height = self.height;
        self.pen.rect([left, right], [height, top], z, color, 2);
        self.add_return([left, height], [left, top], z, color);
        self.add_return([left, top], [right, top], z, color);
        self.add_return([right, top], [right, height], z, color);
    }

    fn add_walls(&mut self) {
        let FacadeHouse { wall, base, .. } = *self.house;
        let (whole, height, cutoff, first) = ([0.0, self.width], self.height, self.gate.cutoff, self.y[1]);
        self.add_band([0.0, first], 0.0, base, 2);
        if self.is(Pattern::Corner) {
            self.add_band([first, cutoff], 0.0, wall, 2);
        }
        if self.is(Pattern::Shirvindt) {
            let (low, high) = (self.y[4], self.y[5]);
            self.pen.rect(whole, [cutoff, low], 0.0, wall, 2);
            self.pen.rect(whole, [low, high], 0.0, TILE, 2);
            self.pen.rect(whole, [high, height], 0.0, wall, 2);
        } else {
            self.pen.rect(whole, [cutoff, height], 0.0, wall, 2);
        }
        self.add_band([0.02, 0.49], 0.06, self.dark, 1);
    }

    /// Хорды описаны вокруг арки, проезд остаётся свободным и после округления вершин.
    fn add_passage(&mut self) {
        const SIDES: u32 = 8;
        let Gate { center: Some(center), radius, cutoff, rise, spring, .. } = self.gate else { return };
        let FacadeHouse { wall, base, trim, .. } = *self.house;
        let step = PI / f64::from(SIDES);
        let scale = 1.0 / cos(step / 2.0);
        let arc = |i: u32, border: f64, z: f64| -> Point {
            let turn = (f64::from(i) - 0.5) * step;
            [center - (radius + border) * cos(turn) * scale, spring + (rise + border) * sin(turn) * scale, z]
        };
        let sill = arc(1, 0.0, 0.0)[1];
        for i in 1..SIDES {
            let (a, b) = (arc(i, 0.0, 0.0), arc(i + 1, 0.0, 0.0));
            let color = if self.is(Pattern::Corner) { wall } else { base };
            self.pen.face(&[a, b, [b[0], cutoff, 0.0], [a[0], cutoff, 0.0]], color, 2);
            self.pen.face(&[arc(i, 0.0, 0.2), arc(i + 1, 0.0, 0.2), arc(i + 1, 0.16, 0.2), arc(i, 0.16, 0.2)], trim, 1);
            let vault = [arc(i, 0.0, -0.52), arc(i + 1, 0.0, -0.52), arc(i + 1, 0.0, 0.2), arc(i, 0.0, 0.2)];
            self.pen.face(&vault, self.dark, 1);
        }
        let [left, right] = around(center, radius);
        let is_petrov = self.is(Pattern::Petrov);
        for (x, jamb, depths, side) in [(left, [left - 0.16, left], [0.2, -0.52], -1.0), (right, [right, right + 0.16], [-0.52, 0.2], 1.0)]
        {
            self.pen.side(x, [0.0, sill], depths, self.dark, 1);
            self.pen.rect(jamb, [0.0, sill], 0.2, trim, 1);
            if is_petrov {
                let u = x + side * 0.27;
                self.pen.slab(around(u, 0.09), [0.15, 4.07], [0.0, 0.59], IRON, 1);
                for y in [0.04, 0.32, 3.69, 3.94] {
                    self.pen.rect(around(u, 0.16), [y, y + 0.14], 0.68, IRON, 0);
                }
            }
        }
        if is_petrov {
            self.pen.slab([left - 0.49, right + 0.49], [4.07, 4.25], [0.0, 0.68], IRON, 1);
        }
    }

    fn add_courses(&mut self) {
        let FacadeHouse { wall, base, trim, .. } = *self.house;
        let (whole, height, is_mill) = ([0.0, self.width], self.height, self.is_mill());
        for j in 0..self.y.len() - 1 {
            let y = self.y[j];
            let is_grooved = (self.is(Pattern::Petrov) && j < 4)
                || (is_mill && j == 1)
                || match self.house.pattern {
                    Pattern::Voronin => j == 1,
                    Pattern::Eremeev | Pattern::Shirvindt => false,
                    _ => j == 0,
                };
            if is_grooved {
                for v in steps(y + 0.61, self.y[j + 1] - 0.28, 0.42) {
                    self.add_band([v, v + 0.058], 0.065, shade(if j > 0 { wall } else { base }, 0.81), 0);
                }
            }
            if j > 0 && (!is_mill || j == 2 || j == 4) {
                let [under, over] = if is_mill { [0.15, 0.23] } else { [0.085, 0.16] };
                self.add_band([y - 0.16, y - 0.08], under, self.dark, 1);
                self.add_band([y - 0.08, y + 0.075], over, trim, 1);
            }
        }
        self.pen.slab(whole, [height - 0.22, height], [0.0, 0.45], trim, 1);
        self.pen.rect(whole, [height - 0.38, height - 0.23], 0.16, self.dark, 1);
        if self.is(Pattern::Shirvindt) {
            for y in steps(self.y[4] + 0.28, self.y[5] - 0.24, 0.28) {
                self.pen.rect(whole, [y, y + 0.055], 0.065, shade(TILE, 0.84), 0);
            }
        }
    }

    /// Кирпичные простенки ткацкой фабрики.
    fn add_mill_piers(&mut self) {
        if !self.is_mill() {
            return;
        }
        let is_factory = self.is(Pattern::Factory);
        let (low, height) = (self.y[2], self.height);
        for i in 1..self.x.len() {
            let (x, radius) = (self.between(i - 1, i), (self.x[i] - self.x[i - 1]) * 0.155);
            let z = if is_factory && (i == 5 || i == 6) { 0.39 } else { 0.07 };
            self.pen.rect(around(x, radius), [low + 0.08, height - 0.44], z, BRICK, 1);
            if is_factory && [1, 4, 7, 10].contains(&i) {
                self.pen.slab(around(x, 0.26), [low + 0.1, height - 0.4], [0.0, 0.55], self.stone, 1);
            }
        }
        if is_factory {
            return;
        }
        for i in (0..16).map(f64::from) {
            const Z: f64 = 0.32;
            let (x, b, d) = (i * self.width / 16.0, self.y[4] - 0.31, self.width / 32.0);
            let up = [[x, b, Z], [x + d, b + 0.11, Z], [x + d, b + 0.19, Z], [x, b + 0.08, Z]];
            let down = [[x + d, b + 0.11, Z], [x + 2.0 * d, b, Z], [x + 2.0 * d, b + 0.08, Z], [x + d, b + 0.19, Z]];
            self.pen.face(&up, self.house.trim, 1);
            self.pen.face(&down, self.house.trim, 1);
        }
    }

    fn add_bay(&mut self, axes: [usize; 2], floors: [usize; 2], z: f64, splay: f64) {
        let FacadeHouse { wall, trim, .. } = *self.house;
        let left = if axes[0] > 0 { self.between(axes[0] - 1, axes[0]) + 0.06 } else { 0.13 };
        let right = if axes[1] < self.last() { self.between(axes[1], axes[1] + 1) - 0.06 } else { self.width - 0.13 };
        let (low, high) = (self.y[floors[0]] + 0.01, self.y[floors[1]] - 0.18);
        let outline = [[left, 0.01], [left + splay, z], [right - splay, z], [right, 0.01]];
        for i in 1..outline.len() {
            let ([x, near], [u, far]) = (outline[i - 1], outline[i]);
            let color = if i == 2 { wall } else { shade(wall, 0.89) };
            self.pen.face(&[[x, low, near], [u, low, far], [u, high, far], [x, high, near]], color, 2);
        }
        let mut bottom = outline.map(|[x, depth]| [x, low, depth]);
        bottom.reverse();
        self.pen.face(&bottom, self.dark, 2);
        self.pen.face(&outline.map(|[x, depth]| [x, high, depth]), trim, 2);
        let (left, right) = (left + splay, right - splay);
        for j in floors[0] + 1..floors[1] {
            let depth = z + if self.is_mill() { 0.15 } else { 0.075 };
            self.pen.rect([left, right], [self.y[j] - 0.1, self.y[j] + 0.06], depth, trim, 1);
        }
        if !self.is_mill() {
            for x in [left + 0.13, right - 0.13] {
                let (bottom, front) = (low - 0.42, z - 0.08);
                let bracket = [[x - 0.09, bottom, 0.08], [x + 0.09, bottom, 0.08], [x + 0.09, low, front], [x - 0.09, low, front]];
                self.pen.face(&bracket, self.stone, 1);
            }
        }
        self.bays.push(Bay { axes, floors, z, left, right });
    }

    fn add_bays(&mut self) {
        match self.house.pattern {
            Pattern::Petrov => {
                self.add_bay([0, 1], [1, 3], 0.78, 0.1);
                self.add_bay([13, 14], [1, 3], 0.78, 0.1);
            }
            Pattern::Shirvindt => {
                self.add_bay([1, 1], [3, 5], 0.9, 0.29);
                self.add_bay([5, 6], [2, 3], 0.94, 0.46);
                self.add_bay([9, 9], [3, 5], 0.9, 0.29);
            }
            Pattern::Mansion => self.add_bay([0, 1], [1, 2], 0.81, 0.82),
            Pattern::Factory => {
                self.add_bay([0, 0], [1, 6], 0.32, 0.11);
                self.add_bay([4, 6], [1, 6], 0.32, 0.11);
                self.add_bay([10, 10], [1, 6], 0.32, 0.11);
            }
            _ => {}
        }
    }

    fn add_pane(&mut self, pane: Pane) {
        let Pane { x, radius, low, high, z, arch, is_door, has_six_lights } = pane;
        let trim = self.house.trim;
        let (cap, color) = (high - arch, if is_door { WOOD } else { GLASS });
        let has_wooden_frame = self.is_mill() || matches!(self.house.pattern, Pattern::Baryshev | Pattern::Voronin);
        let frame = if has_wooden_frame { WOOD } else { self.stone };
        let along = around(x, radius);
        let top = cap + if arch > 0.0 { 0.0 } else { 0.1 };
        self.pen.rect([x - radius - 0.116, x + radius + 0.116], [low - 0.09, top], z + 0.14, trim, 1);
        self.pen.rect(along, [low, cap], z + 0.21, color, 2);
        if arch > 0.0 {
            self.add_bow([x, cap], [radius + 0.116, arch + 0.12], z + 0.14, trim, 1);
            self.add_bow([x, cap], [radius, arch], z + 0.21, color, 2);
        }
        let bar = if arch > 0.0 { cap - 0.09 } else { cap - (cap - low) * 0.34 };
        self.pen.rect(along, [bar, bar + 0.078], z + 0.29, frame, 0);
        if has_six_lights {
            for side in [-1.0, 1.0] {
                self.pen.rect(around(x + side * radius / 3.0, 0.037), [low, cap], z + 0.29, frame, 0);
            }
        } else {
            self.pen.rect(around(x, 0.037), [low, bar], z + 0.29, frame, 0);
        }
        let is_reichel = self.is(Pattern::Reichel);
        if !is_door {
            let sill = [x - radius - 0.14, x + radius + 0.14];
            self.pen.rect(sill, [low - 0.135, low - 0.03], z + 0.31, trim, if is_reichel { 1 } else { 0 });
        } else if !is_reichel {
            self.pen.rect([x + 0.14, x + 0.23], [low + 0.8, low + 1.09], z + 0.31, [175.0, 139.0, 92.0], 0);
        }
    }

    /// Дверь на балкон.
    fn has_exit(&self, i: usize, j: usize) -> bool {
        match self.house.pattern {
            Pattern::Baryshev => j == 2 && i == 3,
            Pattern::Petrov => (j == 2 && i == 7) || (j == 3 && (i == 1 || i == 13)),
            Pattern::Shirvindt => (j == 5 && (i == 1 || i == 9)) || (j == 3 && i == 5),
            Pattern::Press => j == 1 && i == 12,
            _ => false,
        }
    }

    fn has_arch(&self, i: usize, j: usize) -> bool {
        match self.house.pattern {
            Pattern::Petrov => j == 0 && (i == 0 || i == self.last()),
            Pattern::Baryshev => j == 1 && i == 3,
            Pattern::Eremeev => j == 2,
            Pattern::Press => j == 0 && !(10..=14).contains(&i),
            Pattern::Mansion => j == 1 && (4..=6).contains(&i),
            _ => false,
        }
    }

    fn add_windows(&mut self) {
        for j in 0..self.y.len() - 1 {
            for i in 0..self.x.len() {
                self.add_window(i, j);
            }
        }
    }

    fn add_window(&mut self, i: usize, j: usize) {
        let bay =
            self.bays.iter().copied().find(|bay| (bay.floors[0]..bay.floors[1]).contains(&j) && (bay.axes[0]..=bay.axes[1]).contains(&i));
        let z = bay.map_or(0.0, |bay| bay.z);
        let is_center = self.is(Pattern::Shirvindt) && i == 5 && j == 2;
        if self.is(Pattern::Shirvindt) && i == 6 && j == 2 {
            return;
        }
        let x = if is_center { self.between(5, 6) } else { self.x[i] };
        let clearance = match self.gate.center {
            Some(center) if self.y[j] < self.gate.cutoff => {
                (x - center).abs() - self.gate.radius - if self.is(Pattern::Petrov) { 0.46 } else { 0.2 }
            }
            _ => f64::INFINITY,
        };
        let before = if i > 0 { (x - self.x[i - 1]) * 0.5 } else { x };
        let after = if i < self.last() { (self.x[i + 1] - x) * 0.5 } else { self.width - x };
        let half = before.min(after);
        let space = bay.map_or(f64::INFINITY, |bay| (x - bay.left).min(bay.right - x) - 0.12);
        let is_factory = self.is(Pattern::Factory);
        let widest = match () {
            () if is_center => 0.9,
            () if is_factory => half * 0.67,
            () => half * 0.56,
        };
        let radius = clearance.min(space).min(widest).min(if self.is_mill() { 1.16 } else { 0.83 });
        if radius < 0.32 {
            return;
        }
        let is_door = j == 0 && self.house.doors.contains(&i);
        let is_open = is_door || self.has_exit(i, j);
        let (floor, step) = (self.y[j], self.y[j + 1] - self.y[j]);
        let low = floor
            + match () {
                () if is_open => 0.13,
                () if self.is(Pattern::Voronin) && j == 1 => step * 0.26,
                () => step * 0.215,
            };
        let high = floor + step * if j > 0 { 0.758 } else { 0.74 };
        let arch = match () {
            () if self.has_arch(i, j) => radius,
            () if is_factory && j >= 4 => 0.34,
            () => 0.0,
        };
        let has_six_lights = self.is_mill() || matches!(self.house.pattern, Pattern::Baryshev | Pattern::Voronin);
        let pane = Pane { x, radius, low, high, z, arch, is_door: is_open, has_six_lights };
        if is_factory && j < 2 {
            for side in [-1.0, 1.0] {
                self.add_pane(Pane {
                    x: x + side * radius * 0.54,
                    radius: radius * 0.37,
                    arch: 0.0,
                    is_door: false,
                    has_six_lights: false,
                    ..pane
                });
            }
        } else {
            self.add_pane(pane);
        }
        self.add_window_trim([i, j], pane);
    }

    fn add_window_trim(&mut self, [i, j]: [usize; 2], pane: Pane) {
        let Pane { x, radius, low, high, z, .. } = pane;
        let FacadeHouse { wall, trim, pattern, .. } = *self.house;
        let has_keystone = match pattern {
            Pattern::Reichel | Pattern::Corner => j == 1,
            Pattern::Factory => j == 4,
            Pattern::Petrov => j == 1 || j == 3,
            _ => false,
        };
        if has_keystone {
            self.pen.rect(around(x, 0.114), [high + 0.065, high + 0.32], z + 0.26, self.stone, 0);
        }
        let is_press = pattern == Pattern::Press && j == 1;
        if (pattern == Pattern::Baryshev && j == 2 && (2..=4).contains(&i)) || (is_press && i % 2 == 1) {
            self.pen.rect([x - radius - 0.18, x + radius + 0.18], [high + 0.1, high + 0.21], z + 0.28, trim, 1);
            self.add_peak([x, high + 0.21], radius + 0.2, 0.34, z + 0.23, trim, 1);
        }
        if pattern == Pattern::Reichel && j == 2 {
            self.add_bow([x, high + 0.12], [radius + 0.13, 0.245], z + 0.245, trim, 0);
        }
        if pattern == Pattern::Voronin && j == 1 {
            self.add_circle([x, low - 0.47], 0.21, 0.18, self.stone, 0);
        }
        if (pattern == Pattern::Voronin && j == 2) || (is_press && i % 2 == 0) {
            self.pen.rect([x - radius - 0.2, x + radius + 0.2], [high + 0.12, high + 0.26], 0.25, trim, 0);
        }
        if self.is_mill() && j >= 2 {
            let along = [x - radius + 0.07, x + radius - 0.07];
            self.pen.rect(along, [low - 0.55, low - 0.24], z + 0.15, shade(wall, 0.89), 0);
        }
    }

    fn add_wall_panels(&mut self) {
        match self.house.pattern {
            Pattern::Voronin => {
                for i in (1..self.x.len()).step_by(2) {
                    let x = self.between(i - 1, i);
                    self.pen.rect(around(x, 0.22), [0.52, self.y[2] - 0.16], 0.25, self.stone, 1);
                }
            }
            Pattern::Reichel => {
                for j in [2, 3] {
                    for i in 1..self.x.len() {
                        let x = self.between(i - 1, i);
                        self.pen.rect(around(x, 0.21), [self.y[j] + 0.94, self.y[j + 1] - 0.99], 0.1, self.house.base, 0);
                    }
                }
            }
            _ => {}
        }
    }

    fn add_balcony(&mut self, [x, y]: [f64; 2], radius: f64, style: BalconyStyle) {
        const DEPTH: f64 = 1.16;
        let is_stone = style == BalconyStyle::Stone;
        let (color, bar) = if is_stone { (self.stone, 0.16) } else { (IRON, 0.09) };
        let along @ [left, right] = around(x, radius);
        self.pen.slab(along, [y - 0.19, y], [0.0, DEPTH], self.house.trim, 1);
        self.pen.rect(along, [y + 0.93 - bar, y + 0.93], DEPTH, color, 1);
        self.pen.rect(along, [y + 0.07, y + 0.07 + bar], DEPTH, color, 1);
        if style == BalconyStyle::Rings {
            for i in -3..=3_i32 {
                let center = x + f64::from(i) * 0.35;
                let z = DEPTH + 0.07 * f64::from(i & 1);
                let point = |j: u32, radius: f64| arc_from_right([center, y + 0.49], [radius, radius], z, f64::from(j) * PI / 4.0);
                for j in 0..8 {
                    self.pen.face(&[point(j, 0.31), point(j + 1, 0.31), point(j + 1, 0.246), point(j, 0.246)], IRON, 0);
                }
            }
            for a in [left + 0.31, right - 0.31] {
                let (low, high, front) = (y - 0.91, y - 0.19, DEPTH - 0.12);
                let bracket = [[a - 0.09, low, 0.0], [a + 0.09, low, 0.0], [a + 0.09, high, front], [a - 0.09, high, front]];
                self.pen.face(&bracket, IRON, 1);
            }
        } else {
            let count = round(2.0 * radius / if is_stone { 0.39 } else { 0.24 });
            for i in steps(0.0, count + 1.0, 1.0) {
                let a = left + (2.0 * radius - bar) * i / count;
                let detail = if is_stone || i == count || i % 3.0 == 0.0 { 1 } else { 0 };
                self.pen.rect([a, a + bar], [y + 0.07 + bar, y + 0.93 - bar], DEPTH, color, detail);
            }
            if is_stone {
                self.pen.rect(along, [y + 0.42, y + 0.58], DEPTH + 0.06, self.stone, 1);
            }
        }
        self.pen.side(left, [y + 0.93 - bar, y + 0.93], [0.0, DEPTH], color, 1);
        self.pen.side(right, [y + 0.93 - bar, y + 0.93], [DEPTH, 0.0], color, 1);
    }

    fn add_balconies(&mut self) {
        use BalconyStyle::{Bars, Rings, Stone};
        match self.house.pattern {
            Pattern::Baryshev => self.add_balcony([self.x[3], self.y[2] + 0.025], 1.39, Rings),
            Pattern::Shirvindt => {
                for i in [1, 9] {
                    self.add_balcony([self.x[i], self.y[5] + 0.02], 1.08, Bars);
                }
                self.add_balcony([self.between(5, 6), self.y[3] + 0.02], 1.95, Stone);
            }
            Pattern::Petrov => {
                let center = self.gate.center.expect("у дома Петрова обмерен проезд");
                self.add_balcony([center, self.y[2] + 0.04], 2.38, Bars);
                for i in [0, 13] {
                    self.add_balcony([self.between(i, i + 1), self.y[3] + 0.025], 1.96, Bars);
                }
            }
            Pattern::Press => self.add_balcony([self.x[12], self.y[1] + 0.05], 3.8, Bars),
            _ => {}
        }
    }

    /// Аттики, купола и щипцы над карнизом. Возвращает верх.
    fn add_crown(&mut self) -> f64 {
        match self.house.pattern {
            Pattern::Petrov => self.add_petrov_attics(),
            Pattern::Reichel => self.add_reichel_gables(),
            Pattern::Shirvindt => self.add_arched_attic(self.x[1], [2.54, 2.13], self.house.base),
            Pattern::Eremeev => self.add_arched_attic(self.width * 0.5, [1.55, 1.24], GLASS),
            Pattern::Corner | Pattern::Factory => self.add_mansard(),
            Pattern::Press => self.add_press_pediment(),
            Pattern::Mansion => self.add_mansion_dome(),
            _ => self.height,
        }
    }

    fn add_petrov_attics(&mut self) -> f64 {
        let FacadeHouse { wall, trim, .. } = *self.house;
        let height = self.height;
        for [first, last] in [[0, 1], [6, 8], [13, 14]] {
            let a = if first > 0 { self.x[first] - 0.99 } else { 0.12 };
            let b = if last == self.last() { self.width - 0.12 } else { self.x[last] + 0.99 };
            self.add_attic([a, b], height + 1.04, 0.1, trim);
            self.pen.rect([a + 0.22, b - 0.22], [height + 0.16, height + 0.83], 0.18, wall, 1);
            self.pen.rect([a - 0.09, b + 0.09], [height + 1.04, height + 1.21], 0.26, self.stone, 1);
        }
        height + 1.21
    }

    fn add_reichel_gables(&mut self) -> f64 {
        let FacadeHouse { wall, trim, .. } = *self.house;
        for (x, rise) in [(self.between(0, 1), 1.2), (self.between(13, 14), 2.56)] {
            let center = [x, self.height];
            self.add_bow(center, [2.56, rise], 0.065, trim, 2);
            self.add_arch_return(center, [2.56, rise], 0.065, trim);
            self.add_bow(center, [2.28, rise - 0.26], 0.14, wall, 1);
        }
        self.height + 2.56
    }

    fn add_arched_attic(&mut self, x: f64, [radius, rise]: [f64; 2], pane: Rgb) -> f64 {
        const Z: f64 = 0.11;
        let FacadeHouse { wall, trim, .. } = *self.house;
        let (height, spring) = (self.height, self.height + 0.7);
        let [left, right] = around(x, radius);
        self.pen.rect([left, right], [height, spring], Z, wall, 2);
        self.add_return([left, height], [left, spring], Z, wall);
        self.add_return([right, spring], [right, height], Z, wall);
        self.add_bow([x, spring], [radius, rise], Z, wall, 2);
        self.add_arch_return([x, spring], [radius, rise], Z, wall);
        self.add_bow([x, spring], [radius * 0.55, rise * 0.78], 0.18, trim, 1);
        self.add_bow([x, spring], [radius * 0.46, rise * 0.64], 0.25, pane, 1);
        self.pen.rect(around(x, radius * 0.43), [height, spring], 0.25, pane, 1);
        spring + rise
    }

    fn add_mansard(&mut self) -> f64 {
        let FacadeHouse { wall, trim, .. } = *self.house;
        let (width, height, last) = (self.width, self.height, self.last());
        let slope = [[0.0, height, 0.04], [width, height, 0.04], [width, height + 1.5, -0.51], [0.0, height + 1.5, -0.51]];
        self.pen.face(&slope, METAL, 2);
        let center = if self.is(Pattern::Corner) { 4 } else { 5 };
        for [from, to] in [[0, 0], [center - 1, center + 1], [last, last]] {
            let along = [self.x[from] - 1.29, self.x[to] + 1.29];
            self.add_attic(along, height + 1.9, 0.13, wall);
            self.pen.rect(along, [height + 1.9, height + 2.06], 0.22, trim, 1);
            for j in from..=to {
                self.add_attic_pane(self.x[j], [height + 0.14, height + 1.57], 0.14, 0.27);
            }
        }
        height + 2.06
    }

    fn add_attic_pane(&mut self, x: f64, [low, high]: [f64; 2], z: f64, arch: f64) {
        self.add_pane(Pane { x, radius: 0.56, low, high, z, arch, is_door: false, has_six_lights: false });
    }

    fn add_press_pediment(&mut self) -> f64 {
        let FacadeHouse { wall, trim, .. } = *self.house;
        let (x, radius, height) = (self.x[12], self.width * 0.11, self.height);
        let [left, right] = around(x, radius);
        self.pen.rect([left, right], [height, height + 2.48], 0.06, wall, 2);
        self.add_return([left, height], [left, height + 2.48], 0.06, wall);
        self.add_return([right, height + 2.48], [right, height], 0.06, wall);
        for i in 10..=14 {
            self.add_attic_pane(self.x[i], [height + 0.29, height + 2.14], 0.08, 0.0);
        }
        for share in [-1.0, -0.2, 0.2, 1.0] {
            let u = x + share * (radius - 0.18);
            self.pen.slab(around(u, 0.24), [self.y[1] + 0.06, height + 2.42], [0.0, 0.51], trim, 1);
            self.pen.rect(around(u, 0.48), [height + 2.16, height + 2.45], 0.64, trim, 0);
        }
        self.pen.slab([left - 0.18, right + 0.18], [height + 2.42, height + 2.61], [0.0, 0.64], trim, 1);
        self.add_peak([x, height + 2.61], radius + 0.25, 1.42, 0.24, trim, 2);
        self.add_peak([x, height + 2.64], radius - 0.78, 1.1, 0.32, wall, 1);
        self.add_return([left - 0.25, height + 2.61], [x, height + 4.03], 0.24, trim);
        self.add_return([x, height + 4.03], [right + 0.25, height + 2.61], 0.24, trim);
        height + 4.03
    }

    /// Пологий гранёный купол над эркером.
    fn add_mansion_dome(&mut self) -> f64 {
        let FacadeHouse { base, trim, .. } = *self.house;
        let (x, height) = (self.between(0, 1), self.height);
        let point = |i: u32, j: u32| {
            let (turn, lift) = (f64::from(i) * PI / 8.0, f64::from(j) * PI / 6.0);
            [x - 2.99 * cos(turn) * cos(lift), height + 2.55 * sin(lift), 0.12 + 0.84 * sin(turn) * cos(lift)]
        };
        for i in 0..8 {
            for j in 0..3 {
                let mut face = vec![point(i, j), point(i + 1, j), point(i + 1, j + 1)];
                if j < 2 {
                    face.push(point(i, j + 1));
                }
                self.pen.face(&face, METAL, 2);
            }
        }
        for (side, z) in [(-1.0, 0.94), (0.0, 1.04), (1.0, 0.94)] {
            let center = [x + side * 1.52, height + 0.94];
            self.add_circle(center, 0.46, z, trim, 1);
            self.add_circle(center, 0.32, z + 0.09, GLASS, 1);
        }
        for i in 4..=7 {
            let u = self.between(i - 1, i);
            self.pen.slab(around(u, 0.19), [self.y[1] + 0.11, height - 0.25], [0.0, 0.29], trim, 1);
        }
        self.pen.rect([self.x[4] - 1.5, self.x[6] + 1.5], [height, height + 0.81], 0.1, trim, 2);
        self.add_bow([self.x[5], height + 0.81], [1.22, 1.1], 0.1, trim, 2);
        self.add_circle([self.x[5], height + 0.87], 0.61, 0.23, base, 1);
        height + 2.55
    }
}
