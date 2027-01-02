//! Атлас фасадов: витрины магазинов и карты глубины лепнины.

mod boutiques;
mod brush;
mod fashion;
mod furniture;
mod reliefs;
mod stores;

use canvas::{Canvas, LineCap, Studio};
use shared::art::{ShopArtRandom, ShopWindow};

use brush::Brush;

const SIZE: usize = 1024;
/// Высота атласа вместе с лепниной.
pub const FACADE_ATLAS_HEIGHT: usize = 1536;
const CELL: usize = 128;

/// RGBA, 1024 на 1536: снизу 16 рельефов лепнины, выше витрины, перевёрнутые снизу вверх.
pub fn build_facade_atlas(studio: &Studio) -> Vec<u8> {
    let pixels = paint_windows(studio).image_data().data;
    let mut atlas = vec![0; SIZE * FACADE_ATLAS_HEIGHT * 4];
    const LINE: usize = SIZE * 4;
    for row in 0..8 {
        for line in 0..CELL {
            let source = (row * CELL + CELL - 1 - line) * LINE;
            let target = (512 + row * CELL + line) * LINE;
            atlas[target..target + LINE].copy_from_slice(&pixels[source..source + LINE]);
        }
    }
    reliefs::carve(&mut atlas, SIZE);
    atlas
}

/// Холст 1024 на 1024 со всеми витринами.
pub fn paint_windows(studio: &Studio) -> Canvas {
    let mut ctx = studio.canvas(SIZE as u32, SIZE as u32);
    ctx.set_line_cap(LineCap::Round);
    let mut sheet = Sheet { ctx };
    sheet.paint_row(furniture::WINDOWS, 256, 0);
    sheet.paint_row(fashion::WINDOWS, 128, 256);
    sheet.paint_row(stores::WINDOWS, 256, 512);
    sheet.paint_row(boutiques::WINDOWS, 128, 768);
    for (i, window) in ShopWindow::ALL.into_iter().enumerate() {
        sheet.paint_cell(&|brush| window.paint(brush.ctx, &mut brush.random), i, 128, 896);
    }
    sheet.ctx
}

struct Sheet {
    ctx: Canvas,
}

impl Sheet {
    fn paint_row(&mut self, windows: &[fn(&mut Brush)], cell_width: usize, top: usize) {
        for (i, window) in windows.iter().enumerate() {
            self.paint_cell(window, i, cell_width, top);
        }
    }

    fn paint_cell(&mut self, window: &dyn Fn(&mut Brush), index: usize, cell_width: usize, top: usize) {
        let per_row = SIZE / cell_width;
        let left = (index % per_row * cell_width) as f64;
        let top = (top + index / per_row * CELL) as f64;
        self.ctx.save();
        self.ctx.begin_path();
        self.ctx.rect(left, top, cell_width as f64, CELL as f64);
        self.ctx.clip();
        self.ctx.translate(left, top);
        window(&mut Brush { ctx: &mut self.ctx, random: ShopArtRandom::new((index * 7919 + 13) as f64) });
        self.ctx.restore();
    }
}
