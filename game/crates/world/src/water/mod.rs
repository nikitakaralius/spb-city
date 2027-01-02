//! Вода без рисования: наводнение и где пройдёт катер.

mod flood;

pub use flood::{BoatWaters, FLOOD_WATER_LEVEL, Flood, FloodNews, NORMAL_WATER_LEVEL, can_boat_be_at};
