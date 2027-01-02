use std::f64::consts::PI;

use shared::geometry::Rgb;
use shared::js::{cos, sin};

use super::{Front, street};
use crate::facades::catalog::{FacadeHouse, Pattern, StreetStyle, Surface};
use crate::facades::pen::{Emit, Pen, Point, arc_from_right, around, shade, steps};

const INK: Rgb = [49.0, 54.0, 55.0];
const GLASS: Rgb = [54.0, 73.0, 82.0];
const ICE: Rgb = [90.0, 116.0, 124.0];
const WOOD: Rgb = [98.0, 69.0, 55.0];

/// Северные линии: особняк Бремме, дома Кудрявцева, Паллизен, Дервиз и рядовые дома со стилем на карте.
pub(super) fn paint(front: &Front<'_>, street: &StreetStyle, emit: Emit<'_>) -> f64 {
    let house = front.house;
    if !matches!(house.pattern, Pattern::Kudryavtsev | Pattern::Bremme | Pattern::Pallizen | Pattern::Derviz) {
        return paint_usual(front, street, emit);
    }
    if house.pattern == Pattern::Kudryavtsev {
        add_ground_floor(front, street, emit);
    }
    let mut north = North::new(front, emit);
    match house.pattern {
        Pattern::Kudryavtsev => north.add_kudryavtsev(front.passage.expect("у дома обмерен проезд")),
        Pattern::Bremme => north.add_bremme(),
        Pattern::Pallizen => north.add_pallizen(),
        _ => north.add_derviz(),
    }
}

const ASH: Rgb = [163.0, 149.0, 137.0];
const GRANITE: Rgb = [139.0, 89.0, 80.0];

/// У дома Кудрявцевых проезд и дверь до пояса как у рядового.
fn add_ground_floor(front: &Front<'_>, street: &StreetStyle, emit: Emit<'_>) {
    let belt = front.house.y[1] * front.height;
    let plain = FacadeHouse { base: ASH, trim: GRANITE, ..front.house.clone() };
    let mut below = |points: &[Point], color: Rgb, detail: u8| {
        if points.iter().any(|point| point[1] < belt - 0.18) && points.iter().all(|point| point[1] <= belt) {
            emit(points, color, detail);
        }
    };
    street::paint(&Front { house: &plain, ..*front }, street, &mut below);
}

/// Рядовой дом, у которого на карте записан архитектурный стиль.
fn paint_usual(front: &Front<'_>, street: &StreetStyle, emit: Emit<'_>) -> f64 {
    let house = front.house;
    let is_brick = house.surface == Surface::Brick;
    let top = if is_brick {
        // кладка ниже своя, заметная и издали
        let render = FacadeHouse { surface: Surface::Render, ..house.clone() };
        street::paint(&Front { house: &render, ..*front }, street, emit)
    } else {
        street::paint(front, street, emit)
    };
    let mut north = North::new(front, emit);
    if is_brick {
        north.add_masonry();
    }
    north.add_style_cues();
    top
}

struct North<'a> {
    pen: Pen<'a>,
    house: &'a FacadeHouse,
    width: f64,
    height: f64,
    x: Vec<f64>,
    y: Vec<f64>,
    shadow: Rgb,
    cap: Rgb,
}

/// Окно: вынос, подъём дуги, цвета рамы и переплёта.
#[derive(Clone, Copy)]
struct Look {
    z: f64,
    arch: f64,
    frame: Rgb,
    bars: Rgb,
}

impl<'a> North<'a> {
    fn new(front: &Front<'a>, emit: Emit<'a>) -> Self {
        let (shadow, cap) = (shade(front.house.base, 0.74), shade(front.house.trim, 1.08));
        Self {
            pen: Pen::new(emit, |low, high| low + 0.018 < high, cap, shadow),
            house: front.house,
            width: front.width,
            height: front.height,
            x: front.axes(),
            y: front.floors(),
            shadow,
            cap,
        }
    }

    fn look(&self, z: f64) -> Look {
        Look { z, arch: 0.0, frame: self.house.trim, bars: WOOD }
    }

    fn add_disk(&mut self, [x, y]: [f64; 2], radii: [f64; 2], z: f64, color: Rgb, detail: u8, sides: u32) {
        let point = |i: u32| arc_from_right([x, y], radii, z, f64::from(i) * PI / 8.0);
        for i in 0..sides {
            self.pen.face(&[[x, y, z], point(i), point(i + 1)], color, detail);
        }
    }

