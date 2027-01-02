use std::f64::consts::PI;

use shared::geometry::Rgb;
use shared::js::{cos, round, sin};

use crate::facades::catalog::{CornerHouse, CornerKind, CornerPart};
use crate::facades::pen::{Emit, Pen, Point, arc_from_left, around, shade, steps};

const WOOD: Rgb = [83.0, 61.0, 44.0];
const INK: Rgb = [50.0, 48.0, 44.0];
const GLASS: Rgb = [51.0, 70.0, 79.0];
/// Половина ширины проезда и высота, с которой он больше не мешает.
const GATE: f64 = 1.87;
const GATE_TOP: f64 = 4.07;

/// Угловой дом, обмеренный по чертежам: банк, дом Вавельберга, дома Боссе, Чаплиных, Маковкиной.
pub(in crate::facades) fn paint_corner(house: &CornerHouse, [width, height]: [f64; 2], passage: Option<f64>, emit: Emit<'_>) -> f64 {
    let dark = shade(house.base, 0.69);
    let mut corner = Corner {
        pen: Pen::new(emit, |low, high| low + 0.008 < high, house.trim, dark),
        house,
        width,
        height,
        passage,
        eave: house.levels[house.levels.len() - 1],
        dark,
        stone: shade(house.trim, 0.83),
    };
    corner.add_walls();
    corner.add_mezzanine();
    corner.add_passage();
    corner.add_courses();
    for (j, row) in house.axes.iter().enumerate() {
        for i in 0..row.len() {
            corner.add_window(i, j);
        }
    }
    corner.add_crown()
}

struct Corner<'a> {
    pen: Pen<'a>,
    house: &'a CornerHouse,
    width: f64,
    height: f64,
    passage: Option<f64>,
    /// Верх стены, выше крыша.
    eave: f64,
    dark: Rgb,
    stone: Rgb,
}

#[derive(Clone, Copy)]
struct Pane {
    x: f64,
    radius: f64,
    low: f64,
    high: f64,
    arch: f64,
    is_door: bool,
    has_side_bars: bool,
}

