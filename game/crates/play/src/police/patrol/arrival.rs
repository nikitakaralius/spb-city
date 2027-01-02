use shared::js::{hypot, max};

use super::{Cop, Patrol};
use crate::police::Beat;
use crate::police::suspect::Suspect;
use crate::police::wanted::{LastSeen, TRAIL, Wanted};

const COPS: [usize; 6] = [0, 2, 3, 4, 5, 6];
const FIRST: f64 = 3.0;
const REPLACEMENT: f64 = 5.0;
const APART: f64 = 5.0;
const TRIES: usize = 6;
const TOO_FAST: f64 = 5.0;
/// Расстояние по пути от игрока, на котором появляются полицейские.
const NEAREST: f64 = 26.0;
pub const FARTHEST: f64 = 58.0;

/// Когда прийти следующему.
#[derive(Clone, Copy, Debug, Default)]
pub struct Arrival {
    wait: f64,
}

impl Arrival {
    pub fn start(&mut self) {
        self.wait = FIRST;
    }

    pub fn replace(&mut self, wanted: &Wanted) {
        self.wait = max(self.wait, REPLACEMENT - wanted.level as f64 * 0.6);
    }
}

impl Patrol {
    fn free_slot(&self, beat: &Beat) -> Option<usize> {
        let is_hidden = |cop: &&Cop| cop.is_down && !beat.world.is_on_screen(beat.player, cop.place(), cop.height);
        let oldest = |best: Cop, cop: Cop| if cop.age > best.age { cop } else { best };
        let body = || self.cops.iter().flatten().filter(is_hidden).copied().reduce(oldest).map(|cop| cop.slot);
        self.cops.iter().position(Option::is_none).or_else(body)
    }

    fn suits(&self, beat: &Beat, [x, y]: [f64; 2], height: f64) -> bool {
        let is_crowded = self.alive().any(|cop| hypot(&[cop.x - x, cop.y - y]) < APART);
        let away = hypot(&[x - beat.player.x, y - beat.player.y]);
        !is_crowded && away >= NEAREST * 0.8 && !beat.world.is_on_screen(beat.player, [x, y], height)
    }

    fn spawn(&mut self, beat: &mut Beat, wanted: &Wanted) -> bool {
        let Some(slot) = self.free_slot(beat) else { return false };
        for _ in 0..TRIES {
            let Some([x, y]) = self.field.sample(NEAREST, FARTHEST, beat.random) else { return false };
            let level = wanted.spot.map_or(0.0, |spot| spot.height) + 1.0;
            let Some(height) = beat.world.ground(x, y, Some(level)).filter(|&height| self.suits(beat, [x, y], height)) else {
                continue;
            };
            beat.world.revive(slot);
            self.cops[slot] = Some(Cop::new(slot, LastSeen { x, y, height }, beat.player, beat.random));
            return true;
        }
        false
    }

    pub(super) fn arrive(&mut self, beat: &mut Beat, wanted: &Wanted, suspect: &Suspect, dt: f64) {
        self.arrival.wait -= dt;
        let drives_off = beat.player.is_driving() && suspect.speed > TOO_FAST;
        let is_early = self.arrival.wait > 0.0 || drives_off || wanted.unseen > TRAIL || !self.field.is_ready();
        if is_early || self.alive().count() >= COPS[wanted.level] {
            return;
        }
        self.arrival.wait = if self.spawn(beat, wanted) { beat.random.between(0.5, 1.4) } else { 0.25 };
    }
}
