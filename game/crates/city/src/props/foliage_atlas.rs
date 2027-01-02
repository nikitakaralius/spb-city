//! Атлас веток, листьев, хвои и цветов: 16 клеток, 4 в ряд. В красном и зелёном наклон листа, в синем свет.

use canvas::{Canvas, LineCap, Studio};
use shared::art::ShopArtRandom;
use shared::js::{self, clamped_u8, cos, int32, max, min, pow, sin};
use shared::math::length2;
use shared::random::Random;

/// Рисует атлас `size` на `size`: RGBA, цвет умножен на прозрачность.
pub fn build_foliage_atlas(studio: &Studio, size: u32) -> Vec<u8> {
    let cell_size = f64::from(size) / 4.0;
    let mut atlas = FoliageAtlas { ctx: studio.canvas(size, size), random: ShopArtRandom::new(77.0), cell_size };
    for cell in 0..16 {
        atlas.draw_cell(cell);
    }
    let mut pixels = atlas.ctx.image_data().data;
    for pixel in pixels.as_chunks_mut::<4>().0 {
        let alpha = f64::from(pixel[3]) / 255.0;
        for channel in &mut pixel[..3] {
            *channel = clamped_u8(f64::from(*channel) * alpha);
        }
    }
    pixels
}

#[derive(Clone, Copy)]
enum Leaf {
    Heart,
    Birch,
    Delta,
    Maple,
    Ivy,
}

const MAPLE: [[f64; 2]; 13] = [
    [0.0, 0.0],
    [0.16, 0.07],
    [0.48, -0.06],
    [0.42, 0.14],
    [0.52, 0.2],
    [0.38, 0.28],
    [0.66, 0.5],
    [0.46, 0.5],
    [0.44, 0.62],
    [0.2, 0.5],
    [0.25, 0.76],
    [0.13, 0.74],
    [0.0, 1.0],
];

const IVY: [[f64; 2]; 7] = [[0.0, 0.1], [0.2, -0.02], [0.44, 0.1], [0.32, 0.3], [0.54, 0.5], [0.26, 0.52], [0.0, 1.0]];

impl Leaf {
    /// Правая половина листа, черешок внизу.
    fn trace(self, ctx: &mut Canvas) {
        match self {
            Self::Heart => {
                ctx.move_to(0.0, 0.08);
                ctx.bezier_curve_to(0.16, -0.07, 0.54, 0.03, 0.47, 0.42);
                ctx.bezier_curve_to(0.4, 0.7, 0.13, 0.8, 0.0, 1.0);
            }
            Self::Birch => {
                ctx.move_to(0.0, 0.0);
                ctx.line_to(0.3, 0.24);
                ctx.bezier_curve_to(0.4, 0.4, 0.14, 0.75, 0.0, 1.0);
            }
            Self::Delta => {
                ctx.move_to(0.0, 0.06);
                ctx.bezier_curve_to(0.3, -0.04, 0.52, 0.12, 0.42, 0.34);
                ctx.bezier_curve_to(0.32, 0.6, 0.1, 0.8, 0.0, 1.0);
            }
            Self::Maple => MAPLE.iter().for_each(|&[x, y]| ctx.line_to(x, y)),
            Self::Ivy => IVY.iter().for_each(|&[x, y]| ctx.line_to(x, y)),
        }
    }
}

fn encode_color(normal_x: f64, normal_y: f64, light: f64) -> String {
    format!("rgb({},{},{})", int32(128.0 + normal_x * 127.0), int32(128.0 + normal_y * 127.0), int32(light * 255.0))
}

/// Ветка: начало, конец и куда смотрит.
struct Twig {
    from: [f64; 2],
    to: [f64; 2],
    angle: f64,
}

struct FoliageAtlas {
    ctx: Canvas,
    random: ShopArtRandom,
    cell_size: f64,
}

impl FoliageAtlas {
    fn roll(&mut self) -> f64 {
        self.random.unit()
    }