impl Corner<'_> {
    fn is(&self, kind: CornerKind) -> bool {
        self.house.kind == kind
    }

    fn is_part(&self, part: CornerPart) -> bool {
        self.house.part == part
    }

    /// Дом Маковкиной со стороны проспекта.
    fn is_avenue(&self) -> bool {
        self.is(CornerKind::Mak) && self.is_part(CornerPart::NewSide)
    }

    fn level(&self, floor: usize) -> f64 {
        self.house.levels[floor]
    }

    fn add_ledge(&mut self, along: [f64; 2], heights: [f64; 2], z: f64, color: Rgb) {
        self.pen.slab(along, heights, [0.0, z], color, 1);
    }

    fn add_arch(&mut self, center: [f64; 2], radii: [f64; 2], z: f64, color: Rgb, detail: u8) {
        let point = |i: u32| arc_from_left(center, radii, z, f64::from(i) * PI / 8.0);
        for i in 0..4 {
            let mut face = vec![point(i), point(8 - i), point(7 - i)];
            if i < 3 {
                face.push(point(i + 1));
            }
            self.pen.face(&face, color, detail);
        }
    }

    fn add_peak(&mut self, [x, y]: [f64; 2], radius: f64, rise: f64, z: f64, color: Rgb, detail: u8) {
        self.pen.face(&[[x - radius, y, z], [x + radius, y, z], [x, y + rise, z]], color, detail);
    }

    fn add_band(&mut self, heights: [f64; 2], z: f64, color: Rgb, detail: u8) {
        let gap = self.passage.filter(|_| heights[0] < GATE_TOP).map(|center| around(center, GATE));
        self.pen.rect_around(gap, [0.0, self.width], heights, z, color, detail);
    }

    fn add_walls(&mut self) {
        let CornerHouse { wall, base, kind, .. } = *self.house;
        let whole = [0.0, self.width];
        let first = self.level(1);
        self.add_band([0.0, first], 0.0, if kind == CornerKind::Waw { wall } else { base }, 2);
        let has_high_base = matches!(kind, CornerKind::Bank | CornerKind::Chap);
        if has_high_base {
            self.pen.rect(whole, [first, self.level(2)], 0.0, base, 2);
        }
        let low = if has_high_base { self.level(2) } else { first };
        let high = if kind == CornerKind::Bosse { self.level(3) } else { self.eave };
        self.pen.rect(whole, [low, high], 0.0, wall, 2);
    }

    /// Мезонин на три окна, скаты по бокам утоплены.
    fn add_mezzanine(&mut self) {
        if !self.is(CornerKind::Bosse) {
            return;
        }
        let CornerHouse { wall, trim, cap, .. } = *self.house;
        let [[a, near], [b, far]] = cap.expect("у дома Боссе обмерен мезонин");
        let (width, height, low, high) = (self.width, self.height, self.level(3), self.eave);
        self.pen.face(&[[a, low, near], [b, low, far], [b, high, far], [a, high, near]], wall, 2);
        self.pen.face(&[[a, low, 0.0], [b, low, 0.0], [b, low, far], [a, low, near]], wall, 1);
        for [x, u] in [[0.0, a], [b, width]] {
            self.pen.face(&[[x, low, 0.0], [u, low, 0.0], [u, height, -0.5], [x, height, -0.5]], [93.0, 101.0, 107.0], 2);
        }
        self.add_ledge([a - 0.16, b + 0.16], [high - 0.16, high], 0.41, trim);
        self.add_arch([(a + b) * 0.5, high], [(b - a) * 0.53, 1.48], 0.13, trim, 2);
        self.add_arch([(a + b) * 0.5, high], [(b - a) * 0.46, 1.21], 0.21, wall, 1);
        for x in [width * 0.2, width * 0.8] {
            self.add_peak([x, low], 4.7, 1.62, 0.16, trim, 2);
            self.add_peak([x, low + 0.15], 3.8, 1.19, 0.25, wall, 1);
        }
    }

    fn add_passage(&mut self) {
        const BACK: f64 = -0.45;
        const FRONT: f64 = 0.19;
        let Some(center) = self.passage else { return };
        let CornerHouse { base, trim, .. } = *self.house;
        let [left, right] = around(center, GATE);
        let jambs = [(left, [left - 0.18, left]), (right, [right, right + 0.18])];
        if self.is(CornerKind::Union) {
            const TOP: f64 = 4.12;
            self.pen.rect([left, right], [TOP, self.level(1)], 0.0, base, 2);
            self.pen.rect([left - 0.16, right + 0.16], [TOP, 4.29], FRONT, trim, 1);
            self.pen.underside([left, right], TOP, [BACK, FRONT], self.dark, 1);
            for (x, jamb) in jambs {
                self.pen.rect(jamb, [0.0, TOP], FRONT, trim, 1);
                self.pen.side(x, [0.0, TOP], [BACK, FRONT], self.dark, 1);
            }
            return;
        }
        // хорды описаны вокруг арки с запасом на сетку вершин в 5 см
        let step = PI / 10.0;
        let point = |i: u32, border: f64, z: f64| -> Point {
            let turn = step * (f64::from(i) - 0.5);
            let scale = 1.0 / cos(step / 2.0);
            [center - (GATE + border) * cos(turn) * scale, 3.0 + (1.0 + border) * sin(turn) * scale, z]
        };
        let first = self.level(1);
        for i in 1..10 {
            let (a, b) = (point(i, 0.0, 0.0), point(i + 1, 0.0, 0.0));
            self.pen.face(&[a, b, [b[0], first, 0.0], [a[0], first, 0.0]], base, 2);
            let rim = [point(i, 0.0, FRONT), point(i + 1, 0.0, FRONT), point(i + 1, 0.18, FRONT), point(i, 0.18, FRONT)];
            self.pen.face(&rim, trim, 1);
            let vault = [point(i, 0.0, BACK), point(i + 1, 0.0, BACK), point(i + 1, 0.0, FRONT), point(i, 0.0, FRONT)];
            self.pen.face(&vault, self.dark, 1);
        }
        let sill = point(1, 0.0, 0.0)[1];
        for ((x, jamb), depths) in jambs.into_iter().zip([[FRONT, BACK], [BACK, FRONT]]) {
            self.pen.side(x, [0.0, sill], depths, self.dark, 1);
            self.pen.rect(jamb, [0.0, sill], FRONT, trim, 1);
        }
    }

    /// Тяга: за края стены уходит ровно настолько, чтобы сомкнуться с соседней.
    fn add_course(&mut self, [low, high]: [f64; 2], depth: f64, color: Rgb) {
        let CornerHouse { trim, returns, .. } = *self.house;
        let width = self.width;
        let (a, b) = (returns[0] * depth, width + returns[1] * depth);
        self.pen.rect([a, b], [low, high], depth, color, 1);
        self.pen.face(&[[0.0, low, 0.0], [width, low, 0.0], [b, low, depth], [a, low, depth]], self.dark, 1);
        if !self.is(CornerKind::Mak) || depth != 0.11 {
            self.pen.face(&[[a, high, depth], [b, high, depth], [width, high, 0.0], [0.0, high, 0.0]], trim, 1);
        }
    }

    fn add_courses(&mut self) {
        let CornerHouse { trim, returns, .. } = *self.house;
        let (width, eave, second) = (self.width, self.eave, self.level(2));
        let is_makovkina = self.is(CornerKind::Mak);
        if is_makovkina {
            self.add_course([0.02, 0.52], 0.08, self.dark);
        } else {
            self.add_band([0.02, 0.52], 0.06, self.dark, 1);
        }
        self.add_rustication();
        for &[low, high, depth] in &self.house.profile.courses {
            self.add_course([low, high], depth, if is_makovkina && depth == 0.11 { self.stone } else { trim });
        }
        if is_makovkina {
            let (left, right) = (-0.5 * returns[0], width - 0.5 * returns[1]);
            let flashing = [[0.0, eave, 0.0], [width, eave, 0.0], [right, self.height, -0.5], [left, self.height, -0.5]];
            self.pen.face(&flashing, [104.0, 105.0, 101.0], 2);
        } else {
            self.pen.rect([0.0, width], [second - 0.26, second - 0.08], 0.12, self.dark, 1);
            self.pen.rect([0.0, width], [second - 0.08, second + 0.11], 0.25, trim, 1);
        }
    }

    fn add_rustication(&mut self) {
        let CornerHouse { wall, base, returns, .. } = *self.house;
        let (width, first, second) = (self.width, self.level(1), self.level(2));
        match self.house.kind {
            CornerKind::Union => {
                for y in steps(0.81, self.eave - 0.35, 0.42) {
                    if self.house.levels.iter().any(|level| (level - y).abs() < 0.27) {
                        continue;
                    }
                    if y < first {
                        self.add_band([y, y + 0.07], 0.07, shade(base, 0.83), 0);
                    } else {
                        self.pen.rect([0.0, width * 0.16], [y, y + 0.07], 0.07, base, 0);
                        self.pen.rect([width * 0.848, width], [y, y + 0.07], 0.07, base, 0);
                    }
                }
            }
            CornerKind::Bosse => {
                for y in steps(first + 0.36, second - 0.36, 0.42) {
                    self.pen.rect([0.0, width], [y, y + 0.069], 0.07, shade(wall, 0.83), 0);
                }
            }
            CornerKind::Mak => {
                const Z: f64 = 0.065;
                let mut is_shifted = false;
                for y in steps(first + 0.45, second - 0.37, 0.49) {
                    if (y - first).abs() < 0.24 {
                        continue;
                    }
                    is_shifted = !is_shifted;
                    self.pen.rect([returns[0] * Z, width + returns[1] * Z], [y, y + 0.065], Z, base, 0);
                    for x in steps(if is_shifted { 0.59 } else { 1.18 }, width - 0.1, 1.18) {
                        self.pen.rect([x, x + 0.061], [y - 0.42, y], Z, base, 0);
                    }
                }
            }
            CornerKind::Chap | CornerKind::Bank => {
                let step = if self.is(CornerKind::Chap) { 0.45 } else { 0.49 };
                for y in steps(0.74, second - 0.37, step) {
                    if (y - first).abs() >= 0.24 {
                        self.add_band([y, y + 0.065], 0.065, shade(base, 0.83), 0);
                    }
                }
            }
            CornerKind::Waw => {}
        }
    }

    fn add_column(&mut self, x: f64, [low, high]: [f64; 2], radius: f64, z: f64, color: Rgb) {
        let point = |i: u32, y: f64| {
            let turn = f64::from(i) * PI / 6.0;
            [x - radius * cos(turn), y, z + radius * sin(turn)]
        };
        for i in 0..6 {
            let color = if i < 2 { shade(color, 0.83) } else { color };
            self.pen.face(&[point(i, low), point(i + 1, low), point(i + 1, high), point(i, high)], color, 1);
        }
        for y in [low, high - 0.19] {
            self.add_ledge([x - radius - 0.096, x + radius + 0.096], [y, y + 0.19], z + radius + 0.08, self.house.trim);
        }
        if self.is(CornerKind::Waw) {
            for y in steps(low + 0.4, high - 0.3, 0.54) {
                self.pen.rect([x - radius - 0.035, x + radius + 0.035], [y, y + 0.105], z + radius + 0.076, self.stone, 0);
            }
        }
    }

    /// Балкон, прямой или со скруглёнными боками.
    fn add_balcony(&mut self, [a, b]: [f64; 2], y: f64, is_rounded: bool) {
        const DEPTH: f64 = 1.09;
        let trim = self.house.trim;
        let outline = if is_rounded {
            vec![[a, 0.15], [a + 0.12, 0.7], [a + 0.5, DEPTH], [b - 0.5, DEPTH], [b - 0.12, 0.7], [b, 0.15]]
        } else {
            vec![[a, DEPTH], [b, DEPTH]]
        };
        for pair in outline.windows(2) {
            let ([x, near], [u, far]) = (pair[0], pair[1]);
            for ([low, high], color) in [([y - 0.17, y], trim), ([y + 0.83, y + 0.92], INK)] {
                self.pen.face(&[[x, low, near], [u, low, far], [u, high, far], [x, high, near]], color, 1);
            }
            let low = y - 0.17;
            self.pen.face(&[[x, low, 0.0], [u, low, 0.0], [u, low, far], [x, low, near]], self.dark, 1);
            self.pen.face(&[[x, y, near], [u, y, far], [u, y, 0.0], [x, y, 0.0]], trim, 1);
            let count = f64::max(1.0, round((u - x) / 0.18));
            let post = |share: f64, y: f64| [x + (u - x) * share, y, near + (far - near) * share];
            for j in steps(0.0, count, 1.0) {
                let (from, to) = (j / count, (j + 0.36) / count);
                let detail = if j % 3.0 == 0.0 { 1 } else { 0 };
                self.pen.face(&[post(from, y), post(to, y), post(to, y + 0.83), post(from, y + 0.83)], INK, detail);
            }
        }
        for u in [a + 0.35, b - 0.35] {
            let (low, high) = (y - 0.78, y - 0.175);
            let bracket = [[u - 0.114, low, 0.13], [u + 0.114, low, 0.13], [u + 0.114, high, 0.84], [u - 0.114, high, 0.84]];
            self.pen.face(&bracket, self.stone, 1);
        }
    }

    fn add_pane(&mut self, pane: Pane) {
        let Pane { x, radius, low, high, arch, is_door, has_side_bars } = pane;
        let trim = self.house.trim;
        let (is_makovkina, is_avenue) = (self.is(CornerKind::Mak), self.is_avenue());
        let has_arch = arch != 0.0;
        let color = match () {
            () if !is_door => GLASS,
            () if is_makovkina && !is_avenue => [69.0, 67.0, 61.0],
            () => [70.0, 57.0, 46.0],
        };
        let spring = high - arch;
        let along = around(x, radius);
        let frame = [x - radius - 0.11, x + radius + 0.11];
        let sill = [x - radius - 0.15, x + radius + 0.15];
        self.pen.rect(frame, [low - 0.06, spring + if has_arch { 0.0 } else { 0.1 }], 0.15, trim, 1);
        self.pen.rect(along, [low, spring], 0.23, color, 2);
        let light = low + (high - low) * 0.41;
        if is_door && is_avenue {
            self.pen.rect([x - radius + 0.09, x + radius - 0.09], [light, spring - 0.09], 0.31, GLASS, 1);
        }
        if has_arch {
            self.add_arch([x, spring], [radius + 0.11, arch + 0.11], 0.15, trim, 1);
            self.add_arch([x, spring], [radius, arch], 0.23, color, 2);
        }
        if is_makovkina {
            if !is_door || is_avenue {
                let (low, bars): (f64, &[f64]) = if is_door { (light, &[0.55]) } else { (low, &[0.34, 0.69]) };
                self.pen.rect(around(x, 0.042), [low, spring], 0.4, WOOD, 0);
                for share in bars {
                    let y = low + (spring - low) * share;
                    self.pen.rect([x - radius, x - 0.042], [y, y + 0.073], 0.4, WOOD, 0);
                    self.pen.rect([x + 0.042, x + radius], [y, y + 0.073], 0.4, WOOD, 0);
                }
            }
        } else {
            let bar = if has_arch { spring - 0.09 } else { low + (spring - low) * 0.71 };
            self.pen.rect(along, [bar, bar + 0.076], 0.31, self.stone, 0);
            self.pen.rect(around(x, 0.037), [low, bar], 0.31, self.stone, 0);
            if has_side_bars {
                for side in [-1.0, 1.0] {
                    self.pen.rect(around(x + side * radius * 0.58, 0.036), [low, spring], 0.31, self.stone, 0);
                }
            }
        }
        if !is_door {
            self.pen.rect(sill, [low - 0.13, low - 0.05], 0.32, trim, 1);
        }
    }

    /// Вход на этой оси: его точное место в долях ширины.
    fn door_at(&self, i: usize, j: usize) -> Option<f64> {
        if j > 0 {
            return None;
        }
        let axes = &self.house.axes[0];
        if self.is(CornerKind::Mak) {
            return self.house.doors.contains(&i).then(|| axes[i]);
        }
        let nearest =
            |entry: f64| (0..axes.len()).fold(0, |best, i| if (entry - axes[i]).abs() < (entry - axes[best]).abs() { i } else { best });
        let mut entries = self.house.entries.iter().copied().filter(|&entry| entry > 0.04 && entry < 0.96);
        entries.find(|&entry| nearest(entry) == i)
    }

    fn add_window(&mut self, i: usize, j: usize) {
        let CornerHouse { kind, part, wall, trim, .. } = *self.house;
        let (width, row) = (self.width, &self.house.axes[j]);
        let (floor, step) = (self.level(j), self.level(j + 1) - self.level(j));
        let door = self.door_at(i, j);
        let x = width * door.unwrap_or(row[i]);
        let before = if i > 0 { row[i - 1] * width } else { -x };
        let after = row.get(i + 1).map_or(2.0 * width - x, |next| next * width);
        let half = (x - before).min(after - x);
        let margin = match self.passage {
            Some(center) if j == 0 => (x - center).abs() - 2.11,
            _ => f64::INFINITY,
        };
        let is_waw = kind == CornerKind::Waw;
        let is_rich = (kind == CornerKind::Bank && j < 2) || (kind == CornerKind::Bosse && j == 0);
        let share = match () {
            () if is_rich => 0.357,
            () if is_waw => 0.307,
            () => 0.271,
        };
        let radius = margin.min(half * share).min(if is_waw { 1.32 } else { 1.39 });
        if radius < 0.34 {
            return;
        }
        let is_bay = kind == CornerKind::Union && j > 0 && i + 1 == row.len();
        if is_bay && j < 3 {
            return;
        }
        let is_corner = part == CornerPart::Corner;
        let is_lobby = is_waw && j == 0 && ((is_corner && (1..=3).contains(&i)) || (part == CornerPart::South && i == 0));
        let is_terrace = (is_waw && j == 3 && part == CornerPart::North && i == 5)
            || (is_corner && j == 1 && i > 0 && i < 4)
            || (self.is_avenue() && j == 1 && self.house.balconies.iter().any(|[a, b]| 2 * i == a + b))
            || (kind == CornerKind::Chap && part != CornerPart::Chamfer && j == 2 && 2 * i + 1 == row.len())
            || is_bay;
        let is_door = door.is_some() || is_terrace || is_lobby;
        let low = floor + if is_door { 0.12 } else { step * 0.2 };
        let high = floor + step * if j > 0 { 0.776 } else { 0.742 };
        let has_arch = (is_waw && j < 2) || (kind == CornerKind::Bank && j == 1);
        let arch = if has_arch { (radius * 0.85).min(step * 0.29) } else { 0.0 };
        let pane = Pane { x, radius, low, high, arch, is_door, has_side_bars: is_rich };
        if kind == CornerKind::Mak && self.house.blind_axes.contains(&i) {
            self.pen.rect([x - radius - 0.11, x + radius + 0.11], [low - 0.06, high + 0.1], 0.15, trim, 1);
            self.pen.rect(around(x, radius), [low, high], 0.23, wall, 2);
        } else if is_waw && part == CornerPart::South && j >= 3 {
            for side in [-1.0, 1.0] {
                let (x, radius) = (x + side * radius * 0.566, radius * 0.38);
                self.add_pane(Pane { x, radius, arch: 0.0, is_door: false, has_side_bars: false, ..pane });
            }
        } else {
            self.add_pane(pane);
        }
        self.add_window_trim([i, j], pane, half, door.is_some());
    }

    fn add_window_trim(&mut self, [i, j]: [usize; 2], pane: Pane, half: f64, is_entry: bool) {
        let Pane { x, radius, low, high, .. } = pane;
        let (trim, stone, row) = (self.house.trim, self.stone, &self.house.axes[j]);
        let widened = |margin: f64| [x - radius - margin, x + radius + margin];
        match self.house.kind {
            CornerKind::Bosse if j == 2 => {
                self.pen.rect(widened(0.17), [high + 0.11, high + 0.26], 0.25, trim, 1);
                self.pen.rect(around(x, 0.18), [high - 0.06, high + 0.31], 0.35, trim, 0);
                for side in [-1.0, 1.0] {
                    let v = x + side * (radius + 0.18);
                    self.pen.rect(around(v, 0.058), [low - 0.1, high + 0.27], 0.25, trim, 0);
                }
            }
            CornerKind::Union if (1..3).contains(&j) && i >= 1 && i + 2 < row.len() => {
                let v = self.width * (row[i] + row[i + 1]) / 2.0;
                let next = self.level(j + 1);
                self.pen.rect(around(v, 0.126), [self.level(j) + 0.19, next - 0.17], 0.13, trim, 1);
                self.pen.rect(around(v, 0.183), [next - 0.32, next - 0.15], 0.23, trim, 1);
                self.pen.rect(around(x, radius), [low - 0.51, low - 0.28], 0.12, stone, 0);
            }
            CornerKind::Mak if j == 0 && !is_entry => {
                self.pen.rect(around(x, radius), [0.59, low - 0.21], 0.14, stone, 0);
            }
            CornerKind::Mak if j == 1 => self.pen.rect(widened(0.1), [high + 0.13, high + 0.25], 0.22, trim, 0),
            CornerKind::Chap if j == 2 && !self.is_part(CornerPart::Chamfer) => {
                self.pen.rect(widened(0.2), [high + 0.12, high + 0.26], 0.25, trim, 1);
                if i % 2 == 0 {
                    self.add_peak([x, high + 0.26], radius + 0.22, 0.31, 0.23, trim, 1);
                }
            }
            CornerKind::Waw if j == 2 => {
                self.pen.rect(widened(0.17), [high + 0.11, high + 0.26], 0.28, trim, 1);
                self.pen.rect(around(x, radius * 0.68), [low - 0.55, low - 0.28], 0.13, stone, 0);
            }
            CornerKind::Bank if j == 0 && half > 1.6 && !is_entry => {
                self.pen.rect(around(x, 0.17), [high + 0.095, high + 0.29], 0.25, stone, 0);
            }
            _ => {}
        }
    }

    /// Навершия, колонны и балконы. Возвращает верх.
    fn add_crown(&mut self) -> f64 {
        match self.house.kind {
            CornerKind::Waw => self.add_wawelberg(),
            CornerKind::Union => self.add_union_bay(),
            CornerKind::Chap if !self.is_part(CornerPart::Chamfer) => self.add_chaplin_pediment(),
            CornerKind::Bank => self.add_bank_columns(),
            CornerKind::Mak if self.is_avenue() => self.add_makovkina_attic(),
            CornerKind::Bosse => self.eave + 1.48,
            _ => self.height,
        }
    }

    fn add_wawelberg(&mut self) -> f64 {
        let CornerHouse { wall, trim, part, .. } = *self.house;
        let (width, eave, stone) = (self.width, self.eave, self.stone);
        let is_corner = part == CornerPart::Corner;
        let count = match part {
            CornerPart::Corner => 5_u32,
            CornerPart::North => 12,
            _ => 9,
        };
        for i in 1..count {
            let x = width * f64::from(i) / f64::from(count);
            self.add_column(x, [0.53, self.level(2) - 0.26], 0.22, 0.21, wall);
            if is_corner {
                self.pen.rect(around(x, 0.2), [self.level(2) + 0.11, self.level(4)], 0.15, stone, 1);
                self.add_arch([x, self.level(4)], [0.37, 0.46], 0.24, trim, 1);
            }
        }
        if part == CornerPart::North {
            self.add_balcony([width * 0.442, width * 0.558], self.level(3) + 0.025, true);
            let x = width * 0.5;
            self.add_arch([x, eave], [4.7, 1.66], 0.08, wall, 2);
            self.add_arch([x, eave], [2.1, 1.32], 0.16, stone, 1);
            self.add_peak([x, eave], 0.83, 1.06, 0.24, trim, 1);
            return eave + 1.66;
        }
        if !is_corner {
            return self.height;
        }
        for i in (1..4).map(f64::from) {
            self.add_balcony(around(width * (i + 0.5) / 5.0, 1.23), self.level(1) + 0.01, false);
        }
        self.pen.rect([0.21, width - 0.21], [eave, eave + 1.48], 0.06, wall, 2);
        self.pen.rect([0.1, width - 0.1], [eave + 1.48, eave + 1.63], 0.19, trim, 1);
        for x in [0.48, width - 0.48] {
            self.pen.rect(around(x, 0.17), [eave, eave + 1.46], 0.21, stone, 1);
        }
        self.add_arch([width * 0.5, eave], [1.14, 1.23], 0.18, stone, 1);
        eave + 1.63
    }

    /// Эркер над проездом.
    fn add_union_bay(&mut self) -> f64 {
        let CornerHouse { wall, trim, .. } = *self.house;
        let x = self.passage.expect("эркер обмерен над проездом");
        for (j, radius, z) in [(1, 1.57, 1.06), (2, 1.12, 1.18)] {
            let heights @ [low, high] = [self.level(j) + 0.22, self.level(j + 1) - 0.15];
            self.pen.rect(around(x, radius), heights, z, wall, 2);
            for side in [-1.0, 1.0] {
                let (v, u) = (x + side * 1.57, x + side * radius);
                self.pen.face(&[[v, low, 0.0], [u, low, z], [u, high, z], [v, high, 0.0]], self.stone, 1);
                self.pen.rect(around(u, 0.113), heights, z + 0.09, trim, 1);
                let t = x + side * 0.47;
                self.pen.rect(around(t, 0.38), [low + 0.43, high - 0.38], z + 0.09, GLASS, 2);
                self.pen.rect(around(t, 0.039), [low + 0.43, high - 0.38], z + 0.18, trim, 0);
                self.pen.rect(around(t, 0.38), [high - 0.99, high - 0.91], z + 0.18, trim, 0);
            }
            let bottom = [[x - 1.57, low, 0.0], [x + 1.57, low, 0.0], [x + radius, low, z], [x - radius, low, z]];
            self.pen.face(&bottom, self.dark, 1);
            self.add_ledge([x - radius - 0.15, x + radius + 0.15], [high, self.level(j + 1)], z + 0.15, trim);
        }
        self.add_balcony(around(x, 1.64), self.level(3) + 0.2, true);
        for u in steps(0.33, self.width - 0.1, 0.81) {
            self.pen.rect(around(u, 0.11), [self.eave - 0.5, self.eave - 0.29], 0.33, trim, 0);
        }
        self.height
    }

    fn add_chaplin_pediment(&mut self) -> f64 {
        let CornerHouse { wall, trim, .. } = *self.house;
        let (x, radius, eave) = (self.width * 0.5, self.width * 0.233, self.eave);
        self.add_peak([x, eave], radius, 2.82, 0.13, trim, 2);
        self.add_peak([x, eave + 0.13], radius - 1.6, 2.25, 0.214, wall, 1);
        self.add_ledge([x - radius - 0.17, x + radius + 0.17], [eave, eave + 0.19], 0.53, trim);
        self.add_balcony(around(x, 2.41), self.level(2) + 0.025, false);
        eave + 2.82
    }

    fn add_bank_columns(&mut self) -> f64 {
        let trim = self.house.trim;
        let (width, eave, third) = (self.width, self.eave, self.level(3));
        let is_right = self.is_part(CornerPart::Right);
        let from_corner = |distance: f64| if is_right { width - distance } else { distance };
        for j in 0..10_u32 {
            let x = from_corner(f64::from(j) * width / 10.0 + 0.25);
            if j < 3 {
                self.add_column(x, [third + 0.02, eave - 0.32], 0.18, 0.22, trim);
            } else {
                self.pen.rect(around(x, 0.145), [third, eave - 0.31], 0.19, trim, 1);
            }
        }
        let (a, b) = (from_corner(0.28), from_corner(width * 0.222));
        self.add_balcony([a.min(b), a.max(b)], third + 0.025, true);
        self.pen.rect([0.0, width], [eave + 0.58, eave + 0.73], 0.14, trim, 1);
        for i in 0..36_u32 {
            let x = (f64::from(i) + 0.5) * width / 36.0;
            let detail = if i % 3 == 0 { 1 } else { 0 };
            self.pen.rect(around(x, 0.085), [eave, eave + 0.58], 0.14, self.stone, detail);
        }
        eave + 0.73
    }

    fn add_makovkina_attic(&mut self) -> f64 {
        let CornerHouse { wall, trim, base, .. } = *self.house;
        let (width, eave, axes) = (self.width, self.eave, &self.house.axes[1]);
        for &[from, to] in &self.house.balconies {
            self.add_balcony([width * axes[from] - 0.47, width * axes[to] + 0.47], self.level(1) + 0.022, false);
        }
        let (left, right) = (self.house.projection[0], self.house.projection[self.house.projection.len() - 1]);
        let a = width * (axes[left - 1] + axes[left]) * 0.5;
        let b = width * (axes[right] + axes[right + 1]) * 0.5;
        let (x, radius) = ((a + b) * 0.5, (b - a) * 0.5);
        for u in [a, b] {
            for j in 0..3 {
                let (low, high) = (if j > 0 { self.level(j) } else { 0.53 }, self.level(j + 1) - 0.31);
                self.pen.rect(around(u, 0.23), [low, high], 0.16, wall, 1);
                self.pen.rect(around(u, 0.18), [low + 0.24, high - 0.25], 0.25, if j > 0 { self.stone } else { base }, 0);
                for y in [low, high - 0.19] {
                    self.pen.rect(around(u, 0.29), [y, y + 0.19], 0.28, trim, 1);
                }
            }
        }
        self.add_arch([x, eave], [radius, 1.33], 0.14, trim, 2);
        self.add_arch([x, eave], [radius - 0.36, 1.09], 0.21, wall, 1);
        self.pen.rect([a - 0.1, b + 0.1], [eave, eave + 0.17], 0.31, trim, 1);
        for (side, rise) in [(-1.0, 0.63), (0.0, 0.94), (1.0, 0.63)] {
            let [left, right] = around(x + side * radius * 0.48, radius * 0.18);
            self.pen.rect([left, right], [eave + 0.22, eave + rise], 0.31, self.stone, 1);
            self.pen.rect([left + 0.1, right - 0.1], [eave + 0.29, eave + rise - 0.08], 0.4, wall, 0);
        }
        for i in (-10..=10).map(f64::from) {
            let t = i / 11.0;
            let (u, y) = (x + t * radius, eave + 1.2 * f64::sqrt(1.0 - t * t));
            self.pen.rect(around(u, 0.087), [y - 0.1, y + 0.04], 0.31, trim, 0);
        }
        self.height
    }
}
