const DURATION: f64 = 3.0;

/// Лечение аптечкой: идёт три секунды, выстрел обрывает его.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Healing {
    spent: Option<f64>,
    shots_before: u32,
}

impl Healing {
    pub const fn is_active(&self) -> bool {
        self.spent.is_some()
    }

    /// Доля от 0 до 1.
    pub fn progress(&self) -> f64 {
        self.spent.unwrap_or(0.0) / DURATION
    }

    /// Сколько секунд осталось.
    pub fn left(&self) -> f64 {
        DURATION - self.spent.unwrap_or(0.0)
    }

    pub const fn start(&mut self, shots: u32) {
        *self = Self { spent: Some(0.0), shots_before: shots };
    }

    pub const fn stop(&mut self) {
        self.spent = None;
    }

    /// Отвечает `true` в тот шаг, когда аптечка подействовала.
    pub fn step(&mut self, dt: f64, is_able: bool, shots: u32) -> bool {
        let Some(spent) = self.spent.take().filter(|_| is_able && shots == self.shots_before) else { return false };
        let spent = spent + dt;
        if spent >= DURATION {
            return true;
        }
        self.spent = Some(spent);
        false
    }
}