    fn add_gable(&mut self, x: f64, radius: f64, [low, high]: [f64; 2], z: f64, color: Rgb, detail: u8) {
        let (left, right, edge) = (x - radius, x + radius, z + 0.03);
        self.pen.face(&[[left, low, z], [right, low, z], [x, high, z]], color, detail);
        self.pen.face(&[[left, low, edge], [x, high, edge], [x, high + 0.15, edge], [left, low + 0.15, edge]], self.cap, 1);
        self.pen.face(&[[x, high, edge], [right, low, edge], [right, low + 0.15, edge], [x, high + 0.15, edge]], self.cap, 1);
    }

    fn add_pane(&mut self, x: f64, radius: f64, [low, high]: [f64; 2], look: Look) {
        let Look { z, arch, frame, bars } = look;
        let has_arch = arch > 0.0;
        let spring = high - arch;
        let along = around(x, radius);
        let frame_along = [x - radius - 0.12, x + radius + 0.12];
        self.pen.rect(frame_along, [low - 0.12, spring + if has_arch { 0.0 } else { 0.12 }], z + 0.11, frame, 1);
        self.pen.rect(along, [low, spring], z + 0.2, GLASS, 2);
        if has_arch {
            self.add_disk([x, spring], [radius + 0.12, arch + 0.12], z + 0.11, frame, 1, 8);
            self.add_disk([x, spring], [radius, arch], z + 0.2, ICE, 2, 8);
        } else {
            self.pen.rect(along, [high - 0.54, high], z + 0.27, ICE, 0);
        }
        let bar = if has_arch { spring } else { high - 0.54 };
        self.pen.rect(along, around(bar, 0.055), z + 0.36, bars, 1);
        self.pen.rect(around(x, 0.05), [low, bar - 0.055], z + 0.36, bars, 1);
        self.pen.rect([x - radius - 0.18, x + radius + 0.18], [low - 0.16, low - 0.06], z + 0.33, self.cap, 1);
    }

    /// Изразец с маком или ромашкой. Вдали от него остаётся тёмный прямоугольник.
    fn add_tile(&mut self, [x, y]: [f64; 2], radius: f64, is_poppy: bool, z: f64) {
        let (ground, petal, field, petals, heart) = if is_poppy {
            ([37.0, 116.0, 113.0], [179.0, 64.0, 70.0], [66.0, 145.0, 144.0], 5.0, INK)
        } else {
            ([42.0, 107.0, 92.0], [229.0, 164.0, 58.0], [88.0, 143.0, 129.0], 8.0, WOOD)
        };
        self.pen.rect(around(x, radius), around(y, radius * 0.64), z, ground, 2);
        self.pen.rect(around(x, radius * 0.88), around(y, radius * 0.5), z + 0.075, field, 1);
        let ring = |i: f64, share: f64| {
            let turn = i * 2.0 * PI / petals;
            [x + radius * share * cos(turn), y + radius * share * sin(turn), z + 0.15]
        };
        for i in steps(0.0, petals, 1.0) {
            self.pen.face(&[[x, y, z + 0.15], ring(i - 0.48, 0.26), ring(i, 0.55), ring(i + 0.48, 0.26)], petal, 1);
        }
        self.pen.rect(around(x, radius * 0.15), around(y, radius * 0.15), z + 0.22, heart, 0);
        for sign in [-1.0, 1.0] {
            let u = x + sign * 0.65 * radius;
            let leaf = [
                [u - 0.18 * radius, y - 0.32 * radius, z + 0.16],
                [u, y - 0.34 * radius, z + 0.16],
                [u + 0.18 * radius, y + 0.32 * radius, z + 0.16],
                [u, y + 0.18 * radius, z + 0.16],
            ];
            self.pen.face(&leaf, [160.0, 180.0, 99.0], 0);
        }
    }

