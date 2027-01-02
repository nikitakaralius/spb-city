//! Погоня на машинах: начинается, когда игрок в розыске и за рулём. По пути машины берутся и за других водителей в розыске.

mod crew;
mod fleet;
mod navigator;
mod obstacles;
mod orders;
mod reinforcements;
mod siren;
mod targets;

use super::Beat;
use super::wanted::Wanted;
use fleet::Fleet;
use navigator::Navigator;
use reinforcements::Reinforcements;
use siren::Siren;

pub use fleet::{Role, Unit};
pub use obstacles::{is_free, obstacles_around};
pub use siren::SirenSound;

use crate::road::Roads;

#[derive(Clone, Debug, Default)]
pub struct Chase {
    fleet: Fleet,
    navigator: Navigator,
    reinforcements: Reinforcements,
    siren: Siren,
}

impl Chase {
    pub fn units(&self) -> &[Unit] {
        &self.fleet.units
    }

    pub fn units_mut(&mut self) -> &mut [Unit] {
        &mut self.fleet.units
    }

    pub fn is_active(&self) -> bool {
        !self.fleet.units.is_empty()
    }

    pub fn roads(&self) -> Option<&Roads> {
        self.navigator.roads.as_deref()
    }

    pub fn dismiss(&mut self, beat: &mut Beat) {
        self.fleet.remove_all(beat.world);
        self.reinforcements.restart();
    }

    /// Машины замирают, пока игра на паузе.
    pub fn hold(&mut self, beat: &mut Beat) {
        self.fleet.freeze(beat.world);
    }

    /// Возвращает звук сирены, когда его пора обновить.
    pub fn step(&mut self, beat: &mut Beat, wanted: &mut Wanted, dt: f64) -> Option<SirenSound> {
        self.fleet.unfreeze(beat.world);
        if !self.is_active() && (!wanted.is_on() || !beat.player.is_driving()) {
            self.navigator.forget();
            self.reinforcements.restart();
            return None;
        }
        self.navigator.step(beat, wanted, dt);
        self.reinforcements.step(beat, wanted, &mut self.fleet, &self.navigator, dt);
        let crews: Vec<u8> = self.fleet.units.iter().map(|unit| unit.number).collect();
        for number in crews {
            self.act(beat, wanted, number, dt);
        }
        let is_alarmed = self.is_alarmed(wanted);
        self.siren.step(beat, is_alarmed, &self.fleet.units, dt)
    }

    fn is_alarmed(&self, wanted: &Wanted) -> bool {
        wanted.is_on() || self.fleet.units.iter().any(|unit| unit.rival.is_some())
    }

    /// Откуда светят две ближайшие машины, в осях сцены.
    pub fn lights(&self, beat: &Beat, wanted: &Wanted) -> Option<[[f64; 2]; 2]> {
        let nearest = siren::nearest_first(beat, &self.fleet.units);
        let (one, _) = *nearest.first().filter(|_| self.is_alarmed(wanted))?;
        let (two, _) = *nearest.get(1).unwrap_or(&nearest[0]);
        Some([one, two].map(|[x, y]| [x, -y]))
    }
}