    fn draw_cell(&mut self, cell: u32) {
        let (left, row) = (f64::from(cell % 4) * self.cell_size, f64::from(cell >> 2));
        let size = self.cell_size;
        self.ctx.save();
        self.ctx.begin_path();
        self.ctx.rect(left, row * size, size, size);
        self.ctx.clip();
        self.ctx.translate(left, (row + 1.0) * size);
        self.ctx.scale(size, -size);
        match cell {
            0 => self.leafy_branch(Leaf::Heart, 430, 0.066, 0.0),
            1 => self.leafy_branch(Leaf::Heart, 300, 0.072, 0.0),
            2 => self.leafy_branch(Leaf::Maple, 290, 0.094, 0.0),
            3 => self.leafy_branch(Leaf::Maple, 210, 0.1, 0.0),
            4 => self.leafy_branch(Leaf::Birch, 430, 0.052, 0.3),
            5 => self.leafy_branch(Leaf::Birch, 320, 0.055, 0.3),
            6 => self.leafy_branch(Leaf::Delta, 400, 0.064, 0.0),
            7 => self.leafy_branch(Leaf::Heart, 210, 0.115, 0.0),
            8 => self.fir_branch(),
            9 => self.lilac_branch(),
            10 => self.bare_tree(0.0, 4, 0.017),
            11 => {
                self.bare_tree(0.9, 4, 0.012);
                self.bare_tree(0.7, 3, 0.01);
            }
            12 => self.ivy(),
            13 => self.fallen_leaves(),
            14 => self.hedge(),
            _ => self.daisies(),
        }
        self.ctx.restore();
    }

    #[expect(clippy::too_many_arguments, reason = "место, поворот и вид одного листа")]
    fn leaf(&mut self, shape: Leaf, x: f64, y: f64, angle: f64, size: f64, light: f64, tilt_range: f64) {
        let tilt_x = (self.roll() - 0.5) * 2.0 * tilt_range;
        let tilt_y = (self.roll() - 0.5) * 2.0 * tilt_range;
        let narrow = 0.7 + self.roll() * 0.35;
        let ctx = &mut self.ctx;
        ctx.save();
        ctx.translate(x, y);
        ctx.rotate(angle);
        ctx.scale(size * narrow, size);
        let (c, s) = (cos(angle), sin(angle));
        for half in [1.0, -1.0] {
            ctx.save();
            ctx.scale(half, 1.0);
            ctx.begin_path();
            ctx.move_to(0.0, 0.0);
            shape.trace(ctx);
            ctx.close_path();
            let shade = if half > 0.0 { 1.0 } else { 0.9 };
            ctx.set_fill_style(encode_color(tilt_x + half * c * 0.28, tilt_y + half * s * 0.28, min(1.0, light * shade)));
            ctx.fill();
            ctx.restore();
        }
        ctx.set_stroke_style(encode_color(tilt_x, tilt_y, light * 0.8));
        ctx.set_line_width(0.035);
        ctx.begin_path();
        ctx.move_to(0.0, -0.18);
        ctx.line_to(0.0, 0.9);
        ctx.stroke();
        if self.cell_size > 300.0 && size > 0.045 {
            ctx.set_stroke_style(encode_color(tilt_x, tilt_y, light * 0.87));
            ctx.set_line_width(0.022);
            ctx.begin_path();
            for side in [1.0, -1.0] {
                for vein in 0..4 {
                    let vein = f64::from(vein);
                    ctx.move_to(0.0, 0.1 + vein * 0.17);
                    ctx.line_to(side * (0.34 - 0.05 * vein), 0.3 + vein * 0.17);
                }
            }
            ctx.stroke();
        }
        ctx.restore();
    }

