use std::f64::consts::PI;

use shared::geometry::Rgb;
use shared::js::{cos, sin};

use crate::facades::catalog::{SideHouse, Surface, WindowRow};
use crate::facades::pen::{Emit, Pen, Point, around, shade, steps};

/// Боковая стена обмеренного дома: тяги и окна продолжают фасад.
pub(in crate::facades) fn paint_side_wall(house: &SideHouse, [width, height]: [f64; 2], passage: Option<f64>, emit: Emit<'_>) -> f64 {
    let y: Vec<f64> = house.y.iter().map(|y| y * height).collect();
    let shadow = shade(house.base, 0.65);
    let mut wall = SideWall {
        // полок у боковых стен нет, цвета верха и низа не нужны
        pen: Pen::new(emit, |low, high| high - low > 0.035, shadow, shadow),
        house,
        width,
        opening: Opening::new(house, width, y[1], passage),
        x: house.x.iter().map(|x| x * width).collect(),
        y,
        shadow,
    };
    wall.pen.rect([0.0, width], [wall.y[1], height], 0.0, house.wall, 2);
    wall.add_band([0.0, wall.y[1]], 0.0, house.base, 2);
    wall.add_band([0.04, 0.44], 0.085, shadow, 0);
    wall.add_band([0.44, 0.55], 0.13, house.trim, 0);
    wall.add_opening();
    wall.add_courses(height);
    for (j, row) in house.profile.windows.iter().enumerate() {
        for i in 0..wall.x.len() {
            wall.add_window([i, j], *row);
        }
    }
    height + 0.35
}

/// Проезд или ворота. Запас в 6 см больше шага сетки вершин.
#[derive(Clone, Copy)]
struct Opening {
    center: f64,
    radius: f64,
    top: f64,
    is_open: bool,
}

impl Opening {
    fn new(house: &SideHouse, width: f64, first_floor: f64, passage: Option<f64>) -> Option<Self> {
        if let Some(center) = passage {
            let (radius, top) = if house.is_narrow { (1.26, 3.06) } else { (1.86, 3.96) };
            return Some(Self { center, radius, top, is_open: true });
        }
        let center = house.gate? * width;
        let radius = f64::min(1.38, center - 0.12).min(width - center - 0.12);
        Some(Self { center, radius, top: f64::min(3.35, first_floor - 0.28), is_open: false })
    }
}

struct SideWall<'a> {
    pen: Pen<'a>,
    house: &'a SideHouse,
    width: f64,
    opening: Option<Opening>,
    x: Vec<f64>,
    y: Vec<f64>,
    shadow: Rgb,
}

