use std::f64::consts::PI;

use shared::geometry::Rgb;
use shared::js::{cos, sin, tan};

use super::Front;
use crate::facades::catalog::{Door, FacadeHouse, StreetStyle, Surface};
use crate::facades::pen::{Emit, Pen, Point, around, shade, steps};

const INK: Rgb = [50.0, 53.0, 55.0];

/// Рядовой дом: проезд, двери по карте, окна в ритме обмера.
pub(super) fn paint(front: &Front<'_>, street: &StreetStyle, emit: Emit<'_>) -> f64 {
    let house = front.house;
    let (shadow, light) = (shade(house.base, 0.61), shade(house.trim, 1.08));
    let (x, y) = (front.axes(), front.floors());
    let mut street = Street {
        pen: Pen::new(emit, |low, high| high - low > 0.004, light, shadow),
        house,
        style: street,
        opening: Opening::new(front, street, y[1]),
        width: front.width,
        height: front.height,
        x,
        y,
        shadow,
    };
    street.add_walls();
    street.add_opening();
    street.add_windows();
    street.add_plaques();
    street.add_course([0.0, front.width], [front.height - 0.28, front.height], 0.39, house.trim);
    street.pen.rect([0.0, front.width], [front.height - 0.43, front.height - 0.28], 0.14, shadow, 1);
    front.height
}

/// Проезд насквозь или закрытые ворота.
#[derive(Clone, Copy)]
struct Opening {
    center: f64,
    radius: f64,
    rise: f64,
    apex: f64,
    spring: f64,
    is_open: bool,
}

impl Opening {
    fn new(front: &Front<'_>, street: &StreetStyle, first_floor: f64) -> Option<Self> {
        let is_open = front.passage.is_some();
        let center = front.passage.or(street.gate.map(|gate| gate * front.width))?;
        let radius = match (is_open, street.is_narrow) {
            (true, true) => 1.2,
            (true, false) => 1.8,
            _ => 1.5,
        };
        let apex = match (is_open, street.is_narrow) {
            (true, true) => 3.0,
            (true, false) => 3.9,
            _ => f64::min(3.55, first_floor - 0.3),
        };
        let rise = radius * 0.55;
        Some(Self { center, radius, rise, apex, spring: apex - rise, is_open })
    }

    fn gap(&self) -> [f64; 2] {
        around(self.center, self.radius)
    }
}

struct Street<'a> {
    pen: Pen<'a>,
    house: &'a FacadeHouse,
    style: &'a StreetStyle,
    opening: Option<Opening>,
    width: f64,
    height: f64,
    x: Vec<f64>,
    y: Vec<f64>,
    shadow: Rgb,
}