    fn twig(&mut self, [x0, y0]: [f64; 2], [x1, y1]: [f64; 2], width: f64, light: f64) {
        let span = js::or(length2(x1 - x0, y1 - y0), 1.0);
        let (normal_x, normal_y) = (-(y1 - y0) / span, (x1 - x0) / span);
        let ctx = &mut self.ctx;
        ctx.set_line_cap(LineCap::Round);
        ctx.set_stroke_style(encode_color(0.0, 0.0, light));
        ctx.set_line_width(width);
        ctx.begin_path();
        ctx.move_to(x0, y0);
        ctx.line_to(x1, y1);
        ctx.stroke();
        for side in [1.0, -1.0] {
            ctx.set_stroke_style(encode_color(normal_x * side * 0.9, normal_y * side * 0.9, light));
            ctx.set_line_width(width * 0.55);
            ctx.set_line_cap(LineCap::Round);
            ctx.begin_path();
            ctx.move_to(x0 + normal_x * side * width * 0.25, y0 + normal_y * side * width * 0.25);
            ctx.line_to(x1 + normal_x * side * width * 0.25, y1 + normal_y * side * width * 0.25);
            ctx.stroke();
        }
    }

    #[expect(clippy::too_many_arguments, reason = "веточка растёт из веточки")]
    fn grow_twig(&mut self, twigs: &mut Vec<Twig>, from: [f64; 2], angle: f64, reach: f64, width: f64, depth: u32, droop: f64) {
        let [x, y] = from;
        let to = [x - sin(angle) * reach, y + cos(angle) * reach - droop * reach * sin(angle).abs()];
        if to[0] < 0.06 || to[0] > 0.94 || to[1] > 0.95 || to[1] < 0.02 {
            return;
        }
        self.twig(from, to, width, 0.2);
        twigs.push(Twig { from, to, angle });
        if depth == 0 {
            return;
        }
        for fork in 0..3 {
            let t = 0.45 + 0.27 * f64::from(fork);
            let side = if fork % 2 == 1 { 1.0 } else { -1.0 };
            let turn = angle + side * (0.55 + self.roll() * 0.6);
            let turn = turn + if fork == 2 { (self.roll() - 0.5) * 1.1 } else { 0.0 };
            let length = reach * (0.62 + self.roll() * 0.2);
            self.grow_twig(twigs, [x + (to[0] - x) * t, y + (to[1] - y) * t], turn, length, width * 0.65, depth - 1, droop);
        }
    }

    fn leafy_branch(&mut self, shape: Leaf, leaf_count: u32, leaf_size: f64, droop: f64) {
        let mut twigs = vec![];
        let lean = (self.roll() - 0.5) * 0.2;
        self.grow_twig(&mut twigs, [0.5, 0.0], lean, 0.4, 0.013, 4, droop);
        for i in 0..leaf_count {
            let pick = pow(self.roll(), 0.75) * twigs.len() as f64;
            let twig = &twigs[(pick as usize).min(twigs.len() - 1)];
            let t = self.random.unit();
            let x = twig.from[0] + (twig.to[0] - twig.from[0]) * t;
            let y = twig.from[1] + (twig.to[1] - twig.from[1]) * t;
            if length2(x - 0.5, y - 0.5) > 0.49 {
                continue;
            }
            let light = 0.43 + 0.57 * pow(f64::from(i) / f64::from(leaf_count), 1.3) * (0.6 + self.roll() * 0.45);
            let angle = twig.angle + (self.roll() - 0.5) * 2.6 + droop * if self.roll() < 0.6 { 2.2 } else { 0.0 };
            let size = leaf_size * (0.7 + self.roll() * 0.55);
            self.leaf(shape, x, y, angle, size, light, 0.5);
        }
    }

