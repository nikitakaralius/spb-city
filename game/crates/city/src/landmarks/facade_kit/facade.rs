use std::f64::consts::PI;
use std::ops::RangeInclusive;

use shared::geometry::{MeshBuilder, Rgb, WallSlab, add_wall_slab};
use shared::js::{self, atan2, round};
use shared::math::length2;

use super::parts::{Capital, ColumnStyle, TRIM_WHITE, WindowStyle, add_balustrade, add_column, add_pediment, add_window};

const PLASTER_MATERIAL: f64 = 15.0;
const ROOF_MATERIAL: f64 = 3.0;
/// Косинус излома, после которого окна считают заново.
const CORNER_COSINE: f64 = 0.93;

/// Что над окном.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WindowOrnament {
    #[default]
    None,
    /// Треугольный фронтон.
    Pediment,
    /// Лучковый фронтон.
    RoundPediment,
    /// Фронтоны через один: треугольный, лучковый.
    MixedPediments,
    Shelf,
    Keystone,
    /// Ничего, и подоконника тоже нет.
    WithoutSill,
}

/// Ряд одинаковых окон.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloorRow {
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub arch_rise: f64,
    pub ornament: WindowOrnament,
}

impl FloorRow {
    pub const fn new(y: f64, width: f64, height: f64) -> Self {
        Self { y, width, height, arch_rise: 0.0, ornament: WindowOrnament::None }
    }

    pub const fn arched(self, arch_rise: f64) -> Self {
        Self { arch_rise, ..self }
    }

    pub const fn under(self, ornament: WindowOrnament) -> Self {
        Self { ornament, ..self }
    }
}

/// Какие грани пояса видны кроме передней.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StripFaces {
    pub top: bool,
    pub bottom: bool,
    /// Торцы на концах ломаной.
    pub ends: bool,
}

impl StripFaces {
    pub const ALL: Self = Self { top: true, bottom: true, ends: true };
    pub const TOP: Self = Self { bottom: false, ..Self::ALL };
    pub const TOP_WITHOUT_ENDS: Self = Self { ends: false, ..Self::TOP };
    pub const FRONT_ONLY: Self = Self { top: false, bottom: false, ends: false };
}

/// Пояс вдоль стены, `depth` это вынос от неё.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FacadeBelt {
    pub y: f64,
    pub height: f64,
    pub depth: f64,
    /// Без него в цвет наличников.
    pub color: Option<Rgb>,
    pub faces: StripFaces,
}

impl FacadeBelt {
    pub const fn new(y: f64, height: f64, depth: f64) -> Self {
        Self { y, height, depth, color: None, faces: StripFaces::ALL }
    }

    pub const fn painted(self, color: Rgb) -> Self {
        Self { color: Some(color), ..self }
    }

    pub const fn showing(self, faces: StripFaces) -> Self {
        Self { faces, ..self }
    }
}

/// Место под окна: середина вдоль стены, номер и сколько их на этом прямом куске.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowBay {
    pub offset: f64,
    pub index: u32,
    pub count: u32,
}

/// Скат от карниза до конька. Крайние точки конька можно задать местами на карте.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoofSlope {
    pub ridge_y: f64,
    pub color: Rgb,
    pub start: Option<[f64; 2]>,
    pub end: Option<[f64; 2]>,
}

impl RoofSlope {
    pub const fn new(ridge_y: f64) -> Self {
        Self { ridge_y, color: [126.0, 122.0, 118.0], start: None, end: None }
    }
}

/// Колонны вдоль стены: от и до, высота подошвы.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colonnade {
    pub from: f64,
    pub to: f64,
    pub y: f64,
    pub height: f64,
    pub radius: f64,
    pub spacing: f64,
}

#[derive(Clone, Copy)]
pub struct FacadeSpec<'a> {
    pub wall_height: f64,
    pub wall_color: Rgb,
    /// Толщина стены перед ломаной.
    pub depth: f64,
    pub bay_width: f64,
    /// Цвет наличников и поясов.
    pub trim: Rgb,
    pub floor_rows: &'a [FloorRow],
    pub belts: &'a [FacadeBelt],
    /// Отступы до первого и после последнего окна.
    pub start_margin: f64,
    pub end_margin: f64,
    /// Какие окна пропустить.
    pub skip: Option<&'a dyn Fn(WindowBay) -> bool>,
    /// Глубина дома за фасадом, 0 у одной стены.
    pub back: f64,
    pub slope: Option<RoofSlope>,
    /// Цвет плоской крыши.
    pub roof: Option<Rgb>,
    /// Цоколь: высота и цвет.
    pub plinth: Option<(f64, Rgb)>,
    pub window_segments: u32,
    pub window_frame_width: f64,
    /// Клетки переплёта. Не задано: по высоте окна.
    pub panes: Option<[f64; 2]>,
    pub colonnade: Option<Colonnade>,
    pub capital: Capital,
    pub has_balustrade: bool,
}

