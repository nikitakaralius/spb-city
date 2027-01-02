use std::f64::consts::PI;

use shared::geometry::Rgb;

use super::Front;
use crate::facades::catalog::{FacadeHouse, Pattern};
use crate::facades::pen::{Emit, Pen, arc_from_right, around, shade, steps};

const IRON: Rgb = [62.0, 55.0, 49.0];
const GATE_RADIUS: f64 = 1.8;
const GATE_BACK: f64 = -0.45;

/// Дома Вундерлиха и Савинского на Среднем проспекте, с высоким проездом.
pub(super) fn paint(front: &Front<'_>, emit: Emit<'_>) -> f64 {
    let house = front.house;
    let passage = front.passage.expect("оба дома обмерены с проездом");
    let (width, y) = (front.width, front.floors());
    let is_ornate = house.pattern == Pattern::Wunderlich;
    // снимок сделан под углом: оси по сторонам проезда растянуты по-разному
    let pivot = house.x[5];
    let unfold = |share: f64| match () {
        () if !is_ornate => width * share,
        () if share <= pivot => passage * share / pivot,
        () => passage + (width - passage) * (share - pivot) / (1.0 - pivot),
    };
    let dark = shade(house.trim, 0.61);
    let mut avenue = Avenue {
        pen: Pen::new(emit, |low, high| low < high, house.trim, dark),
        house,
        is_ornate,
        passage,
        apex: if is_ornate { y[2] - 0.82 } else { f64::max(y[1] - 0.91, 3.98) },
        width,
        height: front.height,
        x: house.x.iter().map(|&share| unfold(share)).collect(),
        y,
        dark,
    };
    avenue.add_walls();
    avenue.add_passage();
    avenue.add_windows();
    avenue.add_balconies();
    front.height + 0.1
}

struct Avenue<'a> {
    pen: Pen<'a>,
    house: &'a FacadeHouse,
    is_ornate: bool,
    passage: f64,
    /// Верх проезда.
    apex: f64,
    width: f64,
    height: f64,
    x: Vec<f64>,
    y: Vec<f64>,
    dark: Rgb,
}