    fn add_kudryavtsev(&mut self, passage: f64) -> f64 {
        const GREY: Rgb = [172.0, 169.0, 160.0];
        let (width, height, wall) = (self.width, self.height, self.house.wall);
        let (whole, middle, first) = ([0.0, width], width / 2.0, self.y[1]);
        let door = self.x[self.house.doors[0]];
        for along in [[0.0, door - 1.08], [door + 1.08, passage - 2.0], [passage + 2.0, width]] {
            self.pen.rect(along, [0.0, 0.54], 0.19, GRANITE, 1);
            for y in steps(0.71, first - 0.35, 0.48) {
                self.pen.rect(along, [y, y + 0.056], 0.065, self.shadow, 1);
            }
        }
        self.pen.rect(whole, [first, height], 0.0, wall, 2);
        self.pen.shelf(whole, [first - 0.19, first + 0.09], [0.0, 0.36], GREY, 1);
        for y in steps(first + 0.23, height - 0.5, 0.21) {
            self.pen.rect(whole, [y, y + 0.024], 0.06, shade(wall, 0.89), 0);
        }
        for i in [1, 8] {
            self.add_kudryavtsev_bay(i, GREY);
        }
        for j in 1..6 {
            for i in 0..self.x.len() {
                if j < 5 && [1, 2, 8, 9].contains(&i) {
                    continue;
                }
                let x = self.x[i];
                let frame = if j >= 3 { GREY } else { self.house.trim };
                let look = Look { arch: if i == 5 { 0.42 } else { 0.0 }, frame, ..self.look(0.0) };
                self.add_pane(x, 0.7, [self.y[j] + 0.83, self.y[j + 1] - 0.64], look);
                if j == 2 || j == 4 {
                    self.add_tile([x, self.y[j] + 0.18], 0.69, j == 4, 0.16);
                }
            }
        }
        self.pen.shelf(whole, [height - 0.37, height], [0.0, 0.48], GREY, 1);
        self.add_gable(middle, 4.35, [height, height + 2.56], 0.12, wall, 2);
        self.add_disk([middle, height + 0.31], [1.55, 1.27], 0.23, GREY, 1, 8);
        self.add_disk([middle, height + 0.31], [1.38, 1.1], 0.32, GLASS, 2, 8);
        for x in [middle - 0.55, middle + 0.55] {
            self.pen.rect(around(x, 0.06), [height + 0.31, height + 1.31], 0.41, GREY, 1);
        }
        height + 2.72
    }

    /// Эркер на трёх окнах с балконом наверху.
    fn add_kudryavtsev_bay(&mut self, i: usize, grey: Rgb) {
        const DEPTH: f64 = 1.02;
        let (wall, top) = (self.house.wall, self.y[5]);
        let (u, radius) = ((self.x[i] + self.x[i + 1]) / 2.0, (self.x[i + 1] - self.x[i]) * 0.81);
        let ([a, b], y) = (around(u, radius), self.y[1] + 0.09);
        for ([left, right], [near, far]) in
            [([a, a + 0.66], [0.0, DEPTH]), ([a + 0.66, b - 0.66], [DEPTH, DEPTH]), ([b - 0.66, b], [DEPTH, 0.0])]
        {
            let color = if near == far { wall } else { shade(wall, 0.85) };
            self.pen.face(&[[left, y, near], [right, y, far], [right, top, far], [left, top, near]], color, 2);
        }
        self.pen.face(&[[a, y, 0.0], [b, y, 0.0], [b - 0.66, y, DEPTH], [a + 0.66, y, DEPTH]], self.shadow, 2);
        for j in 1..=4 {
            let heights = [self.y[j] + 0.64, self.y[j + 1] - 0.69];
            for offset in [-0.79, 0.0, 0.79] {
                self.add_pane(u + offset, 0.24, heights, Look { z: DEPTH, arch: 0.0, frame: grey, bars: INK });
            }
            let band = [self.y[j] + 0.17, self.y[j] + 0.32];
            self.pen.rect([a + 0.67, b - 0.67], band, DEPTH + 0.18, [33.0, 119.0, 108.0], 1);
        }
        self.pen.shelf([a + 0.29, b - 0.29], [top - 0.17, top + 0.07], [0.0, 1.34], grey, 2);
        let (left, right) = (a + 0.34, b - 0.34);
        self.pen.rect([left, right], [top + 0.91, top + 1.03], 1.31, INK, 2);
        for k in (0..=12).map(f64::from) {
            let x = left + (right - left) * k / 12.0;
            self.pen.rect(around(x, 0.035), [top + 0.07, top + 0.91], 1.31, INK, 1);
        }
        for x in [left, right] {
            self.pen.side(x, [top + 0.91, top + 1.03], [0.0, 1.31], INK, 1);
        }
    }

