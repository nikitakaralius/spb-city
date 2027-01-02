use shared::js::{round, sin};
use std::f64::consts::PI;

use crate::screen::desk::Desk;
use crate::screen::draw::{Brush, Frame, Icon};
use crate::screen::layer::{Face, Place};

const HEIGHT: f64 = 26.0;
/// Столько миллисекунд потерянное держится белым, а потом тает.
const LOST_HOLD: f64 = 250.0;
const LOST_TIME: f64 = 500.0;
const FADE: f64 = 300.0;
const STEPS: f64 = 400.0;

/// Полоса запаса: здоровье, силы, заряд.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Bar {
    width: f64,
    left: f64,
    lost: f64,
    color: &'static str,
}

impl Face for Bar {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [self.width, 14.0]
    }

    fn paint(&self, brush: &mut Brush) {
        brush.fill(Frame::new(0.0, 0.0, self.width, 14.0), 0.0, "rgba(14,16,19,.5)");
        if self.lost > self.left {
            brush.fill(Frame::new(0.0, 0.0, self.width * self.lost, 14.0), 0.0, "#fff");
        }
        brush.fill(Frame::new(0.0, 0.0, self.width * self.left, 14.0), 0.0, self.color);
    }
}

#[derive(Clone, PartialEq)]
struct Badge {
    icon: Icon,
    color: &'static str,
}

impl Face for Badge {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [HEIGHT, HEIGHT]
    }

    fn paint(&self, brush: &mut Brush) {
        brush.disc([13.0, 13.0], 13.0, "#24262b");
        brush.icon(&self.icon, [5.0, 5.0], 16.0, self.color);
    }
}

/// Как полоса выглядит.
#[derive(Clone, Debug, PartialEq)]
pub struct MeterLook {
    pub name: &'static str,
    pub icon: Icon,
    pub color: &'static str,
    pub width: f64,
    /// Потерянное разом недолго видно белым.
    pub shows_loss: bool,
}

/// Полоса с памятью: помнит, сколько было, и плавно гаснет.
#[derive(Clone, Debug)]
pub struct Meter {
    look: MeterLook,
    left: f64,
    lost: f64,
    lost_since: f64,
    seen_at: f64,
}

impl Meter {
    pub const fn new(look: MeterLook) -> Self {
        Self { look, left: 1.0, lost: 1.0, lost_since: f64::NEG_INFINITY, seen_at: f64::NEG_INFINITY }
    }

    fn follow(&mut self, left: f64, now: f64) {
        if left < self.left && self.shown_loss(now) <= self.left {
            self.lost = self.left;
            self.lost_since = now;
        }
        self.left = left;
    }

    fn shown_loss(&self, now: f64) -> f64 {
        let part = ((now - self.lost_since - LOST_HOLD) / LOST_TIME).clamp(0.0, 1.0);
        self.lost + (self.left - self.lost) * part * (2.0 - part)
    }

    /// Показывает полосу верхним левым углом в точке. Возвращает, видна ли она. `is_low`: значок бьётся.
    pub fn show(&mut self, desk: &mut Desk, [x, y]: [f64; 2], left: f64, is_shown: bool, is_low: bool) -> bool {
        self.follow(left, desk.now);
        if is_shown {
            self.seen_at = desk.now;
        }
        let opacity = 1.0 - ((desk.now - self.seen_at) / FADE).clamp(0.0, 1.0);
        if opacity <= 0.0 {
            return false;
        }
        let beat = if is_low { 1.0 + 0.09 * (1.0 - sin(desk.now / 800.0 * PI + PI / 2.0)) } else { 1.0 };
        let badge = Badge { icon: self.look.icon.clone(), color: self.look.color };
        desk.put(self.look.name, badge, Place::new(x + 13.0, y + 13.0, [0.5, 0.5]).scaled(beat).faded(opacity));
        let coarse = |part: f64| round(part * STEPS) / STEPS;
        let lost = if self.look.shows_loss { coarse(self.shown_loss(desk.now)) } else { 0.0 };
        let bar = Bar { width: self.look.width - 33.0, left: coarse(left), lost, color: self.look.color };
        desk.put_one(self.look.name, 1, bar, Place::new(x + 33.0, y + 6.0, [0.0, 0.0]).faded(opacity));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meter() -> Meter {
        Meter::new(MeterLook { name: "hp", icon: Icon::path("M0 0h1"), color: "#fff", width: 200.0, shows_loss: true })
    }

    #[test]
    fn follow_sudden_loss_stays_white_then_melts() {
        // Arrange
        let mut meter = meter();

        // Act
        meter.follow(0.4, 1000.0);

        // Assert
        assert_eq!(meter.shown_loss(1200.0), 1.0);
        assert!(meter.shown_loss(1500.0) < 0.8);
        assert_eq!(meter.shown_loss(1750.0), 0.4);
    }

    #[test]
    fn follow_second_loss_keeps_first_white_part() {
        // Arrange
        let mut meter = meter();
        meter.follow(0.6, 1000.0);

        // Act
        meter.follow(0.3, 1100.0);

        // Assert
        assert_eq!(meter.shown_loss(1200.0), 1.0);
    }
}
