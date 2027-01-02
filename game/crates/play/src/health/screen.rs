use shared::js::{clamp, exp, max};

use super::life::{Life, LifeBar};

const ACHE: f64 = 0.3;

/// Вспышка боли по краям экрана.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Screen {
    shock: f64,
}

/// Что показать о здоровье.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HealthView<'a> {
    pub bar: LifeBar,
    /// Насколько видны красные края, от 0 до 1.
    pub redness: f64,
    /// Экран гибели и от чего погиб.
    pub death: Option<&'a str>,
}

impl Screen {
    pub fn jolt(&mut self, amount: f64) {
        self.shock = clamp(self.shock + amount / 40.0, 0.35, 1.0);
    }

    pub fn ache(&mut self) {
        self.shock = max(self.shock, ACHE);
    }

    pub fn step(&mut self, dt: f64) {
        self.shock *= exp(-dt * 3.5);
    }

    pub fn view<'a>(&self, life: &'a Life) -> HealthView<'a> {
        let bar = life.bar();
        let redness = if life.is_out() { 0.0 } else { clamp((1.0 - bar.part) * 0.9 + self.shock * 0.6, 0.0, 1.0) };
        HealthView { bar, redness, death: life.is_dead().then_some(life.cause.as_str()) }
    }
}
