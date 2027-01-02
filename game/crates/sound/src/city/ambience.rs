//! Мотор катера и куранты.

use shared::js;
use shared::random::Random;

use super::{Later, Stage};
use crate::clip::loop_clip;

const STRIKE_PAUSE: f64 = 2600.0;

/// Что слышно вокруг, кроме самого места.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surroundings {
    /// Под игроком катер.
    pub boat: bool,
    pub speed: f64,
    /// Расстояние до крепости, метры.
    pub fort: f64,
    /// Часы и минуты на часах игрока.
    pub time: (u32, u32),
}

impl Default for Surroundings {
    fn default() -> Self {
        Self { boat: false, speed: 0.0, fort: 10000.0, time: (0, 0) }
    }
}

impl Stage {
    fn run_boat(&mut self, Surroundings { boat, speed, .. }: Surroundings, random: &mut dyn Random) {
        if !boat && self.boat.0.is_none() {
            return;
        }
        let (clip, sound) = &mut self.boat;
        let clip = clip.get_or_insert_with(|| self.files.clip("city/boat"));
        let Some(clip) = clip.get() else { return };
        let sound = sound.get_or_insert_with(|| loop_clip(&self.context, clip, &self.mixer.buses.world, random));
        let now = self.context.now();
        sound.gain.glide(if boat { js::min(0.9, 0.25 + 0.045 * speed) } else { 0.0 }, now, 0.2);
        sound.rate.glide(0.45 + js::min(0.9, speed * 0.045), now, 0.2);
    }

    /// Куранты бьют каждые четверть часа. Отвечает, не полдень ли: тогда стреляет пушка.
    fn strike_clock(&mut self, Surroundings { fort, time: (hours, minutes), .. }: Surroundings) -> bool {
        let quarter = hours * 4 + minutes / 15;
        let Some(before) = self.last_quarter.replace(quarter) else { return false };
        if before == quarter {
            return false;
        }
        if fort < 4000.0 {
            let is_hour = quarter.is_multiple_of(4);
            let strikes = match (is_hour, quarter / 4 % 12) {
                (false, _) => 1,
                (true, 0) => 12,
                (true, hour) => hour,
            };
            for strike in 0..strikes {
                let bell = Later::Bell { level: 0.35 / (1.0 + fort / 700.0), rate: if is_hour { 1.0 } else { 1.25 } };
                self.later(f64::from(strike) * STRIKE_PAUSE, bell);
            }
        }
        quarter == 48
    }

    pub(super) fn surround(&mut self, surroundings: Surroundings, random: &mut dyn Random) -> bool {
        self.run_boat(surroundings, random);
        self.strike_clock(surroundings)
    }
}
