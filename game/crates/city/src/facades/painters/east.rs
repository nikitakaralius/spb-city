use std::f64::consts::PI;

use shared::geometry::Rgb;
use shared::js::{cos, pow, sin};

use super::Front;
use crate::facades::catalog::{FacadeHouse, Pattern, Surface};
use crate::facades::pen::{Emit, Pen, Point, arc_from_right, around, shade, steps};

const IRON: Rgb = [53.0, 58.0, 60.0];
const WOOD: Rgb = [82.0, 60.0, 46.0];
const DARK: Rgb = [47.0, 56.0, 62.0];
const GLASS: Rgb = [63.0, 78.0, 87.0];
/// Половина ширины проезда.
const GATE: f64 = 1.72;

/// Восточная стрелка: Академия, Таможня, Кунсткамера и соседи.
pub(super) fn paint(front: &Front<'_>, emit: Emit<'_>) -> f64 {
    let mut house = EastHouse {
        pen: Pen::new(emit, |low, high| high > low, front.house.trim, front.house.trim),
        house: front.house,
        width: front.width,
        height: front.height,
        passage: front.passage,
        x: front.axes(),
        y: front.floors(),
        shadow: shade(front.house.trim, 0.66),
        stone: shade(front.house.base, 0.85),
    };
    house.add_walls();
    house.add_passage();
    house.add_courses();
    for i in 0..house.x.len() {
        house.add_axis(i);
    }
    for balcony in &front.house.balconies {
        let axis = balcony.axis as usize;
        house.add_balcony([house.x[axis - 1] - 1.0, house.x[axis + 1] + 1.0], house.y[balcony.floor]);
    }
    house.add_pilasters();
    if house.is(Pattern::Bryullov) || house.has_portico() { house.add_pediment() } else { front.height }
}

struct EastHouse<'a> {
    pen: Pen<'a>,
    house: &'a FacadeHouse,
    width: f64,
    height: f64,
    passage: Option<f64>,
    x: Vec<f64>,
    y: Vec<f64>,
    shadow: Rgb,
    stone: Rgb,
}

/// Проём: середина, половина ширины, низ и верх.
#[derive(Clone, Copy)]
struct Opening {
    x: f64,
    radius: f64,
    low: f64,
    high: f64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OpeningKind {
    Window,
    Gate,
    Door,
    Shop,
}

impl EastHouse<'_> {
    fn is(&self, pattern: Pattern) -> bool {
        self.house.pattern == pattern
    }

    fn has_portico(&self) -> bool {
        matches!(self.house.pattern, Pattern::Academy | Pattern::Customs)
    }

    fn add_box(&mut self, [left, right]: [f64; 2], heights: [f64; 2], [back, front]: [f64; 2], color: Rgb, detail: u8) {
        let side = shade(color, 0.84);
        self.pen.rect([left, right], heights, front, color, detail);
        self.pen.side(left, heights, [back, front], side, detail);
        self.pen.side(right, heights, [front, back], side, detail);
        self.pen.lid([left, right], heights[1], [back, front], color, detail);
        self.pen.underside([left, right], heights[0], [back, front], shade(color, 0.7), detail);
    }

    fn add_band(&mut self, heights: [f64; 2], z: f64, color: Rgb, detail: u8) {
        let gap = self.passage.map(|center| around(center, GATE));
        self.pen.rect_around(gap, [0.0, self.width], heights, z, color, detail);
    }

    fn add_walls(&mut self) {
        let band = self.y[1];
        self.add_band([0.0, band], 0.0, self.house.base, 2);
        self.pen.rect([0.0, self.width], [band, self.height], 0.0, self.house.wall, 2);
        self.add_band([0.0, 0.35], 0.08, self.stone, 1);
    }

