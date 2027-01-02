use tiny_skia::{Pixmap, PremultipliedColorU8, Transform};

use super::{Raster, letters_paint};
use crate::fonts::{Ink, Lettering};
use crate::matrix::Point;
use crate::style::Style;

impl Raster {
    pub fn fill_text(&mut self, text: &str, at: Point, max_width: Option<f64>) {
        self.letter(text, at, max_width, None);
    }

    pub fn stroke_text(&mut self, text: &str, at: Point) {
        self.letter(text, at, None, Some(self.state.line_width));
    }

    /// pen: толщина обводки, `None`: залить.
    fn letter(&mut self, text: &str, at: Point, max_width: Option<f64>, pen: Option<f64>) {
        let state = &self.state;
        let style = if pen.is_some() { &state.stroke } else { &state.fill };
        if matches!(style, Style::Unknown) || max_width.is_some_and(|limit| limit.is_nan() || limit <= 0.0) {
            return;
        }
        let lettering = Lettering {
            text,
            at,
            max_width,
            font: &state.font,
            align: state.align,
            baseline: state.baseline,
            style,
            pen,
            cap: state.line_cap,
            join: state.line_join,
            dash: &state.dash,
            matrix: &state.matrix,
            canvas: [self.pixels.width(), self.pixels.height()],
        };
        let Some(Ink { left, top, width, height, pixels }) = self.fonts.draw(&lettering) else { return };
        let Some(mut ink) = Pixmap::new(width, height) else { return };
        for (pixel, &[red, green, blue, alpha]) in ink.pixels_mut().iter_mut().zip(pixels.as_chunks::<4>().0) {
            let soaked = |channel: u8| ((u16::from(channel) * u16::from(alpha) + 127) / 255) as u8;
            if let Some(color) = PremultipliedColorU8::from_rgba(soaked(red), soaked(green), soaked(blue), alpha) {
                *pixel = color;
            }
        }
        let paint = letters_paint(&self.state);
        self.pixels.draw_pixmap(left, top, ink.as_ref(), &paint, Transform::identity(), self.state.clip.as_deref());
        self.halves.take();
    }
}