impl Street<'_> {
    fn add_course(&mut self, [a, b]: [f64; 2], heights: [f64; 2], depth: f64, color: Rgb) {
        if b - a >= 0.02 {
            self.pen.shelf([a, b], heights, [0.0, depth], color, 1);
        }
    }

    fn add_band(&mut self, heights: [f64; 2], z: f64, color: Rgb, detail: u8) {
        let gap = self.opening.map(|opening| opening.gap());
        self.pen.rect_around(gap, [0.0, self.width], heights, z, color, detail);
    }

    fn add_walls(&mut self) {
        let FacadeHouse { wall, base, surface, .. } = *self.house;
        let first = self.y[1];
        self.pen.rect([0.0, self.width], [first, self.height], 0.0, wall, 2);
        self.add_band([0.0, first], 0.0, base, 2);
        self.add_band([0.02, 0.53], 0.055, self.shadow, 1);
        self.add_band([0.52, 0.63], 0.1, base, 1);
        if surface == Surface::Brick {
            for y in steps(0.74, self.height - 0.4, 0.16) {
                if y < first {
                    self.add_band([y, y + 0.014], 0.021, shade(base, 0.86), 0);
                } else {
                    self.pen.rect([0.0, self.width], [y, y + 0.014], 0.021, shade(wall, 0.89), 0);
                }
            }
        }
    }

    /// Арка повторяет проём из шейдера. Ломаная описана вокруг дуги, чтобы не задеть проезд.
    fn add_opening(&mut self) {
        const SIDES: i32 = 10;
        let Some(Opening { center, radius, rise, apex, spring, is_open }) = self.opening else { return };
        let (base, trim, first) = (self.house.base, self.house.trim, self.y[1]);
        let angle = PI / f64::from(SIDES);
        let scale = 1.0 / cos(angle / 2.0);
        let arc = |i: i32, offset: f64, z: f64| -> Point {
            let turn = (f64::from(i) - 0.5) * angle;
            [center - (radius + offset) * cos(turn) * scale, spring + (rise + offset) * sin(turn) * scale, z]
        };
        for i in 1..SIDES {
            let (p, q) = (arc(i, 0.0, 0.0), arc(i + 1, 0.0, 0.0));
            self.pen.face(&[p, q, [q[0], first, 0.0], [p[0], first, 0.0]], base, 2);
            self.pen.face(&[arc(i, 0.0, 0.13), arc(i + 1, 0.0, 0.13), arc(i + 1, 0.15, 0.13), arc(i, 0.15, 0.13)], trim, 1);
            self.pen.face(&[arc(i, 0.0, -0.26), arc(i + 1, 0.0, -0.26), arc(i + 1, 0.0, 0.13), arc(i, 0.0, 0.13)], self.shadow, 1);
        }
        let foot = spring + rise * tan(angle / 2.0);
        for (sign, depths) in [(-1.0, [0.13, -0.26]), (1.0, [-0.26, 0.13])] {
            let x = center + sign * radius;
            let span = f64::min(0.15, if sign < 0.0 { x } else { self.width - x });
            let edge = x + sign * span;
            self.pen.rect([x.min(edge), x.max(edge)], [0.0, foot], 0.13, trim, 1);
            self.pen.side(x, [0.0, foot], depths, self.shadow, 1);
        }
        if !is_open {
            let along = around(center, radius);
            self.pen.rect(along, [0.0, apex + 0.01], -0.2, INK, 2);
            for j in (-6..=6).map(f64::from) {
                self.pen.rect(around(center + j * 0.21, 0.031), [0.0, spring], -0.09, shade(base, 0.8), 0);
            }
            for y in [0.5, spring - 0.3] {
                self.pen.rect(along, [y, y + 0.09], -0.08, self.shadow, 0);
            }
        }
    }

    fn add_windows(&mut self) {
        let trim = self.house.trim;
        let whole = [0.0, self.width];
        for j in 0..self.y.len() - 1 {
            let (floor, step) = (self.y[j], self.y[j + 1] - self.y[j]);
            if j > 0 {
                self.pen.rect(whole, [floor - 0.17, floor - 0.08], 0.08, self.shadow, 1);
                if j == 1 {
                    self.add_course(whole, [floor - 0.08, floor + 0.06], 0.19, trim);
                } else {
                    self.pen.rect(whole, [floor - 0.08, floor + 0.04], 0.12, trim, 1);
                }
            }
            for i in 0..self.x.len() {
                let door = self.style.doors.get(&i).copied().filter(|_| j == 0);
                self.add_window([i, j], [floor, step], door);
            }
        }
    }

    fn add_window(&mut self, [i, j]: [usize; 2], [floor, step]: [f64; 2], door: Option<Door>) {
        let x = self.x[i];
        let before = if i > 0 { self.x[i - 1] } else { -x };
        let after = self.x.get(i + 1).copied().unwrap_or(2.0 * self.width);
        let pitch = (x - before).min(after - x);
        let margin = match self.opening {
            Some(opening) if j == 0 => (opening.center - x).abs() - opening.radius - 0.21,
            _ => f64::INFINITY,
        };
        let is_shop = door == Some(Door::Shop);
        let widest = match door {
            Some(Door::Shop) => 1.23,
            Some(Door::Main) => 0.93,
            _ => 0.79,
        };
        let radius = (pitch * if is_shop { 0.38 } else { 0.30 }).min(widest).min(margin - 0.12);
        if radius < 0.28 {
            return;
        }
        let [a, b] = around(x, radius);
        let low = if door.is_some() { 0.07 } else { floor + 0.225 * step };
        let high = floor + 0.77 * step;
        let level = j as f64;
        let (pane, sky) = match door {
            Some(Door::Shop) => ([53.0, 79.0, 88.0], [69.0, 90.0, 98.0]),
            Some(Door::Staircase) => ([78.0, 66.0, 55.0], [69.0, 90.0, 98.0]),
            Some(_) => ([89.0, 68.0, 56.0], [69.0, 90.0, 98.0]),
            None => {
                let glass = [49.0 + level * 3.0, 62.0 + level * 4.0, 71.0 + level * 5.0];
                (glass, glass)
            }
        };
        let frame = if door.is_some() { self.house.trim } else { shade(self.house.trim, 0.94) };
        self.pen.rect([a - 0.11, b + 0.11], [f64::max(0.0, low - 0.11), high + 0.11], 0.085, frame, 1);
        self.pen.rect([a, b], [low, high], 0.155, pane, 2);
        let bar = high - (high - low) * if door.is_some() { 0.22 } else { 0.29 };
        self.pen.rect([a, b], [bar, high - 0.07], 0.19, shade(sky, 1.28), 0);
        self.pen.rect([a, b], around(bar, 0.04), 0.25, frame, 0);
        self.pen.rect(around(x, 0.038), [low, bar - 0.04], 0.25, frame, 0);
        let Some(door) = door else {
            let light = shade(self.house.trim, 1.08);
            self.pen.rect([a - 0.145, b + 0.145], [low - 0.12, low - 0.02], 0.27, light, 0);
            return;
        };
        for (edge, jamb, depths) in [(a, [a - 0.105, a], [0.31, 0.155]), (b, [b, b + 0.105], [0.155, 0.31])] {
            self.pen.side(edge, [low, high], depths, self.shadow, 0);
            self.pen.rect(jamb, [low, high], 0.31, self.house.trim, 0);
        }
        let inner = if is_shop { [89.0, 119.0, 124.0] } else { shade(pane, 0.75) };
        for [left, right] in [[a + 0.105, x - 0.1], [x + 0.1, b - 0.105]] {
            self.pen.rect([left, right], [low + 0.22, bar - 0.13], 0.208, inner, 1);
            if !is_shop {
                self.pen.rect([left + 0.03, right - 0.03], [low + 0.29, low + 0.73], 0.235, shade(pane, 1.15), 0);
            }
        }
        self.pen.rect([x + 0.07, x + 0.124], [low + 0.87, low + 1.23], 0.29, [198.0, 171.0, 118.0], 0);
        self.add_course([a - 0.1, b + 0.1], [0.01, 0.085], 0.29, self.shadow);
        let (rise, depth) = if door == Door::Main { (0.29, 0.34) } else { (0.21, 0.24) };
        self.add_course([a - 0.12, b + 0.12], [high + 0.09, high + rise], depth, frame);
    }

    /// Таблички без надписей: на карте отмечено только место.
    fn add_plaques(&mut self) {
        for share in &self.style.plaques {
            let x = share * self.width;
            let radius = f64::min(0.36, x - 0.02).min(self.width - x - 0.02);
            let y = self.y[1] * 0.83;
            self.pen.rect(around(x, radius), [y, y + 0.36], 0.26, INK, 1);
            self.pen.rect([x - radius + 0.035, x + radius - 0.035], [y + 0.035, y + 0.325], 0.29, [159.0, 143.0, 111.0], 0);
        }
    }
}