    fn add_passage(&mut self) {
        let Some(center) = self.passage else { return };
        let FacadeHouse { base, trim, .. } = *self.house;
        let band = self.y[1];
        // короткая перемычка остаётся выше машины и при низком поясе
        let (low, rise) = (f64::min(3.08, band - 0.74), 0.39);
        let edge = |i: u32, radius: f64, z: f64| -> Point {
            let i = f64::from(i);
            let x = center + radius * (i - 4.0) / 4.0;
            [x, low + rise * (1.0 - pow((i - 4.0) / 4.0, 2.0)) + (radius - GATE), z]
        };
        for i in 0..8 {
            let (left, right) = (edge(i, GATE, 0.0), edge(i + 1, GATE, 0.0));
            self.pen.face(&[left, right, [right[0], band, 0.0], [left[0], band, 0.0]], base, 2);
            let rim = [edge(i, GATE, 0.2), edge(i + 1, GATE, 0.2), edge(i + 1, GATE + 0.17, 0.2), edge(i, GATE + 0.17, 0.2)];
            self.pen.face(&rim, trim, 1);
            let vault = [edge(i, GATE, -0.52), edge(i + 1, GATE, -0.52), edge(i + 1, GATE, 0.2), edge(i, GATE, 0.2)];
            self.pen.face(&vault, self.stone, 1);
        }
        let (left, right) = (center - GATE, center + GATE);
        self.add_box([left - 0.17, left], [0.0, low], [-0.52, 0.2], trim, 1);
        self.add_box([right, right + 0.17], [0.0, low], [-0.52, 0.2], trim, 1);
    }

    fn add_courses(&mut self) {
        let FacadeHouse { wall, trim, surface, .. } = *self.house;
        let (whole, height, band) = ([0.0, self.width], self.height, self.y[1]);
        let (is_brick, is_arcade) = (self.is(Pattern::Strauss), self.is(Pattern::Arcade));
        if surface == Surface::Rusticated || is_brick || self.is(Pattern::Bays) {
            for v in steps(0.54, band - 0.38, if is_brick { 0.29 } else { 0.48 }) {
                self.add_band([v, v + 0.06], 0.07, self.stone, 0);
            }
            if is_arcade || is_brick {
                let top = self.y[self.y.len() - 1] - 0.4;
                for v in steps(band + 0.34, top, if is_brick { 0.29 } else { 0.55 }) {
                    self.pen.rect(whole, [v, v + 0.06], 0.08, shade(wall, 0.84), 0);
                }
            }
        }
        let is_plain = matches!(self.house.pattern, Pattern::Museum | Pattern::Arts | Pattern::Customs | Pattern::Bryullov);
        for j in 1..self.y.len() {
            let level = self.y[j];
            if level != band && level != height && is_plain {
                continue;
            }
            let is_large = level == height || is_arcade && level == self.y[2];
            let (under, low, depth) = if is_large { (0.48, 0.27, 0.5) } else { (0.29, 0.16, 0.23) };
            self.pen.rect(whole, [level - under, level - 0.18], 0.1, self.shadow, 1);
            self.add_box(whole, [level - low, level], [0.02, depth], trim, if is_large { 2 } else { 1 });
            if is_large {
                self.pen.rect(whole, [level - 0.42, level - 0.34], 0.24, trim, 0);
            }
        }
    }

    /// Арочный проём. У аркады он глубокий и с настоящим откосом.
    fn add_arched(&mut self, opening: Opening, color: Rgb, is_detailed: bool) {
        let Opening { x, radius, low, high } = opening;
        let (trim, shadow) = (self.house.trim, self.shadow);
        let (sides, depth) = if is_detailed { (10, 0.54) } else { (6, 0.17) };
        let spring = high - radius;
        let along = around(x, radius);
        let arc = |i: u32, radius: f64, z: f64| arc_from_right([x, spring], [radius, radius], z, f64::from(i) * PI / f64::from(sides));
        self.pen.rect(along, [low, spring], 0.21, color, 2);
        for i in 0..sides {
            self.pen.face(&[[x, spring, 0.21], arc(i, radius, 0.21), arc(i + 1, radius, 0.21)], color, 2);
            let outer = radius + 0.17;
            self.pen.face(&[arc(i, radius, depth), arc(i, outer, depth), arc(i + 1, outer, depth), arc(i + 1, radius, depth)], trim, 1);
            if is_detailed {
                let reveal = [arc(i, radius, 0.21), arc(i, radius, depth), arc(i + 1, radius, depth), arc(i + 1, radius, 0.21)];
                self.pen.face(&reveal, shadow, 1);
            }
        }
        for left in [x - radius - 0.17, x + radius] {
            if is_detailed {
                self.add_box([left, left + 0.17], [low, spring], [0.12, depth], trim, 1);
            } else {
                self.pen.rect([left, left + 0.17], [low, spring], depth, trim, 1);
            }
        }
        if is_detailed {
            let inner = [x - radius + 0.31, x + radius - 0.31];
            self.pen.rect(inner, [low, spring], 0.31, shade(color, 1.45), 1);
            self.pen.rect(around(x, 0.06), [low, spring], 0.41, self.stone, 0);
            self.pen.rect(along, [spring - 0.13, spring], 0.36, shadow, 0);
        } else {
            self.pen.rect(along, [spring - 0.08, spring], 0.3, trim, 0);
            self.pen.rect(around(x, 0.04), [low, high], 0.3, trim, 0);
        }
    }