impl Default for FacadeSpec<'_> {
    fn default() -> Self {
        Self {
            wall_height: 0.0,
            wall_color: TRIM_WHITE,
            depth: 0.4,
            bay_width: 3.8,
            trim: TRIM_WHITE,
            floor_rows: &[],
            belts: &[],
            start_margin: 0.4,
            end_margin: 0.4,
            skip: None,
            back: 0.0,
            slope: None,
            roof: None,
            plinth: None,
            window_segments: 4,
            window_frame_width: 0.22,
            panes: None,
            colonnade: None,
            capital: Capital::Plain,
            has_balustrade: false,
        }
    }
}

/// Готовый фасад: знает путь вдоль стены и где встали окна.
#[derive(Clone, Debug, PartialEq)]
pub struct Facade {
    line: Vec<[f64; 2]>,
    /// Пройденный путь в каждой точке ломаной.
    runs: Vec<f64>,
    directions: Vec<[f64; 2]>,
    /// Середины окон вдоль стены.
    pub bays: Vec<f64>,
}

impl Facade {
    fn along(line: &[[f64; 2]]) -> Self {
        let mut runs = vec![0.0];
        let mut directions = Vec::with_capacity(line.len() - 1);
        let mut run = 0.0;
        for pair in line.windows(2) {
            let (from, to) = (pair[0], pair[1]);
            let length = length2(to[0] - from[0], to[1] - from[1]);
            run += length;
            runs.push(run);
            directions.push([(to[0] - from[0]) / length, (to[1] - from[1]) / length]);
        }
        Self { line: line.to_vec(), runs, directions, bays: Vec::new() }
    }

    pub fn total_length(&self) -> f64 {
        self.runs[self.segments()]
    }

    fn segments(&self) -> usize {
        self.directions.len()
    }

    /// Ставит сборщик в точку вдоль стены, осью x вдоль неё.
    pub fn go(&self, builder: &mut MeshBuilder, run: f64) {
        let mut segment = 0;
        while segment < self.segments() - 1 && run > self.runs[segment + 1] {
            segment += 1;
        }
        let offset = run - self.runs[segment];
        let (from, direction) = (self.line[segment], self.directions[segment]);
        let degrees = atan2(direction[1], direction[0]) * 180.0 / PI;
        builder.at(from[0] + direction[0] * offset, from[1] + direction[1] * offset, degrees);
    }

    /// Ломаная, сдвинутая наружу.
    fn offset_line(&self, offset: f64) -> Vec<[f64; 2]> {
        let point_at = |(i, point): (usize, &[f64; 2])| {
            let before = self.directions[i.saturating_sub(1)];
            let after = self.directions[i.min(self.segments() - 1)];
            let normal = [before[1] + after[1], -before[0] - after[0]];
            let miter = 2.0 / (normal[0] * normal[0] + normal[1] * normal[1]);
            [point[0] + normal[0] * miter * offset, point[1] + normal[1] * miter * offset]
        };
        self.line.iter().enumerate().map(point_at).collect()
    }

    /// Пояс вдоль всей стены между двумя отступами от ломаной. Начало координат уходит в начало карты.
    #[allow(clippy::too_many_arguments)]
    pub fn strip(
        &self,
        builder: &mut MeshBuilder,
        inner: f64,
        outer: f64,
        bottom: f64,
        top: f64,
        color: Rgb,
        material: f64,
        faces: StripFaces,
    ) {
        builder.at(0.0, 0.0, 0.0);
        let (inner, outer) = (self.offset_line(inner), self.offset_line(outer));
        for i in 0..self.segments() {
            let direction = self.directions[i];
            let mut add = |normal: [f64; 3], corners: [([f64; 2], f64, f64); 4]| {
                let quad = corners.map(|([x, y], height, run)| builder.add_vertex([x, height, -y], normal, material, color, [run, height]));
                builder.add_quad(quad);
            };
            let (from, to) = (self.runs[i], self.runs[i + 1]);
            add(
                [direction[1], 0.0, direction[0]],
                [(outer[i], bottom, from), (outer[i + 1], bottom, to), (outer[i + 1], top, to), (outer[i], top, from)],
            );
            if faces.top {
                add([0.0, 1.0, 0.0], [outer[i], outer[i + 1], inner[i + 1], inner[i]].map(|point| (point, top, 0.0)));
            }
            if faces.bottom {
                add([0.0, -1.0, 0.0], [inner[i], inner[i + 1], outer[i + 1], outer[i]].map(|point| (point, bottom, 0.0)));
            }
        }
        if faces.ends {
            let last = self.segments();
            for (i, side) in [(0, -1.0), (last, 1.0)] {
                let corners = [(inner[i], bottom), (outer[i], bottom), (outer[i], top), (inner[i], top)];
                self.add_end(builder, corners, side, material, color);
            }
        }
    }