    fn add_bremme(&mut self) -> f64 {
        const ROOF: Rgb = [89.0, 101.0, 99.0];
        let FacadeHouse { wall, trim, base, .. } = *self.house;
        let (width, height, middle, y) = (self.width, self.height, self.width / 2.0, self.y[1]);
        let (eave, a) = (height - 1.62, middle - width * 0.214);
        let b = width - a;
        let whole = [0.0, width];
        let siding = shade(wall, 0.96);
        self.pen.rect(whole, [0.0, height], 0.0, siding, 2);
        self.pen.rect(whole, [0.0, 0.68], 0.09, base, 2);
        for v in steps(0.76, eave, 0.22) {
            self.pen.rect(if v < y { whole } else { [a, b] }, [v, v + 0.035], 0.075, shade(siding, 0.83), 0);
        }
        // железные скаты по бокам мансарды, линия крыши прежняя
        for [left, right] in [[0.0, a], [b, width]] {
            self.pen.face(&[[left, y, 0.53], [right, y, 0.53], [right, height, 0.08], [left, height, 0.08]], ROOF, 2);
            for u in steps(left + 0.42, right, 0.81) {
                let seam = [[u, y, 0.61], [u + 0.06, y, 0.61], [u + 0.06, height, 0.16], [u, height, 0.16]];
                self.pen.face(&seam, shade(ROOF, 1.28), 0);
            }
        }
        for i in 0..self.x.len() {
            let x = self.x[i];
            self.add_pane(x, 0.72, [1.13, y - 0.93], Look { bars: ROOF, ..self.look(0.03) });
            self.pen.shelf(around(x, 0.99), [y - 0.75, y - 0.59], [0.0, 0.36], self.cap, 1);
        }
        self.pen.shelf(whole, [y - 0.27, y], [0.0, 0.57], trim, 2);
        for x in [middle - 1.16, middle + 1.16] {
            self.add_pane(x, 0.68, [y + 0.34, eave - 0.34], Look { arch: 0.68, bars: ROOF, ..self.look(0.06) });
        }
        for x in [a + 0.72, b - 0.72] {
            self.add_tile([x, (y + eave) / 2.0], 0.59, x < middle, 0.18);
        }
        for x in [a, b] {
            self.pen.rect(around(x, 0.13), [y, eave], 0.42, trim, 1);
        }
        self.pen.shelf([a - 0.2, b + 0.2], [eave - 0.12, eave + 0.07], [0.0, 0.52], trim, 1);
        self.pen.rect([a, b], [eave + 0.07, height], 0.09, ROOF, 2);
        self.add_gable(middle, middle - a + 0.12, [eave + 0.07, height], 0.19, base, 2);
        self.add_disk([middle, eave + 0.67], [0.48, 0.48], 0.28, trim, 1, 16);
        self.add_disk([middle, eave + 0.67], [0.34, 0.34], 0.36, GLASS, 2, 16);
        height + 0.16
    }

    fn add_pallizen(&mut self) -> f64 {
        const STEP: f64 = 0.39;
        let FacadeHouse { wall, trim, base, .. } = *self.house;
        let (width, height, middle, first) = (self.width, self.height, self.width / 2.0, self.y[1]);
        let a = self.x[2] - 1.74;
        let b = width - a;
        self.pen.rect([0.0, width], [0.0, height], 0.0, wall, 2);
        self.pen.rect([a, b], [0.0, height], STEP, shade(wall, 1.04), 2);
        self.pen.side(a, [0.0, height], [0.0, STEP], base, 2);
        self.pen.side(b, [0.0, height], [STEP, 0.0], base, 2);
        for (along, depth) in [([0.0, a], 0.0), ([a, b], STEP), ([b, width], 0.0)] {
            self.pen.rect(along, [0.0, 0.86], depth + 0.09, [171.0, 157.0, 138.0], 2);
            self.pen.shelf(along, [first - 0.24, first + 0.08], [0.0, depth + 0.3], trim, 1);
            self.pen.shelf(along, [height - 0.28, height], [0.0, depth + 0.38], trim, 2);
        }
        for i in 0..self.x.len() {
            let x = self.x[i];
            let look = self.look(if x > a && x < b { STEP } else { 0.0 });
            self.add_pane(x, 0.86, [1.19, first - 0.77], look);
            if i != 3 && i != 4 {
                self.add_pane(x, 0.88, [first + 0.69, height - 0.89], look);
            }
        }
        for x in [middle - 0.85, middle + 0.85] {
            self.add_pane(x, 0.67, [first + 0.57, height - 1.09], self.look(STEP));
        }
        self.add_gable(middle, 1.93, [height - 0.94, height - 0.48], 0.71, trim, 1);
        let inner = [(self.x[2] + middle) * 0.5, (self.x[5] + middle) * 0.5];
        for x in [a + 0.18, a + 0.71, inner[0], inner[1], b - 0.71, b - 0.18] {
            self.pen.shelf(around(x, 0.17), [first + 0.08, height - 0.28], [STEP, 0.67], trim, 1);
        }
        self.pen.rect([a, b], [height, height + 0.78], 0.34, base, 2);
        self.pen.shelf([a, b], [height + 0.78, height + 0.88], [0.0, 0.45], INK, 1);
        for x in [a + 0.44, middle, b - 0.44] {
            self.add_gable(x, 0.34, [height + 0.88, height + 1.22], 0.39, trim, 1);
        }
        height + 1.38
    }

