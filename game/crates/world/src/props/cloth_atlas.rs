//! Рисунки на ткани: растяжки с лозунгами, футболка, джинсы, простыня, полотенце и носки.

use canvas::{Canvas, Studio, TextAlign, TextBaseline};

use crate::physics::cloth::{ATLAS_SIZE, SheetArt};

const SHIRT: [[f64; 2]; 12] = [
    [435.0, 4.0],
    [405.0, 22.0],
    [414.0, 52.0],
    [430.0, 46.0],
    [430.0, 124.0],
    [498.0, 124.0],
    [498.0, 46.0],
    [514.0, 52.0],
    [523.0, 22.0],
    [493.0, 4.0],
    [478.0, 14.0],
    [450.0, 14.0],
];
const JEANS: [[f64; 2]; 7] = [[540.0, 2.0], [620.0, 2.0], [626.0, 126.0], [590.0, 126.0], [580.0, 44.0], [570.0, 126.0], [534.0, 126.0]];
/// Один носок от своего левого края.
const SOCK: [[f64; 2]; 6] = [[0.0, 4.0], [26.0, 4.0], [27.0, 72.0], [46.0, 92.0], [38.0, 108.0], [4.0, 92.0]];

/// Рисует атлас по частям, чтобы не занимать кадр целиком.
pub struct ClothAtlas {
    canvas: Canvas,
    parts: std::array::IntoIter<fn(&mut Canvas), 7>,
}

impl ClothAtlas {
    pub fn new(studio: &Studio) -> Self {
        let [width, height] = ATLAS_SIZE;
        let parts: [fn(&mut Canvas); 7] = [
            |canvas| draw_banner(canvas, SheetArt::NewYearBanner, "С НОВЫМ ГОДОМ, ПЕТЕРБУРГ!", "#1f5a4a", "#fff4dc"),
            |canvas| draw_banner(canvas, SheetArt::WhiteNightsBanner, "БЕЛЫЕ НОЧИ — СПАТЬ НЕКОГДА", "#24508f", "#ffffff"),
            |canvas| draw_banner(canvas, SheetArt::WindBanner, "ВЕТЕР СЕГОДНЯ БЕСПЛАТНО", "#e8b23a", "#23201c"),
            draw_shirt,
            draw_trousers_and_sheets,
            draw_socks,
            |_| {},
        ];
        Self { canvas: studio.canvas(width, height), parts: parts.into_iter() }
    }

    /// Рисует следующую часть. Готовый атлас отдаёт один раз: строки сверху вниз, по четыре байта на точку.
    pub fn step(&mut self) -> Option<Vec<u8>> {
        match self.parts.next() {
            Some(draw) => {
                draw(&mut self.canvas);
                None
            }
            None => Some(self.canvas.image_data().data),
        }
    }
}

fn fill_box(canvas: &mut Canvas, color: &str, [x, y, width, height]: [f64; 4]) {
    canvas.set_fill_style(color);
    canvas.fill_rect(x, y, width, height);
}

fn fill_outline(canvas: &mut Canvas, color: &str, left: f64, outline: &[[f64; 2]]) {
    canvas.set_fill_style(color);
    canvas.begin_path();
    for [x, y] in outline {
        canvas.line_to(left + x, *y);
    }
    canvas.fill();
}

fn draw_banner(canvas: &mut Canvas, art: SheetArt, text: &str, background: &str, ink: &str) {
    let [x, y, width, height] = art.rect();
    fill_box(canvas, background, art.rect());
    canvas.set_fill_style(ink);
    canvas.set_font("800 74px Unbounded,\"Arial Black\",Arial,sans-serif");
    canvas.set_text_align(TextAlign::Center);
    canvas.set_text_baseline(TextBaseline::Middle);
    canvas.fill_text_within(text, x + width / 2.0, y + height / 2.0 + 4.0, width - 60.0);
}

fn draw_shirt(canvas: &mut Canvas) {
    canvas.set_line_width(1.0);
    fill_outline(canvas, "#e9e4da", 0.0, &SHIRT);
    fill_box(canvas, "#cc3c34", [430.0, 60.0, 68.0, 14.0]);
    fill_box(canvas, "#cc3c34", [430.0, 84.0, 68.0, 14.0]);
}

fn draw_trousers_and_sheets(canvas: &mut Canvas) {
    fill_outline(canvas, "#35527f", 0.0, &JEANS);
    fill_box(canvas, "#c58b3b", [540.0, 10.0, 80.0, 3.0]);
    fill_box(canvas, "#eef0f4", SheetArt::BedSheet.rect());
    for column in 0..5 {
        for row in 0..5 {
            let color = if (column + row) % 2 == 1 { "#9db7dd" } else { "#dfe6f2" };
            fill_box(canvas, color, [636.0 + f64::from(column) * 25.0, 4.0 + f64::from(row) * 25.0, 20.0, 20.0]);
        }
    }
    fill_box(canvas, "#e58a3c", SheetArt::Towel.rect());
    for y in [14.0, 28.0, 96.0, 110.0] {
        fill_box(canvas, "#fff1dd", [764.0, y, 90.0, 7.0]);
    }
}

fn draw_socks(canvas: &mut Canvas) {
    for left in [866.0, 924.0] {
        fill_outline(canvas, "#7a4ea8", left, &SOCK);
        fill_box(canvas, "#f0d24a", [left, 20.0, 26.0, 8.0]);
        fill_box(canvas, "#f0d24a", [left, 38.0, 26.0, 8.0]);
    }
}
