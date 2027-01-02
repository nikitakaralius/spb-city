//! Общие рисунки: витрины магазинов и метки миникарты.

mod map_marks;
mod shop_windows;

pub use map_marks::{MapTile, draw_map_tile, draw_triangle, fill_mark};
pub use shop_windows::{
    BLOSSOM_COLORS, GOODS_COLORS, ShopArtRandom, ShopWindow, paint_bookshelves, paint_bouquet, paint_dress, paint_ellipse, paint_rect,
};

/// Холст, на котором рисуют. Вызовы те же, что у `CanvasRenderingContext2D`; настоящий холст лежит в ящике `canvas`.
pub trait Paint {
    fn set_fill_style(&mut self, color: &str);
    fn set_stroke_style(&mut self, color: &str);
    fn set_line_width(&mut self, width: f64);
    fn fill_rect(&mut self, x: f64, y: f64, width: f64, height: f64);
    fn begin_path(&mut self);
    fn close_path(&mut self);
    fn move_to(&mut self, x: f64, y: f64);
    fn line_to(&mut self, x: f64, y: f64);
    fn round_rect(&mut self, x: f64, y: f64, width: f64, height: f64, radius: f64);
    #[allow(clippy::too_many_arguments)]
    fn ellipse(&mut self, x: f64, y: f64, radius_x: f64, radius_y: f64, rotation: f64, start: f64, end: f64);
    fn fill(&mut self);
    fn stroke(&mut self);

    /// Ломаная с первой точки.
    fn add_outline(&mut self, points: &[[f64; 2]]) {
        for (i, &[x, y]) in points.iter().enumerate() {
            if i == 0 { self.move_to(x, y) } else { self.line_to(x, y) }
        }
    }
}
