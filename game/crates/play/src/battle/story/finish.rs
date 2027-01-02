const HOLD: f64 = 800.0;

/// Кнопка «Завершить матч» кончает бой для всех, поэтому её надо подержать: она заполняется цветом.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FinishButton {
    pub is_shown: bool,
    pressed_at: Option<f64>,
}

impl FinishButton {
    pub const fn press(&mut self, now: f64) {
        self.pressed_at = Some(now);
    }

    pub const fn release(&mut self) {
        self.pressed_at = None;
    }

    pub(super) const fn show(&mut self, is_shown: bool) {
        if self.is_shown != is_shown {
            *self = Self { is_shown, pressed_at: None };
        }
    }

    /// Насколько кнопка заполнилась, от 0 до 1.
    pub fn filled(&self, now: f64) -> f64 {
        self.pressed_at.map_or(0.0, |at| shared::js::clamp((now - at) / HOLD, 0.0, 1.0))
    }

    /// Отвечает `true` один раз, когда кнопку додержали.
    pub(super) fn step(&mut self, now: f64) -> bool {
        let is_held = self.pressed_at.is_some_and(|at| now - at >= HOLD);
        if is_held {
            self.pressed_at = None;
        }
        is_held
    }
}