    fn add_balcony(&mut self, [left, right]: [f64; 2], y: f64) {
        const DEPTH: f64 = 1.22;
        self.add_box([left, right], [y - 0.21, y], [0.0, DEPTH], self.house.trim, 1);
        self.add_box([left, right], [y + 0.89, y + 0.98], [DEPTH - 0.09, DEPTH + 0.04], IRON, 1);
        for u in [left, right] {
            self.add_box(around(u, 0.04), [y + 0.89, y + 0.98], [0.1, DEPTH - 0.09], IRON, 1);
            self.add_box(around(u, 0.04), [y, y + 0.89], [DEPTH - 0.08, DEPTH + 0.01], IRON, 1);
        }
        let count = ((right - left) / 0.31).ceil();
        for i in steps(1.0, count, 1.0) {
            let u = left + (right - left) * i / count;
            self.pen.rect(around(u, 0.035), [y, y + 0.89], DEPTH - 0.02, IRON, 1);
            if i % 2.0 != 0.0 {
                self.pen.rect(around(u, 0.1), [y + 0.4, y + 0.49], DEPTH + 0.06, IRON, 0);
            }
        }
        for v in [0.18, 0.69] {
            self.pen.rect([left, right], [y + v, y + v + 0.07], DEPTH + 0.07, IRON, 0);
        }
        for i in (0..3).map(f64::from) {
            let u = left + 0.32 + i * (right - left - 0.64) / 2.0;
            for side in [-0.08, 0.08] {
                let mut bracket = [[u + side, y - 0.95, 0.12], [u + side, y - 0.21, 1.04], [u + side, y - 0.21, 0.12]];
                if side > 0.0 {
                    bracket.reverse();
                }
                self.pen.face(&bracket, IRON, 0);
            }
        }
    }

    fn add_oriel(&mut self, x: f64) {
        let FacadeHouse { wall, trim, .. } = *self.house;
        let (low, high) = (self.y[1], self.y[self.y.len() - 2]);
        self.add_box(around(x, 1.6), [low - 0.18, low], [0.1, 1.16], self.shadow, 1);
        let profile = [[x - 1.6, 0.02], [x - 1.0, 1.07], [x + 1.0, 1.07], [x + 1.6, 0.02]];
        for i in 0..3 {
            let ([left, near], [right, far]) = (profile[i], profile[i + 1]);
            let at = |share: f64, y: f64, lift: f64| [left + (right - left) * share, y, near + (far - near) * share + lift];
            let mut face = |[a, b]: [f64; 2], [low, high]: [f64; 2], lift: f64, color: Rgb, detail: u8| {
                self.pen.face(&[at(a, low, lift), at(b, low, lift), at(b, high, lift), at(a, high, lift)], color, detail);
            };
            face([0.0, 1.0], [low, high], 0.0, shade(wall, if i == 1 { 1.06 } else { 0.92 }), 2);
            for j in 1..self.y.len() - 2 {
                let (bottom, top) = (self.y[j] + 0.73, self.y[j + 1] - 0.76);
                face([0.12, 0.88], [bottom, top], 0.09, GLASS, 2);
                face([0.08, 0.92], [bottom - 0.15, bottom], 0.16, trim, 0);
                face([0.12, 0.88], [top - 0.62, top - 0.53], 0.18, trim, 1);
                if i == 1 {
                    face([0.47, 0.53], [bottom, top], 0.18, trim, 0);
                }
            }
        }
        self.add_balcony(around(x, 1.6), high);
    }

