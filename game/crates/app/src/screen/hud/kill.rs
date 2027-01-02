//! Черепа и очки после убийства.

use std::sync::LazyLock;

use play::kill::KillMark;

use crate::screen::desk::{Desk, keyframes, progress};
use crate::screen::draw::{Brush, Icon, Ink, Shadow, WHITE, YELLOW};
use crate::screen::layer::{Face, Place};

const SHOWN: f64 = 2600.0;
const FADE: f64 = 450.0;
const SKULL_TIME: f64 = 420.0;
const POINTS_TIME: f64 = 300.0;
const SKULL_SIZE: [f64; 2] = [30.0, 34.0];
const SOURCE: &str = include_str!("../../../../../../client/src/kill/index.ts");

static SKULL: LazyLock<Icon> = LazyLock::new(|| {
    let path = SOURCE.split_once("SKULL = '").and_then(|(_, rest)| rest.split_once('\'')).expect("череп есть в игре").0;
    Icon::parse(&format!("<svg viewBox=\"0 0 58 64\">{path}</svg>"))
});

#[derive(PartialEq)]
struct Skull {
    is_head: bool,
}

impl Face for Skull {
    const SHADOW: Option<Shadow> = Some(Shadow { down: 1.0, blur: 4.0, strength: 0.75 });

    fn size(&self, _: &mut Brush) -> [f64; 2] {
        SKULL_SIZE
    }

    fn paint(&self, brush: &mut Brush) {
        let height = SKULL_SIZE[0] * SKULL.size[1] / SKULL.size[0];
        brush.icon(&SKULL, [0.0, (SKULL_SIZE[1] - height) / 2.0], height, if self.is_head { YELLOW } else { WHITE });
    }
}

#[derive(PartialEq)]
struct Line {
    text: String,
    ink: Ink,
}

impl Face for Line {
    const SHADOW: Option<Shadow> = Some(Shadow { down: 1.0, blur: 4.0, strength: 0.85 });

    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        [ruler.width_of(&self.text, &self.ink), self.ink.size * 1.3]
    }

    fn paint(&self, brush: &mut Brush) {
        brush.text(&self.text, 0.0, self.ink.size * 0.65, &self.ink);
    }
}

pub fn show(desk: &mut Desk, mark: &KillMark) {
    let passed = desk.now - mark.since;
    let opacity = 1.0 - progress(passed, SHOWN, FADE);
    if mark.skulls.is_empty() || opacity <= 0.0 {
        return;
    }
    let (middle, bottom) = (desk.width() / 2.0, desk.height() - 112.0);
    let top = bottom - 34.0 - 3.0 - 23.0 - 1.0 - 18.0 - 17.0;
    let count = mark.skulls.len() as f64;
    let step = SKULL_SIZE[0] + 4.0;
    for (index, &is_head) in mark.skulls.iter().enumerate() {
        let is_last = index + 1 == mark.skulls.len();
        let part = if is_last { progress(passed, 0.0, SKULL_TIME) } else { 1.0 };
        let down = keyframes(part, &[(0.0, 44.0), (0.45, -6.0), (0.7, 2.0), (1.0, 0.0)]);
        let scale = keyframes(part, &[(0.0, 0.5), (0.45, 1.4), (0.7, 0.94), (1.0, 1.0)]);
        let seen = keyframes(part, &[(0.0, 0.0), (0.45, 1.0), (1.0, 1.0)]);
        let x = middle + (index as f64 - (count - 1.0) / 2.0) * step;
        desk.put_one("skull", index, Skull { is_head }, Place::new(x, top + 17.0 + down, [0.5, 0.5]).scaled(scale).faded(seen * opacity));
    }
    let bump = keyframes(progress(passed, 0.0, POINTS_TIME), &[(0.0, 1.45), (1.0, 1.0)]);
    let lines = [
        (format!("+{}", mark.points), Ink::new(22.0, 750, WHITE), 48.5, bump),
        (mark.name.clone(), Ink::new(14.0, 600, WHITE), 70.0, 1.0),
        (mark.details.clone(), Ink::new(13.0, 600, YELLOW), 87.5, 1.0),
    ];
    for (index, (text, ink, down, scale)) in lines.into_iter().enumerate() {
        if !text.is_empty() {
            desk.put_one("slain", index, Line { text, ink }, Place::new(middle, top + down, [0.5, 0.5]).scaled(scale).faded(opacity));
        }
    }
}
