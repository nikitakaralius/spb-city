//! Витрины с мебелью и интерьерами, 256 на 128.

use super::brush::{Brush, LEAF_GREEN};

pub const WINDOWS: &[fn(&mut Brush)] = &[living_room, hallway, kitchen, piano_room, new_year_room, television_room, picture_gallery, study];

fn sofa(brush: &mut Brush, x: f64, width: f64, color: &str) {
    let ctx = &mut *brush.ctx;
    ctx.set_fill_style(color);
    ctx.begin_path();
    ctx.round_rect(x, 90.0, width, 34.0, 6.0);
    ctx.fill();
    ctx.set_fill_style("rgba(255,255,255,.12)");
    ctx.fill_rect(x + 6.0, 102.0, width - 12.0, 3.0);
    for arm_x in [x - 4.0, x + width - 8.0] {
        ctx.begin_path();
        ctx.set_fill_style(color);
        ctx.round_rect(arm_x, 98.0, 12.0, 26.0, 5.0);
        ctx.fill();
    }
    for _ in 0..3 {
        let cushion = brush.pick_goods();
        let cushion_x = x + 14.0 + brush.roll() * (width - 28.0);
        brush.ellipse(cushion, cushion_x, 102.0, 7.0, 6.0);
    }
}

fn wardrobe(brush: &mut Brush, x: f64, width: f64) {
    let wood = brush.pick(&["#6b4527", "#d9d2c2", "#8b7355"]);
    brush.rect(wood, x, 38.0, width, 88.0);
    brush.rect("rgba(0,0,0,.45)", x + width / 2.0 - 0.6, 40.0, 1.2, 84.0);
    brush.rect("rgba(255,255,255,.18)", x + 3.0, 42.0, width / 2.0 - 6.0, 78.0);
    brush.circle("#c9a54a", x + width / 2.0 - 3.0, 84.0, 1.2);
    brush.circle("#c9a54a", x + width / 2.0 + 3.0, 84.0, 1.2);
}

fn living_room(brush: &mut Brush) {
    brush.bookshelves([14.0, 30.0], [84.0, 96.0], 6);
    sofa(brush, 122.0, 96.0, "#7a4436");
    brush.framed_picture(140.0, 44.0, 54.0, 34.0);
}

fn hallway(brush: &mut Brush) {
    wardrobe(brush, 20.0, 62.0);
    brush.framed_picture(104.0, 48.0, 30.0, 36.0);
    brush.framed_picture(146.0, 42.0, 60.0, 40.0);
    sofa(brush, 120.0, 100.0, "#3f5560");
}

fn kitchen(brush: &mut Brush) {
    brush.rect("#e4dfd2", 10.0, 34.0, 150.0, 30.0);
    for i in 0..4 {
        brush.rect("rgba(0,0,0,.3)", 10.0 + f64::from(i) * 37.5, 34.0, 1.0, 30.0);
    }
    brush.rect("#cfd4d2", 10.0, 64.0, 150.0, 20.0);
    brush.rect("#d9d2c2", 10.0, 88.0, 150.0, 38.0);
    brush.rect("#5b4630", 10.0, 84.0, 150.0, 5.0);
    brush.rect("#f2f2ee", 178.0, 30.0, 40.0, 96.0);
    brush.rect("#999", 212.0, 60.0, 2.0, 20.0);
    brush.ellipse("#c0392b", 50.0, 80.0, 6.0, 5.0);
    brush.rect("#555", 90.0, 72.0, 14.0, 12.0);
    brush.ellipse("#e8a33a", 130.0, 80.0, 5.0, 4.0);
}

fn piano_room(brush: &mut Brush) {
    brush.rect("#2a1a10", 40.0, 78.0, 88.0, 48.0);
    brush.rect("#f4f0e4", 44.0, 92.0, 80.0, 5.0);
    for key in 0..16 {
        brush.rect("#111", 47.0 + f64::from(key) * 5.0, 92.0, 2.0, 3.0);
    }
    brush.framed_picture(58.0, 34.0, 46.0, 34.0);
    brush.potted_plant(160.0, 126.0, 62.0, LEAF_GREEN);
    brush.framed_picture(186.0, 46.0, 34.0, 44.0);
}

fn new_year_room(brush: &mut Brush) {
    brush.fir_tree(60.0, 126.0, 92.0);
    sofa(brush, 120.0, 100.0, "#7b6a4a");
    brush.framed_picture(146.0, 40.0, 40.0, 46.0);
}

fn television_room(brush: &mut Brush) {
    brush.rect("#3a2618", 40.0, 104.0, 120.0, 20.0);
    brush.rect("#0a0c10", 56.0, 58.0, 88.0, 46.0);
    brush.bookshelves([186.0, 30.0], [54.0, 96.0], 5);
    brush.potted_plant(20.0, 126.0, 50.0, LEAF_GREEN);
}

fn picture_gallery(brush: &mut Brush) {
    for i in 0..7 {
        let y = 30.0 + brush.roll() * 22.0;
        let width = 20.0 + brush.roll() * 8.0;
        let height = 18.0 + brush.roll() * 22.0;
        brush.framed_picture(14.0 + f64::from(i) * 33.0, y, width, height);
    }
    for i in 0..5 {
        let y = 84.0 + brush.roll() * 6.0;
        brush.framed_picture(20.0 + f64::from(i) * 44.0, y, 30.0, 36.0);
    }
}

fn study(brush: &mut Brush) {
    wardrobe(brush, 180.0, 54.0);
    brush.rect("#8a5b32", 20.0, 96.0, 120.0, 6.0);
    brush.rect("#5c3a1f", 24.0, 102.0, 5.0, 24.0);
    brush.rect("#5c3a1f", 130.0, 102.0, 5.0, 24.0);
    brush.rect("#20242a", 58.0, 70.0, 38.0, 24.0);
    brush.rect("#6aa7d8", 60.0, 72.0, 34.0, 19.0);
    brush.ellipse("#ffcf6a", 118.0, 80.0, 8.0, 6.0);
    brush.framed_picture(40.0, 36.0, 50.0, 26.0);
}