impl Avenue<'_> {
    fn add_band(&mut self, [low, high]: [f64; 2], z: f64, color: Rgb, detail: u8) {
        let whole = [0.0, self.width];
        if low >= self.apex {
            return self.pen.rect(whole, [low, high], z, color, detail);
        }
        let gap = around(self.passage, GATE_RADIUS);
        self.pen.rect_around(Some(gap), whole, [low, high], z, color, detail);
        if high > self.apex {
            self.pen.rect(gap, [self.apex, high], z, color, detail);
        }
    }

    fn add_walls(&mut self) {
        let FacadeHouse { wall, trim, base, .. } = *self.house;
        let (whole, height, dark) = ([0.0, self.width], self.height, self.dark);
        self.add_band([0.0, self.y[1]], 0.0, base, 2);
        self.add_band([self.y[1], height], 0.0, wall, 2);
        self.add_band([0.04, 0.44], 0.07, dark, 1);
        if self.is_ornate {
            for y in steps(0.74, self.y[2] - 0.44, 0.38) {
                self.add_band([y, y + 0.048], 0.06, dark, 0);
            }
        }
        for j in 1..self.y.len() - 1 {
            if self.is_ornate || j == 1 || j == 3 {
                let y = self.y[j];
                self.add_band([y - 0.16, y - 0.08], 0.11, dark, 1);
                self.add_band([y - 0.08, y + 0.06], 0.18, trim, 1);
            }
        }
        self.pen.slab(whole, [height - 0.21, height], [0.0, 0.42], trim, 1);
        self.pen.rect(whole, [height - 0.34, height - 0.22], 0.13, dark, 1);
    }

    fn add_passage(&mut self) {
        let (base, dark, apex) = (self.house.base, self.dark, self.apex);
        let [left, right] = around(self.passage, GATE_RADIUS);
        self.pen.side(left, [0.0, apex], [0.16, GATE_BACK], dark, 1);
        self.pen.rect([left - 0.15, left - 0.15 + 0.15], [0.0, apex], 0.16, base, 1);
        self.pen.side(right, [0.0, apex], [GATE_BACK, 0.16], dark, 1);
        self.pen.rect([right, right + 0.15], [0.0, apex], 0.16, base, 1);
        self.pen.underside([left, right], apex, [GATE_BACK, 0.16], dark, 1);
        self.pen.rect([left - 0.15, right + 0.15], [apex, apex + 0.13], 0.16, base, 1);
        if self.is_ornate {
            // швы плоской перемычки расходятся веером
            for i in (-5..=5).map(f64::from) {
                let (low, high) = (self.passage + i * 0.29, self.passage + i * 0.38);
                let top = self.y[2] - 0.21;
                self.pen.rect(around(low, 0.02), [apex + 0.015, apex + 0.12], 0.21, dark, 0);
                let seam =
                    [[low - 0.02, apex + 0.12, 0.21], [low + 0.02, apex + 0.12, 0.21], [high + 0.02, top, 0.21], [high - 0.02, top, 0.21]];
                self.pen.face(&seam, dark, 0);
            }
        }
    }

    fn add_pane(&mut self, x: f64, [low, high]: [f64; 2], radius: f64, has_arch: bool, is_door: bool) {
        let trim = self.house.trim;
        let glass = if is_door { [69.0, 58.0, 50.0] } else { [55.0, 68.0, 77.0] };
        let top = high - if has_arch { radius * 0.82 } else { 0.0 };
        self.pen.rect([x - radius - 0.106, x + radius + 0.106], [low - 0.07, top + 0.07], 0.11, trim, 1);
        self.pen.rect(around(x, radius), [low, top], 0.19, glass, 2);
        if has_arch {
            for (radius, z, color) in [(radius + 0.115, 0.18, trim), (radius, 0.24, glass)] {
                let point = |i: f64| arc_from_right([x, top], [radius, radius * 0.82], z, i * PI / 8.0);
                for i in (0..8).map(f64::from) {
                    self.pen.face(&[[x, top, z], point(i), point(i + 1.0)], color, 1);
                }
            }
        }
        let bar = if has_arch { top - 0.075 } else { top - (top - low) * 0.29 };
        self.pen.rect(around(x, radius), [bar, bar + 0.075], 0.29, trim, 0);
        self.pen.rect(around(x, 0.037), [low, bar], 0.29, trim, 0);
        if is_door {
            self.pen.rect([x + 0.08, x + 0.15], [low + 0.8, low + 1.05], 0.32, [171.0, 147.0, 97.0], 0);
        } else {
            self.pen.rect([x - radius - 0.13, x + radius + 0.13], [low - 0.105, low], 0.31, trim, 0);
        }
    }

    fn add_windows(&mut self) {
        let trim = self.house.trim;
        let last = self.x.len() - 1;
        for i in 0..=last {
            let x = self.x[i];
            let before = if i > 0 { self.x[i - 1] } else { -x };
            let after = if i < last { self.x[i + 1] } else { 2.0 * self.width - x };
            let pitch = (x - before).min(after - x);
            let is_flank = i == 0 || i == last;
            for j in 0..self.y.len() - 1 {
                let (floor, step) = (self.y[j], self.y[j + 1] - self.y[j]);
                let clearance = if floor < self.apex { (x - self.passage).abs() - 1.8 - 0.22 } else { f64::INFINITY };
                let widest: f64 = if self.is_ornate && (is_flank || i == 5) { 1.05 } else { 0.79 };
                let radius = (0.29 * pitch).min(widest).min(clearance);
                if radius < 0.34 {
                    continue;
                }
                let is_door = j == 0 && self.house.doors.contains(&i);
                let has_balcony = self.house.balconies.iter().any(|balcony| balcony.axis == i as f64 && balcony.floor == j);
                let low = floor
                    + match () {
                        () if is_door => 0.1,
                        () if has_balcony => 0.14,
                        () => step * 0.215,
                    };
                let high = floor + step * 0.75;
                let has_arch = self.is_ornate && ((is_flank && j < 3) || (i == 5 && j == 2));
                if self.is_ornate && i == 5 && j == 3 {
                    for side in [-1.0, 1.0] {
                        self.add_pane(x + side * 0.52, [low, high], 0.33, false, false);
                    }
                } else {
                    self.add_pane(x, [low, high], radius, has_arch, is_door);
                }
                if self.is_ornate && j == 3 {
                    self.pen.rect(around(x, 0.13), [high + 0.09, high + 0.23], 0.22, trim, 0);
                }
                if !self.is_ornate && j == 1 && (1..=3).contains(&i) {
                    let along = [x - radius - 0.21, x + radius + 0.21];
                    self.pen.slab(along, [high + 0.07, high + 0.22], [0.0, 0.36], trim, 1);
                }
            }
        }
    }

    fn add_balconies(&mut self) {
        const DEPTH: f64 = 1.02;
        for balcony in &self.house.balconies {
            let (x, y) = (self.x[balcony.axis as usize], self.y[balcony.floor] + 0.04);
            let radius = f64::min(x - 0.1, self.width - x - 0.1).min(1.3 * balcony.scale);
            let [left, right] = around(x, radius);
            self.pen.slab([left, right], [y - 0.19, y], [0.0, DEPTH], self.house.trim, 1);
            self.pen.rect([left, right], [y + 0.86, y + 0.95], DEPTH, IRON, 1);
            self.pen.rect([left, right], [y + 0.14, y + 0.2], DEPTH, IRON, 0);
            for s in steps(left, right - 0.04, 0.185) {
                self.pen.rect([s, s + 0.047], [y, y + 0.86], DEPTH, IRON, 0);
            }
            self.pen.side(left, [y + 0.86, y + 0.95], [0.0, DEPTH], IRON, 1);
            self.pen.side(right, [y + 0.86, y + 0.95], [DEPTH, 0.0], IRON, 1);
        }
    }
}