    fn needle_twig(&mut self, [x, y]: [f64; 2], angle: f64, reach: f64, width: f64) {
        let (end_x, end_y) = (x - sin(angle) * reach, y + cos(angle) * reach);
        let needle_count = int32(reach / 0.0085);
        for layer in 0..2 {
            for i in 0..needle_count {
                let t = f64::from(i) / f64::from(needle_count);
                let side = if i % 2 == 1 { 1.0 } else { -1.0 };
                let needle_angle = angle + side * (0.55 + self.roll() * 0.45);
                let needle_length = 0.034 * (1.0 - t * 0.35) * (0.8 + self.roll() * 0.4);
                let (needle_x, needle_y) = (x + (end_x - x) * t, y + (end_y - y) * t);
                let normal_x = -sin(needle_angle) * 0.5 + (self.roll() - 0.5) * 0.4;
                let shade = if layer == 1 { 1.0 } else { 0.5 };
                let light = 0.42 + 0.45 * self.roll() * shade + 0.1 * t;
                let ctx = &mut self.ctx;
                ctx.set_stroke_style(encode_color(normal_x, cos(needle_angle) * 0.5, light));
                ctx.set_line_width(0.0062);
                ctx.begin_path();
                ctx.move_to(needle_x, needle_y);
                ctx.line_to(needle_x - sin(needle_angle) * needle_length, needle_y + cos(needle_angle) * needle_length);
                ctx.stroke();
            }
        }
        self.twig([x, y], [end_x, end_y], width, 0.18);
    }

    fn fir_branch(&mut self) {
        for i in 0..15 {
            let y = 0.03 + f64::from(i) * 0.056;
            let reach = 0.46 * sin(min(1.0, (1.02 - y) * 1.35) * 1.5) * (0.8 + self.roll() * 0.25);
            for side in [1.0, -1.0] {
                let angle = side * (0.95 - 0.3 * y + self.roll() * 0.15);
                self.needle_twig([0.5, y], angle, reach, 0.006);
                if reach > 0.2 {
                    for fork in [1.0, -1.0] {
                        let from = [0.5 - sin(angle) * reach * 0.5, y + cos(angle) * reach * 0.5];
                        self.needle_twig(from, angle + fork * 0.6, reach * 0.42, 0.004);
                    }
                }
            }
        }
        self.needle_twig([0.5, 0.0], 0.0, 0.96, 0.014);
    }

    fn lilac_branch(&mut self) {
        self.leafy_branch(Leaf::Heart, 95, 0.16, 0.0);
        for _ in 0..9 {
            let x = 0.2 + self.roll() * 0.6;
            let y = 0.35 + self.roll() * 0.42;
            let tilt = (self.roll() - 0.5) * 0.9;
            for _ in 0..150 {
                let t = self.roll();
                let half_width = 0.055 * (1.0 - t * 0.8);
                let across = (self.roll() - 0.5) * 2.0 * half_width;
                let along = t * 0.2;
                let normal_x = (self.roll() - 0.5) * 1.2;
                let normal_y = (self.roll() - 0.5) * 1.2;
                let light = 0.74 + 0.26 * self.roll();
                self.ctx.set_fill_style(encode_color(normal_x, normal_y, light));
                self.ctx.begin_path();
                let blossom_x = x + across * cos(tilt) - along * sin(tilt);
                self.ctx.arc(blossom_x, y + across * sin(tilt) + along * cos(tilt), 0.0075, 0.0, 7.0);
                self.ctx.fill();
            }
        }
    }

    #[expect(clippy::too_many_arguments, reason = "ветвь растёт из ветви")]
    fn grow_limb(&mut self, from: [f64; 2], mut angle: f64, reach: f64, width: f64, depth: u32, bend: f64) {
        let mut tip = from;
        for i in 0..4 {
            let next = [tip[0] - sin(angle) * reach / 4.0, tip[1] + cos(angle) * reach / 4.0];
            if next[0] < 0.03 || next[0] > 0.97 || next[1] > 0.97 || next[1] < 0.01 {
                return;
            }
            self.twig(tip, next, width, 0.22);
            tip = next;
            angle += (self.roll() - 0.5) * 0.28;
            if bend != 0.0 {
                angle += if angle > 0.0 { 1.0 } else { -1.0 } * bend * 0.22;
            }
            if depth > 0 && i > 0 && self.roll() < 0.93 {
                let side = if i % 2 == 1 { 1.0 } else { -1.0 };
                let turn = angle + side * (0.4 + self.roll() * 0.5);
                let length = reach * (0.55 + self.roll() * 0.25);
                self.grow_limb(tip, turn, length, max(width * 0.66, 0.0045), depth - 1, bend);
            }
        }
        if depth > 0 {
            self.grow_limb(tip, angle, reach * 0.7, max(width * 0.7, 0.0045), depth - 1, bend);
        }
    }