    fn add_axis(&mut self, i: usize) {
        let (x, width, last) = (self.x[i], self.width, self.x.len() - 1);
        let before = if i > 0 { x - self.x[i - 1] } else { 2.0 * x };
        let after = if i < last { self.x[i + 1] - x } else { 2.0 * (width - x) };
        let pitch = before.min(after);
        let is_bay = self.house.bay_axes.contains(&i);
        if is_bay {
            self.add_oriel(x);
        }
        for j in 0..self.y.len() - 1 {
            let is_behind_bay = is_bay && j > 0 && j < self.y.len() - 2;
            let is_gate_axis = i as f64 == self.house.portal.axis;
            if is_behind_bay || (j == 0 && self.passage.is_some() && is_gate_axis) {
                continue;
            }
            let has_gate = matches!(self.house.pattern, Pattern::EastGate | Pattern::Keys);
            let kind = match () {
                () if j == 0 && has_gate && is_gate_axis => OpeningKind::Gate,
                () if j == 0 && self.house.doors.contains(&i) && self.house.wide_axes.contains(&i) => OpeningKind::Shop,
                () if j == 0 && self.house.doors.contains(&i) => OpeningKind::Door,
                () => OpeningKind::Window,
            };
            let opening = self.measure([i, j], pitch, kind);
            let has_arches = matches!(self.house.pattern, Pattern::Cadets | Pattern::Stores | Pattern::Customs);
            let is_arcade = self.is(Pattern::Arcade);
            if j == 0 && kind == OpeningKind::Window && (has_arches || is_arcade) {
                self.add_arched(opening, if is_arcade { [38.0, 40.0, 41.0] } else { GLASS }, is_arcade);
            } else {
                self.add_opening(opening, kind, self.y[j]);
            }
        }
    }

    fn measure(&self, [i, j]: [usize; 2], pitch: f64, kind: OpeningKind) -> Opening {
        let (is_arcade, is_library) = (self.is(Pattern::Arcade), self.is(Pattern::Library));
        let (is_gate, is_ground) = (kind == OpeningKind::Gate, j == 0);
        let is_shop = kind == OpeningKind::Shop;
        let is_door = is_shop || kind == OpeningKind::Door;
        let has_even_axes = !is_ground && self.is(Pattern::Customs);
        let x = if has_even_axes { self.width * (i as f64 + 1.0) / 8.0 } else { self.x[i] };
        let step = self.y[j + 1] - self.y[j];
        let is_square = is_arcade && j == 2;
        let is_tall = is_library || self.is(Pattern::Ott);
        let low = match () {
            () if is_door || is_gate || (is_ground && is_arcade) => 0.07,
            () if is_tall => self.y[j] + step * 0.13,
            () if is_square => self.y[j] + step * 0.26,
            () => self.y[j] + step * 0.205,
        };
        let inset = match () {
            () if is_tall => 0.205,
            () if is_square => 0.26,
            () => 0.235,
        };
        let has_cornice = self.has_portico() || self.is(Pattern::Bryullov);
        let high = (self.y[j + 1] - step * inset).min(self.height - if has_cornice { 1.21 } else { 0.61 });
        if is_gate {
            return Opening { x, radius: 1.32, low, high };
        }
        let spacing = if has_even_axes { self.width / 8.0 } else { pitch };
        let share = match () {
            () if is_arcade && is_ground => 0.39,
            () if is_library => 0.195,
            () if is_shop || (self.is(Pattern::Bays) && is_ground) => 0.34,
            () => 0.27,
        };
        let is_museum_end = self.is(Pattern::Museum) && (i == 0 || i + 1 == self.x.len());
        let widest = match () {
            () if is_arcade && is_ground => 1.93,
            () if is_square => (high - low) / 2.0,
            () if is_shop => 1.02,
            () if is_door => 0.59,
            () if self.is(Pattern::Academy) => 1.12,
            () => 0.9,
        };
        let clearance = match self.passage {
            Some(center) if is_ground => (center - x).abs() - GATE - 0.39,
            _ => f64::INFINITY,
        };
        let radius = (spacing * share).min(if is_museum_end { 0.64 } else { f64::INFINITY }).min(widest).min(clearance);
        Opening { x, radius, low, high }
    }

