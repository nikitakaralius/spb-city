use shared::geometry::Rgb;

use super::{Front, street};
use crate::facades::catalog::{FacadeHouse, HarbourStyle, StreetStyle, Surface};
use crate::facades::pen::{Emit, Pen, around, shade, steps};

/// Полки гавани отступают от стены, чтобы не мерцать.
const BACK: f64 = 0.01;

/// Дома у Гавани: рядовой дом, поверх которого рисунок по стилю.
pub(super) fn paint(front: &Front<'_>, street: &StreetStyle, style: HarbourStyle, emit: Emit<'_>) -> f64 {
    use HarbourStyle::{Bay, Colour, End, Industrial, Modern, Podium, Retail, Ribbon, Tall};
    let house = front.house;
    let has_own_windows =
        matches!(style, Modern | Colour | Retail | Industrial | Ribbon | Podium | Bay | End | Tall) && house.doors.is_empty();
    let axes = if has_own_windows { Vec::new() } else { house.x.clone() };
    let shell = FacadeHouse { surface: Surface::Render, x: axes, ..house.clone() };
    street::paint(&Front { house: &shell, ..*front }, street, emit);
    let (dark, light) = (shade(house.base, 0.74), shade(house.trim, 1.08));
    let mut harbour = Harbour {
        pen: Pen::new(emit, |low, high| high - low > 0.025, light, dark),
        house,
        style,
        width: front.width,
        height: front.height,
        x: front.axes(),
        y: front.floors(),
        dark,
        light,
        face: shade(house.wall, 1.09),
    };
    if style == End {
        harbour.add_quiet_side();
    } else if has_own_windows {
        let gate = front.passage.map(|center| [center, if street.is_narrow { 1.2 } else { 1.8 }]);
        harbour.add_frame();
        harbour.add_windows(gate);
    } else {
        harbour.add_overlay();
    }
    front.height
}

struct Harbour<'a> {
    pen: Pen<'a>,
    house: &'a FacadeHouse,
    style: HarbourStyle,
    width: f64,
    height: f64,
    x: Vec<f64>,
    y: Vec<f64>,
    dark: Rgb,
    light: Rgb,
    face: Rgb,
}

