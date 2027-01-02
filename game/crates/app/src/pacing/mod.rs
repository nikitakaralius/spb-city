//! Сколько работы влезает в кадр и насколько подробным ему быть.

mod frame_pacing;
pub mod governor;
mod pacer;

pub use frame_pacing::{FramePacing, Scene};
pub use pacer::{Chore, Pacer, PacerState};