    fn add_opening(&mut self, opening: Opening, kind: OpeningKind, floor: f64) {
        let Opening { x, radius, low, high } = opening;
        let FacadeHouse { wall, trim, .. } = *self.house;
        let [left, right] = around(x, radius);
        let (is_academy, is_brick, is_bays) = (self.is(Pattern::Academy), self.is(Pattern::Strauss), self.is(Pattern::Bays));
        let pane = match kind {
            OpeningKind::Gate => DARK,
            OpeningKind::Door => WOOD,
            _ => shade(GLASS, 0.9 + 0.2 * floor / self.height),
        };
        if !is_academy {
            self.pen.rect([left - 0.125, right + 0.125], [f64::max(0.0, low - 0.1), high + 0.14], 0.14, trim, 1);
        }
        self.pen.rect([left, right], [low, high], 0.22, pane, 2);
        if kind == OpeningKind::Gate {
            for v in steps(left + 0.12, right, 0.25) {
                self.pen.rect([v, v + 0.06], [low, high], 0.32, self.stone, 0);
            }
            self.pen.rect([left, right], [high - 0.69, high - 0.59], 0.41, self.stone, 1);
            return;
        }
        let line = low + (high - low) * 0.7;
        if kind == OpeningKind::Door {
            self.pen.rect([left + 0.08, right - 0.08], [line, high - 0.08], 0.31, DARK, 1);
            self.pen.rect([left + 0.1, right - 0.1], [low + 0.14, line - 0.12], 0.31, shade(WOOD, 1.32), 0);
            self.pen.rect([right - 0.19, right - 0.11], [low + 1.0, low + 1.24], 0.39, trim, 0);
        } else {
            let frame = if is_brick { shade(wall, 0.77) } else { trim };
            self.pen.rect([left, right], [line, line + 0.085], 0.32, frame, 0);
            self.pen.rect(around(x, 0.04), [low, high], 0.32, frame, if is_bays { 1 } else { 0 });
            if !is_academy && kind == OpeningKind::Window {
                let detail = if is_bays { 0 } else { 1 };
                self.pen.rect([left - 0.16, right + 0.16], [low - 0.14, low], 0.33, trim, detail);
            }
            let has_sky = matches!(
                self.house.pattern,
                Pattern::Arts | Pattern::Bryullov | Pattern::Museum | Pattern::Ott | Pattern::Keys | Pattern::Library
            );
            if self.has_portico() || has_sky {
                self.pen.rect([left, right], [line + 0.085, high], 0.25, shade(pane, 1.21), 0);
                self.pen.rect([left - 0.1, right + 0.1], [high - 0.08, high], 0.3, shade(wall, 0.58), 0);
            }
        }
        if self.is(Pattern::Keys) {
            let keystone = [[x - 0.13, high, 0.34], [x + 0.13, high, 0.34], [x + 0.22, high + 0.39, 0.34], [x - 0.22, high + 0.39, 0.34]];
            self.pen.face(&keystone, trim, 1);
        }
        if is_brick {
            self.add_box([left - 0.19, right + 0.19], [high + 0.09, high + 0.24], [0.08, 0.28], trim, 1);
            for k in (0..4).map(f64::from) {
                for a in [left - 0.13, right] {
                    self.pen.rect([a, a + 0.13], [low + 0.51 * k, low + 0.51 * k + 0.21], 0.23, wall, 0);
                }
            }
        }
    }

    fn add_pilaster(&mut self, x: f64, radius: f64, [low, high]: [f64; 2], depth: f64) {
        let trim = self.house.trim;
        self.add_box(around(x, radius), [low, high], [0.02, depth], trim, 1);
        for y in [low, high - 0.31] {
            self.add_box([x - radius - 0.13, x + radius + 0.13], [y, y + 0.18], [0.05, depth + 0.16], trim, 1);
            self.pen.rect([x - radius - 0.09, x + radius + 0.09], [y + 0.18, y + 0.31], depth + 0.09, self.shadow, 0);
        }
        if !self.is(Pattern::Bryullov) {
            return;
        }
        let (bottom, top, z) = (high - 0.77, high - 0.29, depth + 0.09);
        let capital = [[x - radius, bottom, z], [x + radius, bottom, z], [x + radius + 0.13, top, z], [x - radius - 0.13, top, z]];
        self.pen.face(&capital, trim, 1);
        for side in [-1.0, 0.0, 1.0] {
            let v = x + side * radius * 0.65;
            let z = depth + 0.18;
            self.pen.face(&[[v - 0.09, high - 0.35, z], [v, high - 0.71, z], [v + 0.09, high - 0.35, z]], self.shadow, 0);
        }
    }

