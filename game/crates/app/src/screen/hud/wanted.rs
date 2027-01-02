//! Звёзды розыска в углу экрана.

use std::sync::LazyLock;

use play::police::screen::Stars;
use play::police::wanted::HIGHEST;

use crate::screen::desk::{Desk, progress};
use crate::screen::draw::{Brush, Icon, Shadow, YELLOW};
use crate::screen::layer::{Face, Place};

const STAR: &str = "M12 2.300l2.950 6.250 6.750.9-4.950 4.700 1.250 6.750L12 17.600l-6 3.300 1.250-6.750L2.300 9.450l6.750-.9z";
const SIDE: f64 = 28.0;
const STEP: f64 = 32.0;
const FADE: f64 = 350.0;
const POP: f64 = 500.0;

static ICON: LazyLock<Icon> = LazyLock::new(|| Icon::path(STAR));

#[derive(Clone, Copy, PartialEq)]
struct Star(&'static str);

impl Face for Star {
    const SHADOW: Option<Shadow> = Some(Shadow::TEXT);

    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [SIDE, SIDE]
    }

    fn paint(&self, brush: &mut Brush) {
        brush.icon(&ICON, [0.0, 0.0], SIDE, self.0);
    }
}

/// Помнит, когда звёзды зажглись и погасли.
#[derive(Debug, Default)]
pub struct WantedPanel {
    shown: Stars,
    changed: f64,
    on_since: f64,
    opacity: f64,
    last: f64,
}

impl WantedPanel {
    /// `top`: верхний край звёзд.
    pub fn show(&mut self, desk: &mut Desk, stars: &Stars, top: f64) {
        let passed = (desk.now - std::mem::replace(&mut self.last, desk.now)).clamp(0.0, 100.0);
        if stars.level != self.shown.level && stars.level > 0 {
            self.changed = desk.now;
        }
        if stars.level > 0 {
            if self.opacity == 0.0 {
                self.on_since = desk.now;
            }
            self.shown = stars.clone();
        }
        let way = if stars.level > 0 { passed } else { -passed };
        self.opacity = (self.opacity + way / FADE).clamp(0.0, 1.0);
        if self.opacity == 0.0 {
            return;
        }
        // потерянный игрок: звёзды мигают раз в полсекунды
        let is_dim = self.shown.is_lost && (desk.now - self.on_since) % 1000.0 >= 500.0;
        for index in 0..HIGHEST {
            let (is_on, is_new) = self.shown.star(index);
            let color = match (is_on, is_dim) {
                (true, false) => YELLOW,
                (true, true) => "rgba(255,206,84,.25)",
                (false, _) => "rgba(10,12,15,.5)",
            };
            let scale = if is_new { 2.0 - progress(desk.now, self.changed, POP) } else { 1.0 };
            let x = desk.width() - 24.0 - (HIGHEST - 1 - index) as f64 * STEP - SIDE / 2.0;
            let place = Place::new(x, top + SIDE / 2.0, [0.5, 0.5]).scaled(scale).faded(self.opacity);
            desk.put_one("star", index, Star(color), place);
        }
    }
}
