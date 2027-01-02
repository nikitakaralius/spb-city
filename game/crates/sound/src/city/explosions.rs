//! Салют, гром и полуденная пушка: звук доходит с задержкой по расстоянию.

use shared::js;
use shared::random::Random;

use super::Stage;
use crate::clip::Play;

/// Ближе гром трещит, дальше только раскатывается, метры.
const NEAR_STRIKE: f64 = 1300.0;
const SOUND_SPEED: f64 = 340.0;

impl Stage {
    fn explode(&mut self, set: &str, distance: f64, longest_wait: f64, level: f64, air: f64, random: &mut dyn Random) {
        let Some(clip) = self.pick(set, random) else { return };
        let rate = 0.92 + random.unit() * 0.14;
        let pan = random.unit() * 0.8 - 0.4;
        self.play(&clip, Play { level, rate, pan, air, delay: js::min(longest_wait, distance / SOUND_SPEED) });
    }

    pub(super) fn boom(&mut self, distance: f64, random: &mut dyn Random) {
        self.explode("firework", distance, 3.0, 1.1 / (1.0 + distance / 260.0), 16000.0 / (1.0 + distance / 300.0), random);
    }

    pub(super) fn thunder(&mut self, distance: f64, random: &mut dyn Random) {
        let (set, level) = if distance < NEAR_STRIKE {
            ("thunder-near", 1.1 - (0.6 * distance) / NEAR_STRIKE)
        } else {
            ("thunder-far", 0.9 / (1.0 + (distance - NEAR_STRIKE) / 2500.0))
        };
        self.explode(set, distance, 9.0, level, 0.0, random);
    }

    pub(super) fn cannon(&mut self, distance: f64, random: &mut dyn Random) {
        self.explode("cannon", distance, 3.0, 1.6 / (1.0 + distance / 900.0), 9000.0 / (1.0 + distance / 500.0), random);
    }
}
