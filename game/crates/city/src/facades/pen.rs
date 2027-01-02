use shared::geometry::Rgb;
use shared::js::{cos, min, round, sin};

pub(super) type Point = [f64; 3];

/// Принимает грань фасада: точки вдоль стены, вверх и от стены, цвет, подробность.
/// Подробность 0 видна только вблизи, 2 до самого горизонта.
pub(super) type Emit<'a> = &'a mut dyn FnMut(&[Point], Rgb, u8);

/// Рисует на стене прямоугольники и полки.
pub(super) struct Pen<'a> {
    emit: Emit<'a>,
    /// Стоит ли рисовать прямоугольник от и до.
    is_visible: fn(f64, f64) -> bool,
    /// Цвет верха и низа полок.
    top: Rgb,
    bottom: Rgb,
}

impl<'a> Pen<'a> {
    pub fn new(emit: Emit<'a>, is_visible: fn(f64, f64) -> bool, top: Rgb, bottom: Rgb) -> Self {
        Self { emit, is_visible, top, bottom }
    }

    pub fn face(&mut self, points: &[Point], color: Rgb, detail: u8) {
        (self.emit)(points, color, detail);
    }

    pub fn rect(&mut self, [a, b]: [f64; 2], [low, high]: [f64; 2], z: f64, color: Rgb, detail: u8) {
        if (self.is_visible)(a, b) && (self.is_visible)(low, high) {
            self.face(&[[a, low, z], [b, low, z], [b, high, z], [a, high, z]], color, detail);
        }
    }

    /// Прямоугольник с промежутком под проезд.
    pub fn rect_around(&mut self, gap: Option<[f64; 2]>, [a, b]: [f64; 2], heights: [f64; 2], z: f64, color: Rgb, detail: u8) {
        if let Some([left, right]) = gap {
            self.rect([a, left], heights, z, color, detail);
            self.rect([right, b], heights, z, color, detail);
        } else {
            self.rect([a, b], heights, z, color, detail);
        }
    }

    /// Боковина: отрезок поперёк стены от `back` до `front`.
    pub fn side(&mut self, x: f64, [low, high]: [f64; 2], [back, front]: [f64; 2], color: Rgb, detail: u8) {
        self.face(&[[x, low, back], [x, low, front], [x, high, front], [x, high, back]], color, detail);
    }

    pub fn lid(&mut self, [a, b]: [f64; 2], y: f64, [back, front]: [f64; 2], color: Rgb, detail: u8) {
        self.face(&[[a, y, front], [b, y, front], [b, y, back], [a, y, back]], color, detail);
    }

    pub fn underside(&mut self, [a, b]: [f64; 2], y: f64, [back, front]: [f64; 2], color: Rgb, detail: u8) {
        self.face(&[[a, y, back], [b, y, back], [b, y, front], [a, y, front]], color, detail);
    }

    fn sides(&mut self, [a, b]: [f64; 2], heights: [f64; 2], [back, front]: [f64; 2], color: Rgb, detail: u8) {
        self.side(a, heights, [back, front], color, detail);
        self.side(b, heights, [front, back], color, detail);
    }

    /// Полка с настоящими верхом, низом и торцами.
    pub fn shelf(&mut self, along: [f64; 2], heights: [f64; 2], depth: [f64; 2], color: Rgb, detail: u8) {
        self.rect(along, heights, depth[1], color, detail);
        self.lid(along, heights[1], depth, self.top, detail);
        self.underside(along, heights[0], depth, self.bottom, detail);
        self.sides(along, heights, depth, color, detail);
    }

    /// То же, что `shelf`, но низ раньше верха: от порядка зависит сетка.
    pub fn slab(&mut self, along: [f64; 2], heights: [f64; 2], depth: [f64; 2], color: Rgb, detail: u8) {
        self.sill(along, heights, depth, color, detail);
        self.sides(along, heights, depth, color, detail);
    }

    /// Полка без торцов.
    pub fn sill(&mut self, along: [f64; 2], heights: [f64; 2], depth: [f64; 2], color: Rgb, detail: u8) {
        self.rect(along, heights, depth[1], color, detail);
        self.underside(along, heights[0], depth, self.bottom, detail);
        self.lid(along, heights[1], depth, self.top, detail);
    }
}

/// Цвет светлее или темнее во столько раз.
pub(super) fn shade(color: Rgb, factor: f64) -> Rgb {
    color.map(|channel| min(255.0, round(channel * factor)))
}

/// Числа от `from` до `to`, не включая его, через `step`.
pub(super) fn steps(from: f64, to: f64, step: f64) -> impl Iterator<Item = f64> {
    std::iter::successors(Some(from), move |value| Some(value + step)).take_while(move |&value| value < to)
}

/// Отрезок вокруг точки.
pub(super) fn around(middle: f64, radius: f64) -> [f64; 2] {
    [middle - radius, middle + radius]
}

/// Место между осями окон.
pub(super) fn lerp_axes(axes: &[f64], axis: f64) -> f64 {
    let share = axis % 1.0;
    axes[axis.floor() as usize] * (1.0 - share) + axes[axis.ceil() as usize] * share
}

/// Точка дуги от левого края к правому: центр, радиусы вдоль и вверх, вынос, поворот.
pub(super) fn arc_from_left([x, y]: [f64; 2], [radius, rise]: [f64; 2], z: f64, turn: f64) -> Point {
    [x - radius * cos(turn), y + rise * sin(turn), z]
}

pub(super) fn arc_from_right([x, y]: [f64; 2], [radius, rise]: [f64; 2], z: f64, turn: f64) -> Point {
    [x + radius * cos(turn), y + rise * sin(turn), z]
}