impl SideWall<'_> {
    fn add_band(&mut self, heights: [f64; 2], z: f64, color: Rgb, detail: u8) {
        let gap = self.opening.map(|opening| around(opening.center, opening.radius));
        self.pen.rect_around(gap, [0.0, self.width], heights, z, color, detail);
    }

    fn add_opening(&mut self) {
        const SIDES: u32 = 10;
        let Some(Opening { center, radius, top, is_open }) = self.opening else { return };
        let SideHouse { base, trim, .. } = *self.house;
        let (first, shadow) = (self.y[1], self.shadow);
        let rise = radius * 0.55;
        let spring = top - rise;
        let arc = |i: u32, z: f64, border: f64| -> Point {
            let turn = (f64::from(i) - 0.5) * PI / f64::from(SIDES);
            let scale = 1.0 / cos(PI / f64::from(2 * SIDES));
            [center - (radius + border) * scale * cos(turn), spring + (rise + border) * scale * sin(turn), z]
        };
        let pad = f64::min(0.17, center - radius).min(self.width - center - radius);
        for i in 1..SIDES {
            let (a, b) = (arc(i, 0.0, 0.0), arc(i + 1, 0.0, 0.0));
            self.pen.face(&[a, b, [b[0], first, 0.0], [a[0], first, 0.0]], base, 2);
            self.pen.face(&[arc(i, 0.0, 0.0), arc(i + 1, 0.0, 0.0), arc(i + 1, 0.18, 0.0), arc(i, 0.18, 0.0)], shadow, 1);
            self.pen.face(&[arc(i, 0.18, 0.0), arc(i + 1, 0.18, 0.0), arc(i + 1, 0.18, pad), arc(i, 0.18, pad)], trim, 1);
        }
        for side in [-1.0, 1.0] {
            let x = center + side * radius;
            let edge = x + side * pad;
            self.pen.rect([x.min(edge), x.max(edge)], [0.0, arc(1, 0.0, 0.0)[1]], 0.18, trim, 1);
        }
        if !is_open {
            self.pen.rect(around(center, radius), [0.01, top + 0.02], -0.16, [73.0, 58.0, 51.0], 2);
            self.pen.rect(around(center, 0.045), [0.0, top - 0.12], -0.07, shadow, 0);
        }
    }

    fn add_courses(&mut self, height: f64) {
        let whole = [0.0, self.width];
        for course in &self.house.profile.courses {
            if self.opening.is_some_and(|opening| opening.is_open && course.low < opening.top) {
                continue;
            }
            let detail = course.detail.min(1);
            self.pen.rect(whole, [course.low, course.high], course.depth, course.color, detail);
            // скос смыкается с тягой соседней стены на углу
            for end in &self.house.ends {
                let is_right = end.is_right != 0.0;
                let x = if is_right { self.width } else { 0.0 };
                let (u, z) = (x + end.along * course.depth, end.out * course.depth);
                let mut face = [[x, course.low, course.depth], [u, course.low, z], [u, course.high, z], [x, course.high, course.depth]];
                if !is_right {
                    face.reverse();
                }
                self.pen.face(&face, course.color, detail);
            }
        }
        if self.house.profile.courses.is_empty() {
            self.pen.rect(whole, [height - 0.27, height], 0.29, self.house.trim, 1);
        }
        if self.house.surface == Surface::Rusticated {
            for y in steps(0.9, self.y[1] - 0.34, 0.45) {
                self.add_band([y, y + 0.065], 0.065, shade(self.house.base, 0.74), 0);
            }
        }
    }

    fn add_window(&mut self, [i, j]: [usize; 2], row: WindowRow) {
        let WindowRow { bottom, top, width, depth, glass, frame } = row;
        let (x, step) = (self.x[i], self.y[j + 1] - self.y[j]);
        let is_door = j == 0 && self.house.doors.contains(&i);
        let before = if i > 0 { self.x[i - 1] } else { -x };
        let after = self.x.get(i + 1).copied().unwrap_or(2.0 * self.width - x);
        let pitch = (x - before).min(after - x);
        let gap = match self.opening {
            Some(opening) if j == 0 => (x - opening.center).abs() - opening.radius - 0.32,
            _ => f64::INFINITY,
        };
        let radius = (pitch * 0.32).min(width / 2.0).min(gap).min(x - 0.23).min(self.width - 0.23 - x);
        if radius < 0.28 {
            return;
        }
        let light = shade(self.house.trim, 1.08);
        let [a, b] = around(x, radius);
        let low = if is_door { 0.1 } else { self.y[j] + bottom * step };
        let high = self.y[j] + top * step;
        let bar = high - (high - low) * if is_door { 0.23 } else { 0.31 };
        self.pen.rect([a - 0.12, b + 0.12], [low - 0.09, high + 0.12], depth - 0.08, frame, 1);
        self.pen.rect([a, b], [low, high], depth, if is_door { [88.0, 65.0, 50.0] } else { glass }, 2);
        self.pen.rect([a, b], [bar + 0.055, high - 0.07], depth + 0.075, shade(glass, 1.26), 0);
        self.pen.rect([a, b], around(bar, 0.045), depth + 0.16, frame, 0);
        self.pen.rect(around(x, 0.043), [low, bar - 0.045], depth + 0.16, frame, 0);
        if is_door {
            self.pen.rect([a - 0.16, b + 0.16], [0.015, 0.1], depth + 0.18, self.shadow, 0);
            self.pen.rect([a - 0.16, b + 0.16], [high + 0.11, high + 0.26], depth + 0.14, light, 0);
        } else {
            self.pen.rect([a - 0.15, b + 0.15], [low - 0.15, low - 0.025], depth + 0.13, light, 0);
            if j == 1 && self.house.surface != Surface::Brick {
                self.pen.rect([a - 0.17, b + 0.17], [high + 0.11, high + 0.235], depth + 0.14, light, 0);
            }
        }
    }
}