    fn add_pilasters(&mut self) {
        if !matches!(self.house.pattern, Pattern::Arts | Pattern::Museum | Pattern::Library) {
            return;
        }
        let (every, radius) = if self.is(Pattern::Library) { (1, 0.26) } else { (2, 0.41) };
        let heights = [if self.is(Pattern::Museum) { 0.42 } else { self.y[1] }, self.height - 0.51];
        for i in (every..self.x.len()).step_by(every) {
            self.add_pilaster((self.x[i - 1] + self.x[i]) / 2.0, radius, heights, 0.32);
        }
        for x in [0.49, self.width - 0.49] {
            self.add_pilaster(x, 0.32, heights, 0.32);
        }
    }

    /// Колонна портика с базой и волютами.
    fn add_column(&mut self, x: f64, radius: f64) {
        let trim = self.house.trim;
        let (band, low, high) = (self.y[1], self.y[1] + 0.34, self.height - 1.42);
        let arc = |k: u32, radius: f64, y: f64| {
            let turn = f64::from(k) * PI / 8.0;
            [x - radius * cos(turn), y, 0.98 + radius * sin(turn)]
        };
        for k in 0..16 {
            let light = 0.83 + 0.17 * sin((f64::from(k) + 0.5) * PI / 8.0);
            let side = [arc(k, radius, low), arc(k + 1, radius, low), arc(k + 1, radius * 0.84, high), arc(k, radius * 0.84, high)];
            self.pen.face(&side, shade(trim, light), 2);
        }
        for (heights, size) in [([band - 0.1, low], 1.32), ([high, high + 0.25], 1.08), ([high + 0.25, high + 0.56], 1.38)] {
            let size = radius * size;
            self.add_box(around(x, size), heights, [0.1, 0.98 + size], trim, 2);
        }
        for side in [-1.0, 1.0] {
            let (v, y) = (x + radius * side, high + 0.25);
            for (radius, z, color) in [(0.22, 1.96, self.shadow), (0.12, 2.04, trim)] {
                let point = |k: u32| arc_from_right([v, y], [radius, radius], z, f64::from(k) * PI / 4.0);
                for k in 0..8 {
                    self.pen.face(&[[v, y, z], point(k), point(k + 1)], color, 0);
                }
            }
        }
    }

    fn add_pediment(&mut self) -> f64 {
        let FacadeHouse { wall, trim, base, .. } = *self.house;
        let (width, height, band) = (self.width, self.height, self.y[1]);
        let (depth, left) = if self.has_portico() { (1.36, 0.24) } else { (0.52, width * 0.246) };
        let right = width - left;
        let apex = height + f64::min(3.77, (right - left) * 0.136);
        if self.has_portico() {
            for i in (0..8).map(f64::from) {
                self.add_column((i + 0.5) * width / 8.0, width * 0.019);
            }
            self.add_box([left, right], [band - 0.21, band], [0.03, 1.8], base, 2);
        } else {
            for i in (2..=5).map(f64::from) {
                self.add_pilaster(width * i / 7.0, 0.36, [band, height - 0.86], 0.41);
            }
        }
        self.add_box([left, right], [height - 0.86, height - 0.32], [0.02, depth], shade(trim, 0.9), 2);
        self.add_box([left - 0.16, right + 0.16], [height - 0.32, height + 0.06], [0.02, depth + 0.29], trim, 2);
        let (top, left, right) = ([width / 2.0, apex], [left, height + 0.06], [right, height + 0.06]);
        self.pen.face(&[left, right, top].map(|[x, y]| [x, y, depth]), wall, 2);
        // края фронтона закрыты, иначе сбоку видно пустоту
        for [a, b] in [[left, top], [top, right]] {
            let shift = |[x, y]: [f64; 2], lift: f64, z: f64| [x, y + lift, z];
            let front = depth + 0.24;
            self.pen.face(&[shift(a, 0.0, front), shift(b, 0.0, front), shift(b, 0.24, front), shift(a, 0.24, front)], trim, 2);
            self.pen.face(&[shift(a, 0.24, front), shift(b, 0.24, front), shift(b, 0.24, 0.0), shift(a, 0.24, 0.0)], self.stone, 2);
            self.pen.face(&[shift(a, 0.0, depth), shift(b, 0.0, depth), shift(b, 0.0, front), shift(a, 0.0, front)], self.shadow, 1);
        }
        apex + 0.24
    }
}
