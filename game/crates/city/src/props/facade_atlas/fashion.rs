//! Узкие витрины: манекены, ёлка, цветы, свечи. 128 на 128.

use super::brush::{Brush, LEAF_GREEN};

pub const WINDOWS: &[fn(&mut Brush)] = &[
    |brush| mannequin(brush, 64.0, "#7c2f35", Hair::Long, Pose::Straight),
    |brush| mannequin(brush, 64.0, "#3b5168", Hair::Short, Pose::HoldingCup),
    |brush| mannequin(brush, 60.0, "#c8bfae", Hair::Long, Pose::Waving),
    |brush| {
        mannequin(brush, 42.0, "#40533c", Hair::Short, Pose::Straight);
        mannequin(brush, 86.0, "#a8654a", Hair::Long, Pose::HoldingCup);
    },
    |brush| mannequin(brush, 64.0, "#d6d2c8", Hair::Short, Pose::Straight),
    |brush| brush.fir_tree(64.0, 127.0, 112.0),
    |brush| brush.potted_plant(64.0, 127.0, 110.0, LEAF_GREEN),
    floor_lamp,
    |brush| {
        floor_plant(brush, 24.0, 46.0, "#3d6b2f");
        floor_plant(brush, 62.0, 60.0, "#54803a");
        floor_plant(brush, 102.0, 40.0, "#2f5a34");
    },
    |brush| {
        floor_plant(brush, 50.0, 72.0, "#3d6b2f");
        floor_plant(brush, 104.0, 44.0, LEAF_GREEN);
    },
    |brush| {
        flower_vase(brush, 40.0, "#4d7a8c");
        for i in 0..4 {
            let i = f64::from(i);
            let color = brush.pick_goods();
            brush.rect(color, 72.0, 122.0 - i * 6.0, 34.0 - i * 2.0, 5.0);
        }
    },
    |brush| floor_plant(brush, 64.0, 92.0, "#2f5a34"),
    |brush| {
        floor_plant(brush, 30.0, 70.0, "#4a7a3a");
        brush.rect("#c9d6d8", 70.0, 100.0, 16.0, 28.0);
        brush.rect("#8c5a2a", 92.0, 96.0, 10.0, 32.0);
    },
    candles,
    |brush| {
        flower_vase(brush, 88.0, "#a8505a");
        floor_plant(brush, 34.0, 52.0, LEAF_GREEN);
    },
    |brush| {
        for i in 0..4 {
            let x = 20.0 + f64::from(i) * 29.0;
            brush.ellipse("#b8d0c8", x, 114.0, 8.0, 13.0);
            brush.rect("#c8a040", x - 6.0, 99.0, 12.0, 4.0);
        }
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hair {
    Short,
    Long,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pose {
    Straight,
    HoldingCup,
    Waving,
}

fn mannequin(brush: &mut Brush, x: f64, cloth: &str, hair: Hair, pose: Pose) {
    const SKIN: &str = "#b98a6a";
    const LONG_HAIR: &str = "#5a3a1f";
    brush.rect("#22252c", x - 10.0, 70.0, 20.0, 58.0);
    brush.ctx.set_fill_style(cloth);
    brush.ctx.begin_path();
    brush.ctx.round_rect(x - 15.0, 29.0, 30.0, 48.0, 9.0);
    brush.ctx.fill();
    brush.round_lines(8.0, cloth);
    brush.stroke_outline(&[[x - 13.0, 36.0], [x - 18.0, 56.0], [x - 15.0, 74.0]]);
    brush.stroke_outline(&match pose {
        Pose::HoldingCup => [[x + 13.0, 36.0], [x + 21.0, 52.0], [x + 11.0, 40.0]],
        Pose::Waving => [[x + 13.0, 36.0], [x + 24.0, 50.0], [x + 30.0, 38.0]],
        Pose::Straight => [[x + 13.0, 36.0], [x + 18.0, 56.0], [x + 14.0, 74.0]],
    });
    brush.rect(SKIN, x - 4.0, 20.0, 8.0, 12.0);
    brush.ellipse(SKIN, x, 14.0, 8.0, 10.0);
    match hair {
        Hair::Short => brush.ellipse("#2a1d14", x, 9.0, 9.0, 6.0),
        Hair::Long => {
            brush.ellipse(LONG_HAIR, x, 9.0, 9.0, 8.0);
            brush.rect(LONG_HAIR, x - 9.0, 9.0, 4.0, 20.0);
            brush.rect(LONG_HAIR, x + 5.0, 9.0, 4.0, 20.0);
        }
    }
    if pose == Pose::HoldingCup {
        brush.rect("#eee", x + 6.0, 34.0, 7.0, 8.0);
    }
}

fn floor_plant(brush: &mut Brush, x: f64, size: f64, leaf_color: &str) {
    brush.potted_plant(x, 127.0, size, leaf_color);
}

fn flower_vase(brush: &mut Brush, x: f64, color: &str) {
    brush.ellipse(color, x, 114.0, 8.0, 12.0);
    brush.rect(color, x - 4.0, 98.0, 8.0, 8.0);
    for i in 0..5 {
        let i = f64::from(i);
        let drop = (i - 2.0).abs() * 5.0;
        let blossom = brush.pick(&["#d8404a", "#f2c14e", "#f3f0ea", "#c46ac8"]);
        brush.circle(blossom, x - 16.0 + i * 8.0, 78.0 + drop, 6.0);
        brush.ctx.set_stroke_style(LEAF_GREEN);
        brush.ctx.set_line_width(2.0);
        brush.stroke_outline(&[[x, 100.0], [x - 16.0 + i * 8.0, 82.0 + drop]]);
    }
}

fn floor_lamp(brush: &mut Brush) {
    brush.rect("#3a2c20", 63.0, 40.0, 3.0, 86.0);
    brush.filled_outline("#ffd9a0", &[[48.0, 42.0], [80.0, 42.0], [73.0, 18.0], [55.0, 18.0]]);
    brush.rect("#3a2c20", 52.0, 124.0, 24.0, 4.0);
}

fn candles(brush: &mut Brush) {
    for (i, height) in [16.0, 24.0, 11.0].into_iter().enumerate() {
        let x = 34.0 + i as f64 * 30.0;
        brush.rect("#f0ead8", x - 4.0, 120.0 - height, 8.0, height);
        brush.ellipse("#ffc860", x, 115.0 - height, 2.6, 5.0);
    }
    brush.filled_outline("#b8923a", &[[6.0, 120.0], [122.0, 120.0], [100.0, 127.0], [28.0, 127.0]]);
}
