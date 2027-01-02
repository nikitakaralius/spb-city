//! Попадания: крест у прицела, дуга в сторону стрелка и полоски над ранеными.

use play::police::screen::LifeBar;
use shared::js::round;

use crate::screen::desk::Desk;
use crate::screen::draw::{Brush, Frame, Icon, Shadow, WHITE};
use crate::screen::layer::{Face, Place};

const RED: &str = "#ff4a32";

/// Крест: твой выстрел попал.
#[derive(PartialEq)]
struct HitCross {
    is_kill: bool,
}

impl Face for HitCross {
    const SHADOW: Option<Shadow> = Some(Shadow { down: 0.0, blur: 2.0, strength: 0.6 });

    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [34.0, 34.0]
    }

    fn paint(&self, brush: &mut Brush) {
        let canvas = &mut brush.canvas;
        canvas.set_stroke_style(if self.is_kill { RED } else { WHITE });
        canvas.set_line_width(3.0);
        canvas.begin_path();
        for [x, y] in [[6.0, 6.0], [28.0, 6.0], [6.0, 28.0], [28.0, 28.0]] {
            canvas.move_to(x, y);
            canvas.line_to(x + if x < 17.0 { 6.0 } else { -6.0 }, y + if y < 17.0 { 6.0 } else { -6.0 });
        }
        canvas.stroke();
    }
}

#[derive(PartialEq)]
struct Arc;

impl Face for Arc {
    const SHADOW: Option<Shadow> = Some(Shadow { down: 0.0, blur: 4.0, strength: 0.5 });

    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [220.0, 24.0]
    }

    fn paint(&self, brush: &mut Brush) {
        let mark = r#"<svg viewBox="0 0 220 220"><path fill="none" stroke-width="7" d="M82 14a100 100 0 0 1 56 0"/></svg>"#;
        brush.icon(&Icon::parse(mark), [0.0, 0.0], 220.0, RED);
    }
}

#[derive(PartialEq)]
struct Wounded {
    health: f64,
}

impl Face for Wounded {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [46.0, 7.0]
    }

    fn paint(&self, brush: &mut Brush) {
        brush.fill(Frame::new(0.0, 0.0, 46.0, 7.0), 4.0, "rgba(14,16,19,.6)");
        brush.clip(Frame::new(1.0, 1.0, 44.0, 5.0), 3.0);
        brush.fill(Frame::new(1.0, 1.0, 0.44 * self.health, 5.0), 0.0, "#ff6a4d");
        brush.canvas.restore();
    }
}

/// Крест попадания: видимость и был ли это последний выстрел.
pub fn show_hit(desk: &mut Desk, opacity: f64, is_kill: bool) {
    let [x, y] = desk.center();
    desk.put("hit", HitCross { is_kill }, Place::new(x, y, [0.5, 0.5]).faded(opacity));
}

/// Дуга у прицела: угол от взгляда и видимость.
pub fn show_arrow(desk: &mut Desk, (turn, opacity): (f64, f64)) {
    let [x, y] = desk.center();
    desk.put("shotby", Arc, Place::new(x, y, [0.5, 110.0 / 24.0]).turned(turn).faded(opacity));
}

pub fn show_wounded(desk: &mut Desk, bars: &[LifeBar]) {
    for (index, bar) in bars.iter().enumerate() {
        let at = [bar.at[0] * desk.width(), bar.at[1] * desk.height()];
        desk.put_one("coplife", index, Wounded { health: round(bar.health) }, Place::new(at[0], at[1], [0.5, 1.0]).scaled(bar.scale));
    }
}