    fn bare_tree(&mut self, bend: f64, depth: u32, width: f64) {
        let lean = (self.roll() - 0.5) * 0.15;
        self.grow_limb([0.5, 0.0], lean, 0.44, width, depth, bend);
    }

    fn ivy(&mut self) {
        for i in 0..150 {
            let angle = self.roll() * 6.28;
            let radius = self.roll().sqrt() * 0.43;
            let turn = 3.1 + (self.roll() - 0.5) * 1.5;
            let size = 0.12 * (0.7 + self.roll() * 0.6);
            let light = 0.5 + 0.5 * (f64::from(i) / 150.0);
            self.leaf(Leaf::Ivy, 0.5 + cos(angle) * radius, 0.5 + sin(angle) * radius, turn, size, light, 0.35);
        }
    }

    fn fallen_leaves(&mut self) {
        for i in 0..520 {
            let angle = self.roll() * 6.28;
            let radius = 0.47 * self.roll().sqrt();
            let shape = if i % 3 != 0 { Leaf::Heart } else { Leaf::Maple };
            let turn = self.roll() * 6.28;
            let size = 0.026 + self.roll() * 0.02;
            let light = 0.5 + self.roll() * 0.5;
            self.leaf(shape, 0.5 + cos(angle) * radius, 0.5 + sin(angle) * radius, turn, size, light, 0.5);
        }
    }

    /// Сплошная листва: листья у края повторяются с другой стороны, чтобы клетку можно было класть подряд.
    fn hedge(&mut self) {
        for i in 0..620 {
            let x = self.roll();
            let y = self.roll();
            let angle = self.roll() * 6.28;
            let size = 0.07 + self.roll() * 0.05;
            let light = 0.42 + 0.58 * (f64::from(i) / 620.0) * (0.7 + self.roll() * 0.3);
            let saved = self.random.clone();
            for wrap_x in [0.0, if x < 0.15 { 1.0 } else { -1.0 }] {
                for wrap_y in [0.0, if y < 0.15 { 1.0 } else { -1.0 }] {
                    if (wrap_x < 0.0 && x < 0.85) || (wrap_y < 0.0 && y < 0.85) {
                        continue;
                    }
                    self.random = saved.clone();
                    self.leaf(Leaf::Heart, x + wrap_x, y + wrap_y, angle, size, light, 0.6);
                }
            }
        }
    }

    fn daisies(&mut self) {
        for _ in 0..26 {
            let x = 0.1 + self.roll() * 0.8;
            let height = 0.35 + self.roll() * 0.45;
            let lean = (self.roll() - 0.5) * 0.16;
            self.twig([x, 0.0], [x + lean, height], 0.008, 0.5);
            for i in 0..3 {
                let i = f64::from(i);
                let angle = (self.roll() - 0.5) * 2.4;
                let light = 0.55 + self.roll() * 0.2;
                self.leaf(Leaf::Birch, x + lean * 0.3 * i, height * 0.25 * i, angle, 0.16, light, 0.5);
            }
            for i in 0..6 {
                let angle = f64::from(i) * 1.047 + self.roll() * 0.3;
                let light = 0.86 + self.roll() * 0.14;
                self.ctx.set_fill_style(encode_color(cos(angle) * 0.5, sin(angle) * 0.5, light));
                self.ctx.begin_path();
                self.ctx.ellipse(x + lean + cos(angle) * 0.032, height + sin(angle) * 0.032, 0.034, 0.022, angle, 0.0, 7.0);
                self.ctx.fill();
            }
            self.ctx.set_fill_style(encode_color(0.0, 0.0, 0.74));
            self.ctx.begin_path();
            self.ctx.arc(x + lean, height, 0.018, 0.0, 7.0);
            self.ctx.fill();
        }
    }
}
