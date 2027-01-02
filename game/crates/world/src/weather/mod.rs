//! Погода без рисования: ветер и то, какое сейчас небо.

mod day_state;
mod wind;

pub use day_state::DayState;
pub use wind::{Gust, Wind};
