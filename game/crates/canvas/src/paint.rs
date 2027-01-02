use shared::art::Paint;

use crate::Canvas;

/// Общие рисунки ящика `shared` (витрины, метки миникарты) ложатся прямо на холст.
impl Paint for Canvas {
    fn set_fill_style(&mut self, color: &str) {
        Canvas::set_fill_style(self, color);
    }

    fn set_stroke_style(&mut self, color: &str) {
        Canvas::set_stroke_style(self, color);
    }

    fn set_line_width(&mut self, width: f64) {
        Canvas::set_line_width(self, width);
    }

    fn fill_rect(&mut self, x: f64, y: f64, width: f64, height: f64) {
        Canvas::fill_rect(self, x, y, width, height);
    }

    fn begin_path(&mut self) {
        Canvas::begin_path(self);
    }

    fn close_path(&mut self) {
        Canvas::close_path(self);
    }

    fn move_to(&mut self, x: f64, y: f64) {
        Canvas::move_to(self, x, y);
    }

    fn line_to(&mut self, x: f64, y: f64) {
        Canvas::line_to(self, x, y);
    }

    fn round_rect(&mut self, x: f64, y: f64, width: f64, height: f64, radius: f64) {
        Canvas::round_rect(self, x, y, width, height, radius);
    }

    fn ellipse(&mut self, x: f64, y: f64, radius_x: f64, radius_y: f64, rotation: f64, start: f64, end: f64) {
        Canvas::ellipse(self, x, y, radius_x, radius_y, rotation, start, end);
    }

    fn fill(&mut self) {
        Canvas::fill(self);
    }

    fn stroke(&mut self) {
        Canvas::stroke(self);
    }
}
