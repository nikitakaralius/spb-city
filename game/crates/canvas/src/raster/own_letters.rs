use tiny_skia::FillRule;

use super::{Raster, fill_path, letters_paint, stroke_outline};
use crate::letters;
use crate::matrix::{Matrix, Point};
use crate::outline::Outline;
use crate::style::{Style, TextAlign, TextBaseline};

impl Raster {
    pub fn fill_text(&mut self, text: &str, at: Point, max_width: Option<f64>) {
        let Some(path) = self.text(text, at, max_width, true).and_then(|outline| outline.to_skia(&Matrix::IDENTITY)) else { return };
        self.halves.take();
        match &self.state.fill {
            Style::Color(color) => {
                letters::fill(&mut self.pixels, &path, *color, &letters_paint(&self.state), self.state.clip.as_deref());
            }
            _ => fill_path(&mut self.pixels, &self.state, &path, FillRule::Winding),
        }
    }

    pub fn stroke_text(&mut self, text: &str, at: Point) {
        let Some(outline) = self.text(text, at, None, false) else { return };
        self.halves.take();
        stroke_outline(&mut self.pixels, &self.state, &outline);
    }

    fn text(&self, text: &str, [x, y]: Point, max_width: Option<f64>, is_filled: bool) -> Option<Outline> {
        let line = self.fonts.line(&self.state.font, text);
        let squeeze = match max_width {
            Some(limit) if limit.is_nan() || limit <= 0.0 => return None,
            Some(limit) if line.width > limit => limit / line.width,
            _ => 1.0,
        };
        let back = match self.state.align {
            TextAlign::Left => 0.0,
            TextAlign::Center => line.width * squeeze / 2.0,
            TextAlign::Right => line.width * squeeze,
        };
        let down = if self.state.baseline == TextBaseline::Middle { line.middle } else { 0.0 };
        let matrix = self.state.matrix.times(&Matrix { a: squeeze, e: x - back, f: y + down, ..Matrix::IDENTITY });
        let size =
            self.state.font.size * (self.state.matrix.a * self.state.matrix.d - self.state.matrix.b * self.state.matrix.c).abs().sqrt();
        let swell = if is_filled { letters::swell(size) } else { 0.0 };
        let mut outline = Outline::default();
        for letter in &line.letters {
            let [x, y] = matrix.apply(letter.at);
            // строка вдоль осей стоит на целой точке, а буквы на четвертях
            let [x, y] = if matrix.keeps_axes() { [(x * 4.0).round() / 4.0, (y + 0.5).floor()] } else { [x, y] };
            let mut shape = Outline::default();
            shape.append(&letter.outline, &Matrix { e: x, f: y, ..matrix });
            if swell > 0.0 {
                shape.swell(swell);
            }
            // утолщение растёт вверх: низ букв остаётся на базовой линии
            outline.append(&shape, &Matrix::shift(0.0, -swell));
        }
        Some(outline)
    }
}
