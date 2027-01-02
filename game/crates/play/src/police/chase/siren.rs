use shared::js::{cos, hypot, max, sin};
use shared::math::clamp;

use super::fleet::Unit;
use crate::police::Beat;

const HEARD: f64 = 300.0;
const EVERY: f64 = 0.12;

/// Как слышно сирену ближайшей машины.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SirenSound {
    pub distance: f64,
    /// Слева -1, справа 1.
    pub side: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Siren {
    wait: f64,
}

/// Места машин и расстояния до них, ближние первые.
pub fn nearest_first(beat: &Beat, units: &[Unit]) -> Vec<([f64; 2], f64)> {
    let places = units.iter().filter_map(|unit| Some(beat.world.car(unit.car)?.place()));
    let mut cars: Vec<_> = places.map(|[x, y]| ([x, y], hypot(&[x - beat.player.x, y - beat.player.y]))).collect();
    cars.sort_by(|one, two| one.1.total_cmp(&two.1));
    cars
}

impl Siren {
    pub fn step(&mut self, beat: &Beat, is_alarmed: bool, units: &[Unit], dt: f64) -> Option<SirenSound> {
        self.wait -= dt;
        if self.wait > 0.0 {
            return None;
        }
        self.wait = EVERY;
        let (place, away) = *nearest_first(beat, units).first()?;
        if !is_alarmed || away > HEARD {
            return None;
        }
        let player = beat.player;
        let (dx, dy) = (place[0] - player.x, place[1] - player.y);
        let side = clamp((dx * cos(player.yaw) - dy * sin(player.yaw)) / max(4.0, away), -0.8, 0.8);
        Some(SirenSound { distance: 18.0 + away, side })
    }
}