    /// Торец на конце ломаной, `side` -1 у начала.
    fn add_end(&self, builder: &mut MeshBuilder, corners: [([f64; 2], f64); 4], side: f64, material: f64, color: Rgb) {
        let direction = if side < 0.0 { self.directions[0] } else { self.directions[self.segments() - 1] };
        let normal = [direction[0] * side, 0.0, -direction[1] * side];
        let [a, b, c, d] = corners.map(|([x, y], height)| builder.add_vertex([x, height, -y], normal, material, color, [height, 0.0]));
        builder.add_quad(if side < 0.0 { [a, b, c, d] } else { [b, a, d, c] });
    }

    fn add_slope(&self, builder: &mut MeshBuilder, spec: &FacadeSpec, slope: RoofSlope) {
        const GABLE: Rgb = [104.0, 101.0, 98.0];
        let last = self.segments();
        let eave = self.offset_line(-0.4);
        let mut ridge = self.offset_line(-spec.back);
        ridge[0] = slope.start.unwrap_or(ridge[0]);
        ridge[last] = slope.end.unwrap_or(ridge[last]);
        let (eave_y, ridge_y) = (spec.wall_height - 0.4, slope.ridge_y);
        builder.at(0.0, 0.0, 0.0);
        for i in 0..last {
            let direction = self.directions[i];
            let normal = [-direction[1] * 0.4, 0.92, -direction[0] * 0.4];
            let (from, to) = (self.runs[i], self.runs[i + 1]);
            let quad = [(eave[i], eave_y, from), (eave[i + 1], eave_y, to), (ridge[i + 1], ridge_y, to), (ridge[i], ridge_y, from)]
                .map(|([x, y], height, run)| builder.add_vertex([x, height, -y], normal, ROOF_MATERIAL, slope.color, [run, height]));
            builder.add_quad(quad);
        }
        for (i, side) in [(0, -1.0), (last, 1.0)] {
            let corners = [(ridge[i], ridge_y - 1.5), (eave[i], ridge_y - 1.5), (eave[i], eave_y), (ridge[i], ridge_y)];
            self.add_end(builder, corners, side, PLASTER_MATERIAL, GABLE);
        }
    }

    fn add_back_wall(&self, builder: &mut MeshBuilder, spec: &FacadeSpec) {
        builder.at(0.0, 0.0, 0.0);
        let line = self.offset_line(-spec.back);
        let (bottom, top) = (spec.wall_height - 14.0, spec.wall_height);
        for i in 0..self.segments() {
            let direction = self.directions[i];
            let normal = [-direction[1], 0.0, -direction[0]];
            let quad = [(line[i + 1], bottom), (line[i], bottom), (line[i], top), (line[i + 1], top)]
                .map(|([x, y], height)| builder.add_vertex([x, height, -y], normal, PLASTER_MATERIAL, spec.wall_color, [0.0, height]));
            builder.add_quad(quad);
        }
    }

    fn add_walls(&self, builder: &mut MeshBuilder, spec: &FacadeSpec) {
        let FacadeSpec { wall_height, wall_color, depth, back, .. } = *spec;
        let mut wall = |inner: f64, faces| self.strip(builder, inner, depth, 0.0, wall_height, wall_color, PLASTER_MATERIAL, faces);
        if let Some(slope) = spec.slope {
            wall(-0.5, StripFaces::TOP);
            self.add_slope(builder, spec, slope);
        } else if back != 0.0 {
            wall(-back, if spec.roof.is_some() { StripFaces::FRONT_ONLY } else { StripFaces::TOP });
            if let Some(roof) = spec.roof {
                let faces = StripFaces::TOP_WITHOUT_ENDS;
                self.strip(builder, -back, depth, wall_height - 0.02, wall_height, roof, ROOF_MATERIAL, faces);
            }
            self.add_back_wall(builder, spec);
        } else {
            wall(0.0, StripFaces::TOP);
        }
        if let Some((height, color)) = spec.plinth {
            self.strip(builder, 0.0, depth + 0.14, 0.0, height, color, 2.0, StripFaces::TOP);
        }
        for belt in spec.belts {
            let color = belt.color.unwrap_or(spec.trim);
            self.strip(builder, 0.0, depth + belt.depth, belt.y, belt.y + belt.height, color, PLASTER_MATERIAL, belt.faces);
        }
    }