impl Harbour<'_> {
    fn is(&self, style: HarbourStyle) -> bool {
        self.style == style
    }

    fn is_modern(&self) -> bool {
        matches!(self.style, HarbourStyle::Modern | HarbourStyle::Colour | HarbourStyle::Retail)
    }

    fn is_last(&self, floor: usize) -> bool {
        floor + 2 == self.y.len()
    }

    fn add_course(&mut self, along: [f64; 2], heights: [f64; 2], z: f64, color: Rgb, detail: u8) {
        self.pen.shelf(along, heights, [BACK, z], color, detail);
    }

    fn add_quiet_side(&mut self) {
        let (first, height) = (self.y[1], self.height);
        for pair in self.x.windows(2) {
            let x = (pair[1] + pair[0]) / 2.0;
            self.pen.rect(around(x, 0.04), [first + 0.09, height - 0.5], 0.085, shade(self.house.wall, 0.89), 0);
        }
        for x in [0.32, self.width - 0.64] {
            self.add_course([x, x + 0.32], [first + 0.11, height - 0.49], 0.17, self.face, 1);
        }
    }

    /// Эркер и пилоны.
    fn add_frame(&mut self) {
        let FacadeHouse { trim, base, .. } = *self.house;
        let (width, face) = (self.width, self.face);
        let (is_podium, is_factory) = (self.is(HarbourStyle::Podium), self.is(HarbourStyle::Industrial));
        let pitch = width / self.x.len() as f64;
        let (first, last) = (self.y[1], self.height - 0.54);
        if self.is(HarbourStyle::Bay) {
            let whole = [pitch, width - pitch];
            self.add_course([pitch * 1.12, width - pitch * 1.12], [first + 0.34, last - 0.15], 0.72, face, 2);
            self.add_course(whole, [first + 0.08, first + 0.34], 0.86, trim, 1);
            self.add_course(whole, [last - 0.2, last], 0.87, trim, 1);
        }
        if !(is_podium || is_factory || self.is_modern()) {
            return;
        }
        for i in 0..=self.x.len() {
            let x = i as f64 * pitch;
            let radius = match () {
                () if is_podium => 0.36,
                () if is_factory => 0.18,
                () => 0.09,
            };
            let along = [f64::max(0.0, x - radius), width.min(x + radius)];
            if is_podium {
                self.add_course(along, [0.12, first * 0.8], 0.32, face, 1);
                self.add_course(along, [first + 0.09, last], 0.21, trim, 1);
            } else if is_factory || i % 3 == 0 {
                self.add_course(along, [first + 0.1, last], 0.18, if is_factory { base } else { trim }, 1);
            }
        }
    }

    fn add_windows(&mut self, gate: Option<[f64; 2]>) {
        let FacadeHouse { wall, base, .. } = *self.house;
        for j in 0..self.y.len() - 1 {
            let (floor, step) = (self.y[j], self.y[j + 1] - self.y[j]);
            let low = match self.style {
                HarbourStyle::Retail if j == 0 => 0.07,
                _ if self.is_modern() => 0.13,
                HarbourStyle::Industrial => 0.19,
                _ => 0.23,
            };
            let (low, high) = (floor + step * low, floor + step * if j > 0 { 0.81 } else { 0.765 });
            if self.is(HarbourStyle::Ribbon) {
                let along = [0.24, self.width - 0.24];
                self.pen.rect(along, [low - 0.07, high + 0.07], 0.08, shade(wall, 0.68), 1);
            }
            if self.is(HarbourStyle::Podium) {
                for y in steps(if j > 0 { floor + 0.1 } else { 0.7 }, high, 0.57) {
                    let color = shade(if j > 0 { wall } else { base }, 0.8);
                    self.pen.rect([0.0, self.width], [y, y + 0.056], 0.075, color, 0);
                }
            }
            for i in 0..self.x.len() {
                self.add_window([i, j], [low, high], gate);
            }
        }
    }

    fn add_window(&mut self, [i, j]: [usize; 2], [low, high]: [f64; 2], gate: Option<[f64; 2]>) {
        let FacadeHouse { wall, trim, .. } = *self.house;
        let (x, pitch, floor) = (self.x[i], self.width / self.x.len() as f64, self.y[j]);
        let (is_podium, is_factory) = (self.is(HarbourStyle::Podium), self.is(HarbourStyle::Industrial));
        let (is_bay, is_shop) = (self.is(HarbourStyle::Bay), self.is(HarbourStyle::Retail) && j == 0);
        let is_center = is_bay && j > 0 && i > 0 && i + 1 < self.x.len();
        let z = if is_center { 0.72 } else { 0.0 };
        let clearance = match gate {
            Some([center, radius]) if j == 0 => (x - center).abs() - radius - 0.36,
            _ => f64::INFINITY,
        };
        let share = match self.style {
            _ if is_shop => 0.45,
            HarbourStyle::Industrial => 0.367,
            HarbourStyle::Ribbon => 0.41,
            HarbourStyle::Podium => 0.32,
            _ if self.is_modern() => 0.337,
            _ => 0.3,
        };
        let radius = (pitch * share).min(clearance);
        if radius < 0.34 {
            return;
        }
        let [a, b] = around(x, radius);
        let level = j as f64;
        let glass = match () {
            () if is_shop => [53.0, 79.0, 88.0],
            () if is_factory => [66.0, 82.0, 84.0],
            () => [51.0 + level * 2.0, 69.0 + level * 3.0, 80.0 + level * 3.0],
        };
        if self.is(HarbourStyle::Colour) && j > 0 {
            let accents = [[203.0, 117.0, 72.0], [80.0, 138.0, 150.0], [232.0, 188.0, 109.0], self.face];
            let top = self.y[j + 1] - if self.is_last(j) { 0.49 } else { 0.2 };
            self.pen.rect(around(x, pitch * 0.46), [floor + 0.1, top], 0.08, accents[(i + j / 3) % 4], 1);
        }
        let jamb = shade(trim, 0.95);
        let frame = if is_factory { self.dark } else { jamb };
        self.pen.rect([a - 0.09, b + 0.09], [low - 0.1, high + 0.1], z + 0.13, frame, 1);
        self.pen.rect([a, b], [low, high], z + 0.19, glass, 2);
        self.pen.rect([a, b], [high - (high - low) * 0.27, high - 0.065], z + 0.25, [98.0, 130.0, 142.0], 0);
        self.pen.rect(around(x, 0.04), [low, high], z + 0.3, jamb, 1);
        if is_factory || is_podium {
            for side in [-0.5, 0.5] {
                self.pen.rect(around(x + radius * side, 0.035), [low, high], 0.3, jamb, 0);
            }
        }
        if is_factory || is_bay {
            let bar = high - (high - low) * 0.32;
            self.pen.rect([a, b], [bar, bar + 0.08], z + 0.29, jamb, 0);
        }
        if self.is_modern() && j > 0 {
            self.pen.rect([a, b], [floor + 0.075, low - 0.1], 0.15, shade(wall, 0.78), 0);
        }
        if is_center {
            self.pen.rect([a - 0.15, b + 0.15], [low - 0.17, low - 0.07], z + 0.34, self.light, 1);
        }
    }

    fn add_overlay(&mut self) {
        match self.style {
            HarbourStyle::Classic | HarbourStyle::Cornice => self.add_cornice(),
            HarbourStyle::Nouveau | HarbourStyle::Tiles => self.add_panels(),
            HarbourStyle::Brick | HarbourStyle::Cladding => self.add_masonry(),
            _ => {}
        }
    }

    fn add_cornice(&mut self) {
        let (whole, height, face) = ([0.0, self.width], self.height, self.face);
        self.add_course(whole, [height - 0.56, height - 0.44], 0.23, face, 1);
        self.pen.rect(whole, [height - 0.63, height - 0.56], 0.1, self.dark, 0);
        if self.is(HarbourStyle::Classic) && self.y.len() > 3 {
            for x in [0.12, self.width - 0.46] {
                self.add_course([x, x + 0.34], [self.y[1] + 0.15, height - 0.8], 0.17, face, 1);
                self.add_course([x - 0.075, x + 0.415], [height - 0.8, height - 0.66], 0.24, self.house.trim, 0);
            }
        }
    }

    /// Панели под окнами, у изразцовых домов ещё и простенки.
    fn add_panels(&mut self) {
        let wall = self.house.wall;
        for j in 1..self.y.len() - 2 {
            let y = self.y[j + 1];
            let step = y - self.y[j];
            for i in 0..self.x.len() {
                let x = self.x[i];
                let before = if i > 0 { self.x[i - 1] } else { 0.0 };
                let after = self.x.get(i + 1).unwrap_or(&self.width);
                let radius = f64::min(0.59, (x - before) * 0.28).min((after - x) * 0.28);
                let low = y - step * 0.23;
                self.pen.rect(around(x, radius), [low + 0.14, y - 0.2], 0.105, self.face, 1);
                self.pen.rect(around(x, radius * 0.69), [low + 0.21, y - 0.28], 0.17, shade(wall, 0.91), 0);
            }
        }
        if !self.is(HarbourStyle::Tiles) {
            return;
        }
        for i in 1..self.x.len() {
            let x = (self.x[i] + self.x[i - 1]) / 2.0;
            for j in 1..self.y.len() - 1 {
                let (low, high) = (self.y[j] + 0.11, self.y[j + 1] - if self.is_last(j) { 0.5 } else { 0.2 });
                self.pen.rect(around(x, 0.21), [low, high], 0.09, shade(wall, 0.86), 1);
                for y in steps(low + 0.08, high - 0.33, 0.39) {
                    self.pen.rect(around(x, 0.16), [y, y + 0.31], 0.16, self.face, 0);
                }
            }
        }
    }

    /// Крупные швы: вершины лежат на сетке в 5 см, тонкие пропали бы.
    fn add_masonry(&mut self) {
        let step = if self.is(HarbourStyle::Cladding) { 0.65 } else { 0.37 };
        for j in 1..self.y.len() - 1 {
            let high = self.y[j + 1] - if self.is_last(j) { 0.47 } else { 0.19 };
            for y in steps(self.y[j] + 0.18, high - 0.06, step) {
                self.pen.rect([0.0, self.width], [y, y + 0.054], 0.065, shade(self.house.wall, 0.88), 0);
            }
        }
    }
}
