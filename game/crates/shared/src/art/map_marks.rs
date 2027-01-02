use super::Paint;
use crate::js;

const TRIANGLE: [[f64; 2]; 3] = [[0.0, -15.0], [10.0, 11.0], [-10.0, 11.0]];
const INK: &str = "#14171a";
const HALF: f64 = 15.0;

/// Стрелка игрока: только контур, краску кладёт [`fill_mark`].
pub fn draw_triangle(canvas: &mut impl Paint, [x, y]: [f64; 2], turn: f64) {
    let (s, c) = (js::sin(turn), js::cos(turn));
    canvas.add_outline(&TRIANGLE.map(|[right, down]| [x + right * c - down * s, y + right * s + down * c]));
    canvas.close_path();
}

/// Красит начатый контур с белым краем.
pub fn fill_mark(canvas: &mut impl Paint, color: &str) {
    canvas.set_fill_style(color);
    canvas.set_stroke_style("#fff");
    canvas.set_line_width(3.0);
    canvas.fill();
    canvas.stroke();
}

/// Что лежит в месте на миникарте боя.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MapTile {
    Gun,
    Kit,
    Module,
    Bag,
}

const fn rect(left: f64, top: f64, right: f64, bottom: f64) -> [[f64; 2]; 4] {
    [[left, top], [right, top], [right, bottom], [left, bottom]]
}

const GUN: [[f64; 2]; 10] =
    [[-10.0, -6.0], [10.0, -6.0], [10.0, 0.0], [0.0, 0.0], [-1.0, 4.0], [-4.0, 4.0], [-5.0, 9.0], [-10.0, 9.0], [-8.0, 0.0], [-10.0, 0.0]];
const CROSS: [[f64; 2]; 12] = [
    [-3.0, -9.0],
    [3.0, -9.0],
    [3.0, -3.0],
    [9.0, -3.0],
    [9.0, 3.0],
    [3.0, 3.0],
    [3.0, 9.0],
    [-3.0, 9.0],
    [-3.0, 3.0],
    [-9.0, 3.0],
    [-9.0, -3.0],
    [-3.0, -3.0],
];
const SIGHT: [[[f64; 2]; 4]; 4] =
    [rect(-2.0, -10.0, 2.0, -4.0), rect(-2.0, 4.0, 2.0, 10.0), rect(-10.0, -2.0, -4.0, 2.0), rect(4.0, -2.0, 10.0, 2.0)];
const BAG_HANDLE: [[f64; 2]; 4] = rect(-4.0, -10.0, 4.0, -7.0);
const BAG_TOP: [[f64; 2]; 6] = [[-6.0, -6.0], [6.0, -6.0], [8.0, -3.0], [8.0, 1.0], [-8.0, 1.0], [-8.0, -3.0]];
const BAG_BOTTOM: [[f64; 2]; 4] = rect(-8.0, 3.0, 8.0, 10.0);

impl MapTile {
    const fn color(self) -> &'static str {
        match self {
            Self::Gun => "#ffce54",
            Self::Kit => "#2fc774",
            Self::Module => "#4aa8ff",
            Self::Bag => "#f2f4f6",
        }
    }

    const fn shapes(self) -> &'static [&'static [[f64; 2]]] {
        match self {
            Self::Gun => &[&GUN],
            Self::Kit => &[&CROSS],
            Self::Module => &[&SIGHT[0], &SIGHT[1], &SIGHT[2], &SIGHT[3]],
            Self::Bag => &[&BAG_HANDLE, &BAG_TOP, &BAG_BOTTOM],
        }
    }
}

/// Плитка с рисунком на миникарте боя.
pub fn draw_map_tile(canvas: &mut impl Paint, [x, y]: [f64; 2], tile: MapTile) {
    canvas.begin_path();
    canvas.round_rect(x - HALF, y - HALF, HALF * 2.0, HALF * 2.0, 6.0);
    canvas.set_fill_style(tile.color());
    canvas.set_stroke_style(INK);
    canvas.set_line_width(3.0);
    canvas.stroke();
    canvas.fill();
    canvas.begin_path();
    for shape in tile.shapes() {
        let outline: Vec<[f64; 2]> = shape.iter().map(|[right, down]| [x + right, y + down]).collect();
        canvas.add_outline(&outline);
        canvas.close_path();
    }
    canvas.set_fill_style(INK);
    canvas.fill();
}
