//! Предметы, которые повторяются в разных витринах.

use canvas::{Canvas, LineCap, LineJoin};
use shared::art::{self, BLOSSOM_COLORS, GOODS_COLORS, Paint, ShopArtRandom};
use shared::js::{cos, sin};
use shared::random::Random;

/// Кисть одной витрины: холст и её случай.
pub struct Brush<'a> {
    pub ctx: &'a mut Canvas,
    pub random: ShopArtRandom,
}

pub const LEAF_GREEN: &str = "#3d6b2f";
pub const BOTTLE_COLORS: [&str; 6] = ["#2f5a34", "#7a3b1e", "#c9a24a", "#5b1f2a", "#a8c4b8", "#2a3f5e"];

impl Brush<'_> {
    pub fn roll(&mut self) -> f64 {
        self.random.unit()
    }

    pub fn pick(&mut self, colors: &[&'static str]) -> &'static str {
        self.random.pick(colors)
    }

    pub fn pick_goods(&mut self) -> &'static str {
        self.pick(&GOODS_COLORS)
    }

    pub fn pick_blossom(&mut self) -> &'static str {
        self.pick(&BLOSSOM_COLORS)
    }

    pub fn pick_cloth(&mut self) -> &'static str {
        self.pick(&[GOODS_COLORS.as_slice(), &BLOSSOM_COLORS].concat())
    }

    pub fn rect(&mut self, color: &str, x: f64, y: f64, width: f64, height: f64) {
        art::paint_rect(self.ctx, color, x, y, width, height);
    }

    pub fn ellipse(&mut self, color: &str, x: f64, y: f64, radius_x: f64, radius_y: f64) {
        art::paint_ellipse(self.ctx, color, x, y, radius_x, radius_y);
    }

    pub fn circle(&mut self, color: &str, x: f64, y: f64, radius: f64) {
        self.ellipse(color, x, y, radius, radius);
    }

    pub fn bookshelves(&mut self, at: [f64; 2], size: [f64; 2], shelves: u32) {
        art::paint_bookshelves(self.ctx, &mut self.random, at, size, shelves);
    }

    pub fn dress(&mut self, x: f64, y: f64, height: f64, color: &str) {
        art::paint_dress(self.ctx, x, y, height, color);
    }

    pub fn bouquet(&mut self, x: f64, y: f64, radius: f64, color: &str) {
        art::paint_bouquet(self.ctx, &mut self.random, x, y, radius, color);
    }

    pub fn filled_outline(&mut self, color: &str, points: &[[f64; 2]]) {
        self.ctx.set_fill_style(color);
        self.ctx.begin_path();
        self.ctx.add_outline(points);
        self.ctx.fill();
    }

    pub fn stroke_outline(&mut self, points: &[[f64; 2]]) {
        self.ctx.begin_path();
        self.ctx.add_outline(points);
        self.ctx.stroke();
    }

    pub fn framed_picture(&mut self, x: f64, y: f64, width: f64, height: f64) {
        let frame = self.pick(&["#8a6a2c", "#3a2618", "#c8b98c"]);
        self.rect(frame, x - 2.0, y - 2.0, width + 4.0, height + 4.0);
        let mut sky = self.ctx.create_linear_gradient(0.0, y, 0.0, y + height);
        sky.add_color_stop(0.0, self.pick(&["#a9b8bd", "#c7a77c", "#5a7383"]));
        sky.add_color_stop(1.0, self.pick(&["#4c5a3a", "#6b4630", "#29384a"]));
        self.ctx.set_fill_style(sky);
        self.ctx.fill_rect(x, y, width, height);
        let color = self.pick_goods();
        let spot = x + width * self.roll();
        self.ellipse(color, spot, y + height * 0.7, width * 0.2, height * 0.22);
    }

    /// Растение в горшке с поникшими листьями.
    pub fn potted_plant(&mut self, x: f64, y: f64, size: f64, leaf_color: &str) {
        self.rect("#a5583a", x - size * 0.13, y - size * 0.22, size * 0.26, size * 0.22);
        for _ in 0..16 {
            let angle = self.roll() * 3.1 + 3.2;
            let reach = size * (0.35 + 0.45 * self.roll());
            let (c, s) = (cos(angle), sin(angle));
            self.ctx.set_stroke_style(leaf_color);
            self.ctx.set_line_width(size * 0.05);
            self.ctx.begin_path();
            self.ctx.move_to(x, y - size * 0.2);
            self.ctx.quadratic_curve_to(x + c * reach * 0.5, y - size * 0.3 + s * reach * 0.9, x + c * reach, y - size * 0.25 + s * reach);
            self.ctx.stroke();
            self.ellipse(leaf_color, x + c * reach, y - size * 0.25 + s * reach, size * 0.07, size * 0.05);
        }
    }

    /// Новогодняя ёлка с игрушками и звездой.
    pub fn fir_tree(&mut self, x: f64, ground_y: f64, height: f64) {
        for tier in 0..5 {
            let half_width = height * (0.12 + 0.075 * f64::from(tier));
            let tier_y = ground_y - height + height * 0.17 * f64::from(tier);
            self.filled_outline(
                if tier % 2 == 1 { "#1d4a28" } else { "#245a30" },
                &[[x, tier_y - height * 0.06], [x + half_width, tier_y + height * 0.24], [x - half_width, tier_y + height * 0.24]],
            );
        }
        for _ in 0..34 {
            let t = self.roll();
            let spread = height * (0.05 + 0.4 * t);
            let color = self.pick(&["#ffd04a", "#ff4a3a", "#4ab0ff", "#fff2c0", "#ff7ad0"]);
            let ball_x = x + (self.roll() - 0.5) * spread * 1.6;
            self.circle(color, ball_x, ground_y - height * 0.95 + t * height * 0.86, height * 0.018);
        }
        self.circle("#ffe070", x, ground_y - height * 1.03, height * 0.035);
        self.rect("#4a2f1c", x - height * 0.03, ground_y - height * 0.09, height * 0.06, height * 0.09);
    }

    pub fn round_lines(&mut self, width: f64, color: &str) {
        self.ctx.set_line_width(width);
        self.ctx.set_line_join(LineJoin::Round);
        self.ctx.set_line_cap(LineCap::Round);
        self.ctx.set_stroke_style(color);
    }

    pub fn bottle(&mut self, x: f64, bottom_y: f64, height: f64, color: &str) {
        self.rect(color, x, bottom_y - height * 0.7, 4.0, height * 0.7);
        self.rect(color, x + 1.2, bottom_y - height, 1.6, height * 0.35);
        self.rect("rgba(255,255,255,.55)", x + 0.6, bottom_y - height * 0.45, 2.6, height * 0.2);
    }

    pub fn bread_loaf(&mut self, x: f64, y: f64, radius: f64) {
        let color = self.pick(&["#b8752e", "#d29a4a", "#8f5522"]);
        self.ellipse(color, x, y - radius * 0.45, radius, radius * 0.5);
        self.ctx.set_stroke_style("rgba(255,230,180,.7)");
        self.ctx.set_line_width(1.0);
        for cut in [-0.4, 0.0, 0.4] {
            self.stroke_outline(&[[x + cut * radius - 1.0, y - radius * 0.7], [x + cut * radius + 2.0, y - radius * 0.35]]);
        }
    }

    /// Горшок или ведро под букет.
    pub fn flower_pot(&mut self, x: f64, y: f64, width: f64, height: f64) {
        let color = self.pick(&["#6b7a80", "#a5583a", "#cfd4d2"]);
        self.rect(color, x, y, width, height);
    }
}
