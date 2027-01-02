//! Находки и метки на картах.

use std::f64::consts::PI;

use canvas::{Canvas, TextAlign, TextBaseline};
use shared::math::length2;

use super::mini::paint_dot;
use crate::screen::draw::{Brush, Ink, WHITE};
use crate::screen::layer::Face;

/// Находка города: уличная сценка, которую игрок ищет.
#[derive(Clone, Debug, PartialEq)]
pub struct Find {
    pub at: [f64; 2],
    pub title: String,
    pub is_found: bool,
}

/// Кружок находки: «?» или «★» у найденной.
pub fn paint_badge(canvas: &mut Canvas, [x, y]: [f64; 2], radius: f64, is_found: bool) {
    canvas.begin_path();
    canvas.arc(x, y, radius, 0.0, PI * 2.0);
    canvas.set_fill_style(if is_found { "#ff2d8a" } else { "#ffd12e" });
    canvas.fill();
    canvas.set_line_width(radius * 0.2);
    canvas.set_stroke_style("#17181a");
    canvas.stroke();
    canvas.set_fill_style(if is_found { "#fff" } else { "#17181a" });
    canvas.set_font(&format!("900 {}px system-ui", radius * 1.5));
    canvas.set_text_align(TextAlign::Center);
    canvas.set_text_baseline(TextBaseline::Middle);
    canvas.fill_text(if is_found { "★" } else { "?" }, x, y + radius * 0.08);
}

/// Находки, которые на этом масштабе слиплись в одну булавку.
#[derive(Clone, Debug, PartialEq)]
pub struct Pin {
    pub at: [f64; 2],
    pub finds: Vec<usize>,
}

pub const PIN_RADIUS: f64 = 11.0;

/// Собирает булавки из мест находок на странице.
pub fn gather(places: impl Iterator<Item = (usize, [f64; 2])>) -> Vec<Pin> {
    let mut pins: Vec<Pin> = Vec::new();
    for (find, at) in places {
        match pins.iter_mut().find(|pin| length2(pin.at[0] - at[0], pin.at[1] - at[1]) < PIN_RADIUS * 2.3) {
            Some(pin) => pin.finds.push(find),
            None => pins.push(Pin { at, finds: vec![find] }),
        }
    }
    pins
}

/// Булавка на большой карте: сколько находок под ней и все ли найдены.
#[derive(Clone, Debug, PartialEq)]
pub struct PinFace {
    pub count: usize,
    pub is_found: bool,
}

impl PinFace {
    const SIDE: f64 = 42.0;
}

impl Face for PinFace {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [Self::SIDE; 2]
    }

    fn paint(&self, brush: &mut Brush) {
        let middle = Self::SIDE / 2.0;
        if self.count == 1 {
            paint_badge(&mut brush.canvas, [middle; 2], PIN_RADIUS * if self.is_found { 0.85 } else { 1.0 }, self.is_found);
            return;
        }
        paint_badge(&mut brush.canvas, [middle; 2], PIN_RADIUS * 1.25, self.is_found);
        brush.canvas.set_fill_style("#17181a");
        paint_dot(&mut brush.canvas, [middle + PIN_RADIUS * 1.05, middle - PIN_RADIUS * 0.95], PIN_RADIUS * 0.68);
        let ink = Ink::new(PIN_RADIUS * 0.95, 800, WHITE).centered();
        brush.text(&self.count.to_string(), middle + PIN_RADIUS * 1.05, middle - PIN_RADIUS * 0.9, &ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gather_close_finds_share_one_pin() {
        // Arrange
        let places = [[0.0, 0.0], [20.0, 0.0], [60.0, 0.0]];

        // Act
        let pins = gather(places.into_iter().enumerate());

        // Assert
        assert_eq!(pins, [Pin { at: [0.0, 0.0], finds: vec![0, 1] }, Pin { at: [60.0, 0.0], finds: vec![2] }]);
    }
}
