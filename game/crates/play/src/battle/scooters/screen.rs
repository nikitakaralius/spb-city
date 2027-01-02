use std::f64::consts::PI;

use canvas::{Canvas, LineCap, LineJoin};
use shared::js::round;
use shared::view::MapPlace;

const COLOR: &str = "#5fd9e6";
const INK: &str = "#14171a";
const LOW: f64 = 0.2;
/// Силуэт на миникарте, вид сбоку.
const FRAME: [[f64; 2]; 4] = [[-11.0, -11.0], [-5.0, -11.0], [1.0, 6.0], [-9.0, 6.0]];
const WHEELS: [[f64; 2]; 2] = [[-10.0, 7.0], [4.0, 7.0]];

/// Полоса заряда под игроком.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Charge {
    /// Доля от 0 до 1.
    pub left: f64,
    pub is_low: bool,
}

impl Charge {
    pub(super) fn new(left: f64) -> Self {
        Self { left, is_low: left < LOW }
    }
}

/// Что предложить у самоката.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Offer {
    /// `charge`: доля заряда.
    Mount {
        charge: f64,
    },
    Leave,
    Empty,
}

impl Offer {
    pub const fn text(&self) -> &'static str {
        match self {
            Self::Mount { .. } => "Самокат",
            Self::Leave => "Сойти",
            Self::Empty => "Самокат разряжен",
        }
    }

    /// Заряд в процентах рядом с надписью.
    pub fn percent(&self) -> Option<String> {
        match self {
            Self::Mount { charge } => Some(format!("{}%", round(charge * 100.0))),
            _ => None,
        }
    }
}

/// Рисует самокаты на миникарте.
pub fn draw_map(canvas: &mut Canvas, viewer: [f64; 2], yaw: f64, spots: &[[f64; 2]], scale: f64, edge: f64) {
    let map = MapPlace::new(viewer, yaw, scale, edge);
    canvas.set_line_cap(LineCap::Round);
    canvas.set_line_join(LineJoin::Round);
    for &spot in spots {
        let [x, y] = map.place(spot);
        canvas.begin_path();
        canvas.move_to(x + FRAME[0][0], y + FRAME[0][1]);
        for [right, down] in &FRAME[1..] {
            canvas.line_to(x + right, y + down);
        }
        for [right, down] in WHEELS {
            canvas.move_to(x + right + 2.0, y + down);
            canvas.arc(x + right, y + down, 2.0, 0.0, PI * 2.0);
        }
        for (color, width) in [(INK, 8.0), (COLOR, 4.0)] {
            canvas.set_stroke_style(color);
            canvas.set_line_width(width);
            canvas.stroke();
        }
    }
}