    /// Прямые куски стены между изломами.
    fn straight_parts(&self) -> Vec<RangeInclusive<f64>> {
        let is_corner = |&i: &usize| {
            let (before, after) = (self.directions[i - 1], self.directions[i]);
            before[0] * after[0] + before[1] * after[1] < CORNER_COSINE
        };
        let mut breaks = vec![0.0];
        breaks.extend((1..self.segments()).filter(is_corner).map(|i| self.runs[i]));
        breaks.push(self.total_length());
        breaks.windows(2).map(|pair| pair[0]..=pair[1]).collect()
    }

    fn add_windows(&mut self, builder: &mut MeshBuilder, spec: &FacadeSpec) {
        let parts = self.straight_parts();
        let last = parts.len() - 1;
        for (i, part) in parts.into_iter().enumerate() {
            let from = part.start() + if i > 0 { 0.9 } else { spec.start_margin };
            let to = part.end() - if i < last { 0.9 } else { spec.end_margin };
            if to - from < 2.4 {
                continue;
            }
            let count = js::max(1.0, round((to - from) / spec.bay_width));
            let spacing = (to - from) / count;
            for index in 0..count as u32 {
                let offset = from + (f64::from(index) + 0.5) * spacing;
                if spec.skip.is_some_and(|skip| skip(WindowBay { offset, index, count: count as u32 })) {
                    continue;
                }
                self.bays.push(offset);
                self.go(builder, offset);
                for &row in spec.floor_rows {
                    add_floor_window(builder, spec, row, index);
                }
            }
        }
    }
}

fn add_floor_window(builder: &mut MeshBuilder, spec: &FacadeSpec, row: FloorRow, index: u32) {
    let FloorRow { y, width, height, arch_rise, ornament } = row;
    let (depth, trim) = (spec.depth, spec.trim);
    let style = WindowStyle {
        arch_rise,
        panes: spec.panes.unwrap_or([2.0, if height > 2.6 { 4.0 } else { 3.0 }]),
        frame_width: spec.window_frame_width,
        frame_color: trim,
        depth: 0.1,
        segments: spec.window_segments,
        has_sill: ornament != WindowOrnament::WithoutSill,
    };
    add_window(builder, 0.0, y, width, height, depth, style);
    let mut slab = |y: f64, width: f64, height: f64, out: f64| {
        add_wall_slab(builder, WallSlab::new(0.0, y, width, height, depth, depth + out, trim));
    };
    let is_rounded = match ornament {
        WindowOrnament::None | WindowOrnament::WithoutSill => return,
        WindowOrnament::Shelf => return slab(y + height + 0.35, width + 0.9, 0.28, 0.36),
        WindowOrnament::Keystone => return slab(y + height + if arch_rise != 0.0 { 0.02 } else { 0.05 }, 0.5, 0.62, 0.24),
        WindowOrnament::Pediment => false,
        WindowOrnament::RoundPediment => true,
        WindowOrnament::MixedPediments => index % 2 == 1,
    };
    slab(y + height + 0.3, width + 0.9, 0.2, 0.32);
    add_pediment(builder, 0.0, y + height + 0.5, width + 1.0, 0.62, depth, depth + 0.28, trim, is_rounded);
}

/// Фасад вдоль ломаной на карте: стены, цоколь, пояса, окна, колонны, балюстрада.
pub fn build_facade(builder: &mut MeshBuilder, line: &[[f64; 2]], spec: &FacadeSpec) -> Facade {
    let mut facade = Facade::along(line);
    facade.add_walls(builder, spec);
    facade.add_windows(builder, spec);
    if let Some(Colonnade { from, to, y, height, radius, spacing }) = spec.colonnade {
        let count = round((to - from) / spacing);
        for k in 0..=count as u32 {
            facade.go(builder, from + (to - from) * f64::from(k) / count);
            let style = ColumnStyle { color: spec.trim, capital: spec.capital, sides: 6 };
            add_column(builder, 0.0, y, spec.depth + radius * 1.05, radius, height, style);
        }
    }
    if spec.has_balustrade {
        for pair in facade.runs.windows(2) {
            facade.go(builder, (pair[0] + pair[1]) / 2.0);
            let half = (pair[1] - pair[0]) / 2.0;
            add_balustrade(builder, -half, half, spec.wall_height, 0.1, spec.trim, 1.0, 0.6);
        }
    }
    facade
}
