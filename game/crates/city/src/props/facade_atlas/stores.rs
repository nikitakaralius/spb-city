//! Широкие витрины: книги, одежда, пекарня, бар, цветы, игрушки, аптека, сувениры. 256 на 128.

use shared::art::BLOSSOM_COLORS;

use super::brush::{BOTTLE_COLORS, Brush};

pub const WINDOWS: &[fn(&mut Brush)] = &[book_store, clothes_store, bakery, bar, flower_store, toy_store, pharmacy, souvenirs];

fn shelf(brush: &mut Brush, x: f64, y: f64, width: f64, color: &str) {
    brush.rect("rgba(0,0,0,.35)", x, y + 2.0, width, 3.0);
    brush.rect(color, x, y, width, 2.5);
}

fn book_store(brush: &mut Brush) {
    brush.bookshelves([4.0, 20.0], [120.0, 106.0], 7);
    brush.bookshelves([132.0, 20.0], [120.0, 106.0], 7);
    brush.rect("#c8922e", 4.0, 12.0, 248.0, 6.0);
}

fn clothes_store(brush: &mut Brush) {
    brush.rect("#c9a54a", 10.0, 40.0, 150.0, 2.0);
    for i in 0..20 {
        let height = 34.0 + brush.roll() * 18.0;
        let color = brush.pick_cloth();
        brush.dress(16.0 + f64::from(i) * 7.4, 42.0, height, color);
    }
    brush.rect("#c9a54a", 10.0, 100.0, 150.0, 2.0);
    for i in 0..14 {
        let color = brush.pick_cloth();
        brush.rect(color, 12.0 + f64::from(i) * 10.5, 104.0, 9.0, 14.0);
    }
    brush.rect("#8a6a2c", 178.0, 26.0, 40.0, 98.0);
    brush.rect("#c6d6de", 181.0, 29.0, 34.0, 92.0);
    brush.rect("#e9eef2", 190.0, 34.0, 5.0, 80.0);
}

fn bakery(brush: &mut Brush) {
    for row in 0..4 {
        let y = 48.0 + f64::from(row) * 22.0;
        shelf(brush, 8.0, y, 150.0, "#8a5b32");
        for i in 0..13 {
            brush.bread_loaf(16.0 + f64::from(i) * 11.0, y, 5.4);
        }
    }
    brush.rect("#1d2422", 170.0, 30.0, 76.0, 52.0);
    for i in 0..6 {
        let width = 30.0 + brush.roll() * 32.0;
        brush.rect(if i > 0 { "#e8e2d0" } else { "#f2c14e" }, 176.0, 36.0 + f64::from(i) * 7.5, width, 2.4);
    }
    brush.rect("#5c3a1f", 166.0, 94.0, 84.0, 34.0);
    brush.rect("#c9cfd2", 206.0, 74.0, 26.0, 20.0);
}

fn bar(brush: &mut Brush) {
    brush.rect("#ffcf86", 14.0, 26.0, 150.0, 66.0);
    for row in 0..3 {
        let y = 48.0 + f64::from(row) * 21.0;
        shelf(brush, 14.0, y, 150.0, "#3a2414");
        for i in 0..24 {
            let height = 13.0 + brush.roll() * 5.0;
            let color = brush.pick(&BOTTLE_COLORS);
            brush.bottle(16.0 + f64::from(i) * 6.1, y, height, color);
        }
    }
    brush.rect("#4a2a18", 6.0, 98.0, 190.0, 30.0);
    brush.rect("#c9a54a", 6.0, 96.0, 190.0, 3.0);
    for i in 0..4 {
        let x = f64::from(i) * 12.0;
        brush.rect("#c9cfd2", 60.0 + x, 82.0, 3.0, 14.0);
        let color = brush.pick_blossom();
        brush.rect(color, 59.0 + x, 76.0, 5.0, 8.0);
    }
    brush.framed_picture(206.0, 40.0, 36.0, 44.0);
}

fn flower_store(brush: &mut Brush) {
    for row in 0..3 {
        for column in 0..9 {
            let (x, y) = (16.0 + f64::from(column) * 28.0, 56.0 + f64::from(row) * 30.0);
            brush.flower_pot(x - 6.0, y + 4.0, 12.0, 13.0);
            let color = brush.pick_blossom();
            brush.bouquet(x, y - 3.0, 11.0, color);
        }
    }
}

fn toy_store(brush: &mut Brush) {
    for row in 0..4 {
        let y = 46.0 + f64::from(row) * 24.0;
        shelf(brush, 8.0, y, 240.0, "#8a5b32");
        for i in 0..17 {
            let x = 16.0 + f64::from(i) * 14.0;
            let color = brush.pick_blossom();
            if row % 2 == 1 {
                brush.ellipse(color, x, y - 6.0, 4.6, 6.0);
                brush.ellipse(color, x, y - 14.0, 3.4, 3.6);
                brush.ellipse("#f0d0b0", x, y - 14.0, 2.0, 2.2);
                brush.circle("#f2c14e", x, y - 5.0, 2.0);
            } else {
                brush.rect(color, x - 4.0, y - 11.0, 8.0, 10.0);
                brush.ctx.set_stroke_style(color);
                brush.ctx.set_line_width(1.5);
                brush.ctx.begin_path();
                brush.ctx.arc(x + 5.0, y - 6.0, 3.0, -1.5, 1.5);
                brush.ctx.stroke();
            }
        }
    }
}

fn pharmacy(brush: &mut Brush) {
    let colors = [BLOSSOM_COLORS.as_slice(), &BOTTLE_COLORS].concat();
    for row in 0..5 {
        let y = 42.0 + f64::from(row) * 19.0;
        shelf(brush, 8.0, y, 168.0, "#dfe3e3");
        let mut x = 10.0;
        while x < 172.0 {
            let width = 5.0 + brush.roll() * 6.0;
            let color = brush.pick(&colors);
            let top = y - 8.0 - brush.roll() * 6.0;
            brush.rect(color, x, top, width - 1.0, 14.0);
            // ценник нулевого размера: в игре он не виден
            brush.rect("#efe9da", x, y, 0.0, 0.0);
            x += width;
        }
    }
    brush.rect("#d7e6ee", 186.0, 24.0, 62.0, 102.0);
    for row in 0..4 {
        for column in 0..8 {
            let color = brush.pick(&BOTTLE_COLORS);
            brush.bottle(190.0 + f64::from(column) * 7.0, 50.0 + f64::from(row) * 23.0, 16.0, color);
        }
    }
}

fn souvenirs(brush: &mut Brush) {
    for row in 0..4 {
        let y = 48.0 + f64::from(row) * 23.0;
        shelf(brush, 8.0, y, 240.0, "#6b4527");
        for i in 0..14 {
            let x = 18.0 + f64::from(i) * 17.0;
            if (i + row) % 3 != 0 {
                let color = brush.pick(&["#1d5a3a", "#8a2a2a", "#c9a24a", "#2a3f6e"]);
                brush.rect(color, x - 5.0, y - 14.0, 10.0, 14.0);
                brush.rect("#e8dcc0", x - 3.5, y - 10.0, 7.0, 5.0);
            } else {
                brush.ellipse("#f3f0ea", x, y - 6.0, 6.5, 6.0);
                brush.rect("#2f5bb7", x - 6.0, y - 7.0, 12.0, 2.0);
                brush.ellipse("#f3f0ea", x + 8.0, y - 7.0, 2.5, 1.2);
            }
        }
    }
}
