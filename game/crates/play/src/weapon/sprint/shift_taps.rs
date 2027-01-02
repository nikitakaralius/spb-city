//! Следит за Shift: двойное нажатие остаётся в силе, пока держат клавишу.

const DOUBLE_TAP: f64 = 320.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShiftKey {
    Left,
    Right,
}

#[derive(Clone, Debug)]
pub struct ShiftTaps {
    held: [bool; 2],
    touched_at: f64,
    doubled: bool,
}

impl Default for ShiftTaps {
    fn default() -> Self {
        Self { held: [false; 2], touched_at: f64::NEG_INFINITY, doubled: false }
    }
}

impl ShiftTaps {
    /// `now` в миллисекундах. Повторы при удержании сюда не присылают.
    pub fn press(&mut self, key: ShiftKey, now: f64) {
        self.held[key as usize] = true;
        self.doubled |= now - self.touched_at < DOUBLE_TAP;
        self.touched_at = now;
    }

    pub fn release(&mut self, key: ShiftKey, now: f64) {
        if !std::mem::take(&mut self.held[key as usize]) {
            return;
        }
        self.touched_at = now;
        if self.held == [false; 2] {
            self.forget();
        }
    }

    /// Окно потеряло ввод.
    pub fn blur(&mut self) {
        self.held = [false; 2];
        self.forget();
    }

    pub const fn forget(&mut self) {
        self.doubled = false;
    }

    pub const fn doubled(&self) -> bool {
        self.doubled
    }
}
