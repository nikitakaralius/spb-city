//! Узкие витрины: книги, платья, торты, вино, цветы, матрёшки, фрукты, самовар. 128 на 128.

use canvas::LineCap;
use shared::art::BLOSSOM_COLORS;

use super::brush::{BOTTLE_COLORS, Brush};

pub const WINDOWS: &[fn(&mut Brush)] = &[books, dresses, cakes, wine, flowers, nesting_dolls, fruit, samovar];

fn books(brush: &mut Brush) {
    for (x, stack_height) in [(22.0, 4), (62.0, 6), (100.0, 3)] {
        for i in 0..stack_height {
            let color = brush.pick_goods();
            let left = x - 16.0 + brush.roll() * 4.0;
            let width = 32.0 - brush.roll() * 5.0;
            brush.rect(color, left, 120.0 - f64::from(i) * 7.0, width, 6.4);
        }
    }
    for i in 0..4 {
        let i = f64::from(i);
        brush.ctx.save();
        brush.ctx.translate(18.0 + i * 30.0, 74.0);
        brush.ctx.rotate(-0.12 + 0.08 * i);
        let color = brush.pick_goods();
        brush.rect(color, -11.0, -17.0, 22.0, 32.0);
        brush.rect("#e8dcc0", -7.0, -11.0, 14.0, 3.0);
        brush.ctx.restore();
    }
    brush.rect("#6b4527", 2.0, 90.0, 124.0, 3.0);
}

fn dress_form(brush: &mut Brush, x: f64, color: &str) {
    const BODY: &str = "#e6ddd0";
    brush.ellipse(BODY, x, 16.0, 6.0, 8.0);
    brush.dress(x, 26.0, 74.0, color);
    brush.ctx.set_line_width(6.0);
    brush.ctx.set_line_cap(LineCap::Round);
    brush.ctx.set_stroke_style(BODY);
    for side in [-1.0, 1.0] {
        brush.stroke_outline(&[[x + side * 9.0, 30.0], [x + side * 15.0, 54.0], [x + side * 10.0, 66.0]]);
    }
    brush.rect("#8a8a8a", x - 1.5, 98.0, 3.0, 28.0);
    brush.rect("#8a8a8a", x - 10.0, 124.0, 20.0, 3.0);
}

fn dresses(brush: &mut Brush) {
    dress_form(brush, 36.0, "#7c2f35");
    dress_form(brush, 88.0, "#2f4b5e");
    brush.rect("#c8892a", 108.0, 112.0, 14.0, 14.0);
}

fn cake_stand(brush: &mut Brush, x: f64, top: f64, width: f64) {
    brush.rect("#c9a54a", x - width / 2.0, top, width, 2.5);
    brush.rect("#c9a54a", x - 1.5, top, 3.0, 127.0 - top);
    brush.rect("#c9a54a", x - 8.0, 124.0, 16.0, 3.0);
}

fn cakes(brush: &mut Brush) {
    cake_stand(brush, 30.0, 88.0, 44.0);
    cake_stand(brush, 92.0, 72.0, 52.0);
    brush.ellipse("#f3e6d0", 30.0, 80.0, 17.0, 9.0);
    brush.circle("#d8404a", 30.0, 71.0, 3.0);
    brush.ellipse("#7a4426", 92.0, 64.0, 20.0, 9.0);
    for i in 0..5 {
        brush.circle("#f3e6d0", 78.0 + f64::from(i) * 7.0, 56.0, 2.6);
    }
    for i in 0..8 {
        brush.bread_loaf(10.0 + f64::from(i) * 15.5, 125.0, 8.0);
    }
}

fn wine(brush: &mut Brush) {
    for i in 0..9 {
        let height = 44.0 + brush.roll() * 16.0;
        let color = brush.pick(&BOTTLE_COLORS);
        brush.bottle(8.0 + f64::from(i) * 13.0, 126.0, height, color);
    }
    brush.ellipse("#8a5b32", 104.0, 60.0, 18.0, 20.0);
    for hoop in [-9.0, 0.0, 9.0] {
        brush.rect("#3a2414", 86.0, 59.0 + hoop, 36.0, 2.0);
    }
    brush.rect("#5c3a1f", 80.0, 80.0, 48.0, 4.0);
}

fn flowers(brush: &mut Brush) {
    for (i, color) in BLOSSOM_COLORS[..5].iter().enumerate() {
        let x = 14.0 + i as f64 * 25.0;
        brush.flower_pot(x - 8.0, 100.0, 16.0, 26.0);
        brush.bouquet(x, 84.0 - (i % 2) as f64 * 10.0, 16.0, color);
    }
}

fn nesting_dolls(brush: &mut Brush) {
    for i in 0..4 {
        let i = f64::from(i);
        let scale = 1.0 - 0.18 * i;
        let x = 20.0 + i * 27.0;
        brush.ellipse("#c0392b", x, 126.0 - 19.0 * scale, 13.0 * scale, 19.0 * scale);
        brush.ellipse("#c0392b", x, 126.0 - 42.0 * scale, 9.0 * scale, 10.0 * scale);
        brush.ellipse("#f0d0b0", x, 126.0 - 42.0 * scale, 5.5 * scale, 6.0 * scale);
        brush.ellipse("#f2c14e", x, 126.0 - 18.0 * scale, 7.0 * scale, 9.0 * scale);
    }
    brush.rect("#8a5b32", 8.0, 58.0, 112.0, 3.0);
    for i in 0..6 {
        let color = brush.pick_blossom();
        brush.rect(color, 14.0 + f64::from(i) * 18.0, 44.0, 12.0, 14.0);
    }
}

fn fruit(brush: &mut Brush) {
    for row in 0..3 {
        let step = f64::from(row);
        brush.rect("#8a5b32", 4.0 + step * 8.0, 102.0 - step * 22.0, 120.0 - step * 16.0, 3.0);
        for i in 0..9 - row {
            let color = brush.pick(&["#d8404a", "#e88a3a", "#7aa03a", "#f2c14e"]);
            brush.circle(color, 12.0 + step * 8.0 + f64::from(i) * 13.0, 96.0 - step * 22.0, 6.0);
        }
    }
    for i in 0..6 {
        let color = brush.pick_blossom();
        brush.rect(color, 6.0 + f64::from(i) * 20.0, 108.0, 17.0, 18.0);
    }
}

fn samovar(brush: &mut Brush) {
    brush.ellipse("#c9a54a", 64.0, 84.0, 20.0, 24.0);
    brush.rect("#c9a54a", 50.0, 54.0, 28.0, 8.0);
    brush.ellipse("#c9a54a", 64.0, 50.0, 9.0, 7.0);
    brush.rect("#8a6a2c", 54.0, 106.0, 20.0, 18.0);
    brush.rect("#8a6a2c", 84.0, 90.0, 10.0, 3.0);
    for x in [20.0, 106.0] {
        brush.ellipse("#f3f0ea", x, 116.0, 14.0, 11.0);
        brush.rect("#2f5bb7", x - 14.0, 113.0, 28.0, 3.0);
        brush.circle("#f3f0ea", x, 103.0, 4.0);
    }
}
