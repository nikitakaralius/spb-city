//! Какой свет горит на светофоре.

/// Длина цикла в секундах.
pub const LIGHT_PERIOD: f64 = 30.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Light {
    Red,
    Yellow,
    Green,
}

/// Свет в момент `time` у светофора со сдвигом цикла `phase`.
pub fn light_at(time: f64, phase: f64) -> Light {
    let share = (time / LIGHT_PERIOD + phase) % 1.0;
    if share > 0.54 && share < 0.94 {
        Light::Green
    } else if share >= 0.94 {
        Light::Yellow
    } else {
        Light::Red
    }
}
