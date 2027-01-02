//! Плитка с рисунком на миникарте боя: что лежит в этом месте.

use canvas::Canvas;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileName {
    Gun,
    Kit,
    Module,
    Bag,
}

const HALF: f64 = 15.0;
const CORNER: f64 = 6.0;
const INK: &str = "#14171a";

type Shape = &'static [[f64; 2]];

const fn color(name: TileName) -> &'static str {
    match name {
        TileName::Gun => "#ffce54",
        TileName::Kit => "#2fc774",
        TileName::Module => "#4aa8ff",
        TileName::Bag => "#f2f4f6",
    }
}

const fn shapes(name: TileName) -> &'static [Shape] {
    match name {
        TileName::Gun => &[&[
            [-10.0, -6.0],
            [10.0, -6.0],
            [10.0, 0.0],
            [0.0, 0.0],
            [-1.0, 4.0],
            [-4.0, 4.0],
            [-5.0, 9.0],
            [-10.0, 9.0],
            [-8.0, 0.0],
            [-10.0, 0.0],
        ]],
        TileName::Kit => &[&[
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
        ]],
        TileName::Module => &[
            &[[-2.0, -10.0], [2.0, -10.0], [2.0, -4.0], [-2.0, -4.0]],
            &[[-2.0, 4.0], [2.0, 4.0], [2.0, 10.0], [-2.0, 10.0]],
            &[[-10.0, -2.0], [-4.0, -2.0], [-4.0, 2.0], [-10.0, 2.0]],
            &[[4.0, -2.0], [10.0, -2.0], [10.0, 2.0], [4.0, 2.0]],
        ],
        TileName::Bag => &[
            &[[-4.0, -10.0], [4.0, -10.0], [4.0, -7.0], [-4.0, -7.0]],
            &[[-6.0, -6.0], [6.0, -6.0], [8.0, -3.0], [8.0, 1.0], [-8.0, 1.0], [-8.0, -3.0]],
            &[[-8.0, 3.0], [8.0, 3.0], [8.0, 10.0], [-8.0, 10.0]],
        ],
    }
}

pub fn draw_tile(canvas: &mut Canvas, [x, y]: [f64; 2], name: TileName) {
    canvas.begin_path();
    canvas.round_rect(x - HALF, y - HALF, HALF * 2.0, HALF * 2.0, CORNER);
    canvas.set_fill_style(color(name));
    canvas.set_stroke_style(INK);
    canvas.set_line_width(3.0);
    canvas.stroke();
    canvas.fill();
    canvas.begin_path();
    for shape in shapes(name) {
        for (i, [right, down]) in shape.iter().enumerate() {
            if i == 0 {
                canvas.move_to(x + right, y + down);
            } else {
                canvas.line_to(x + right, y + down);
            }
        }
        canvas.close_path();
    }
    canvas.set_fill_style(INK);
    canvas.fill();
}

/// Закрашивает метку миникарты и обводит её белым.
pub fn fill_mark(canvas: &mut Canvas, color: &str) {
    canvas.set_fill_style(color);
    canvas.set_stroke_style("#fff");
    canvas.set_line_width(3.0);
    canvas.fill();
    canvas.stroke();
}