    fn add_derviz(&mut self) -> f64 {
        const BRICK: Rgb = [159.0, 85.0, 62.0];
        const STONE: Rgb = [189.0, 172.0, 140.0];
        let FacadeHouse { wall, trim, base, .. } = *self.house;
        let (whole, height, y) = ([0.0, self.width], self.height, self.y[1]);
        self.pen.rect(whole, [0.0, y], 0.0, wall, 2);
        self.pen.rect(whole, [y, height], 0.0, BRICK, 2);
        self.pen.rect(whole, [0.0, 0.65], 0.1, STONE, 2);
        for v in steps(0.7, y - 0.34, 0.42) {
            self.pen.rect(whole, [v, v + 0.052], 0.066, base, 1);
        }
        for v in steps(y + 0.16, height - 0.4, 0.16) {
            self.pen.rect(whole, [v, v + 0.03], 0.062, shade(BRICK, 0.81), 0);
        }
        for i in 0..self.x.len() {
            let x = self.x[i];
            if i > 0 {
                self.add_pane(x, 0.71, [1.04, y - 0.6], Look { arch: 0.71, ..self.look(0.0) });
            } else {
                self.pen.rect(around(x, 0.86), [0.1, y - 0.46], 0.14, STONE, 2);
                self.pen.rect(around(x, 0.73), [0.14, y - 0.6], 0.24, WOOD, 2);
                for u in [x - 0.34, x + 0.34] {
                    for v in [0.47, 1.92] {
                        self.pen.rect(around(u, 0.23), [v, v + 1.2], 0.34, shade(WOOD, 0.76), 1);
                    }
                }
            }
            self.add_pane(x, 0.68, [y + 0.82, height - 0.79], Look { frame: wall, ..self.look(0.0) });
            self.pen.rect(around(x, 0.96), [height - 0.69, height - 0.54], 0.29, trim, 1);
        }
        self.pen.shelf(whole, [y - 0.19, y + 0.08], [0.0, 0.28], trim, 1);
        self.pen.shelf(whole, [height - 0.39, height], [0.0, 0.41], trim, 2);
        height
    }

    fn add_masonry(&mut self) {
        let FacadeHouse { wall, base, .. } = *self.house;
        for (i, y) in steps(0.71, self.height - 0.44, 0.19).enumerate() {
            if self.y.iter().any(|level| (level - y).abs() < 0.24) {
                continue;
            }
            let color = shade(if y < self.y[1] { base } else { wall }, 0.84);
            self.pen.rect([0.0, self.width], [y, y + 0.041], 0.055, color, if i % 2 == 1 { 0 } else { 1 });
        }
    }

    fn add_style_cues(&mut self) {
        let (width, height, trim) = (self.width, self.height, self.house.trim);
        match self.house.pattern {
            Pattern::ArtNouveau => {
                for i in 0..self.x.len() {
                    let x = self.x[i];
                    let radius = f64::min(0.59, self.x.get(i + 1).unwrap_or(&width) - x).min(x);
                    let y = height - (height - self.y[self.y.len() - 2]) * 0.23;
                    self.add_disk([x, y], [radius, 0.21], 0.23, shade(self.house.base, 0.81), 1, 8);
                }
            }
            Pattern::Eclectic | Pattern::StalinistNeoclassicism => {
                let (high, step) = (self.y[2], self.y[2] - self.y[1]);
                for x in &self.x {
                    self.pen.rect(around(*x, 0.91), [high - step * 0.16, high - step * 0.12], 0.32, self.cap, 1);
                }
                if self.house.pattern == Pattern::StalinistNeoclassicism {
                    self.pen.shelf([0.0, width], [height - 0.67, height - 0.55], [0.0, 0.24], trim, 1);
                }
            }
            _ => {}
        }
    }
}
