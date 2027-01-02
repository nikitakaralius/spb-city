//! Полиция: звёзды розыска, пешие полицейские и погоня на машинах.

pub mod chase;
pub mod field;
pub mod patrol;
pub mod screen;
pub mod squad;
pub mod suspect;
pub mod wanted;
pub mod world;

use shared::random::Random;

use crate::net::Movement;
use crate::net::peers::Rival;
use crate::net::protocol::{Mode, Weapon};
use crate::net::report::ReportedOfficer;
use chase::{Chase, SirenSound};
use patrol::{Cop, Patrol, PoliceShot};
use suspect::{Fugitive, Suspect};
use wanted::{Crime, Wanted};
use world::PoliceWorld;

const LONGEST_STEP: f64 = 0.05;
const FRESH_DEATH: f64 = 1.6;
/// Дно машины выше её места на столько.
const FLOOR: f64 = 0.15;

/// Всё, что полиция видит и чем пользуется в этом кадре.
pub struct Beat<'a> {
    pub world: &'a mut dyn PoliceWorld,
    pub player: &'a Fugitive,
    /// Другие игроки в розыске рядом.
    pub rivals: &'a [Rival],
    pub random: &'a mut dyn Random,
    /// Сюда складываются выстрелы этого кадра: о них надо рассказать другим игрокам.
    pub shots: &'a mut Vec<PoliceShot>,
}

impl Beat<'_> {
    pub fn is_player_present(&self) -> bool {
        self.player.can_be_chased() && self.world.player_dead() == 0.0
    }
}

/// Что сделали с человеком, которого видели рядом с преступлением.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Witnessed {
    pub is_officer: bool,
    /// Остался на ногах.
    pub has_survived: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Police {
    pub wanted: Wanted,
    pub patrol: Patrol,
    pub chase: Chase,
    suspect: Suspect,
}

impl Police {
    fn forget_dead(&mut self, beat: &mut Beat) {
        let dead = beat.world.player_dead();
        let is_busy = self.wanted.is_on() || self.chase.is_active() || self.patrol.is_deployed();
        if dead == 0.0 || dead >= FRESH_DEATH || !is_busy {
            return;
        }
        self.wanted.clear();
        self.patrol.dismiss(beat);
        self.chase.dismiss(beat);
    }

    /// Шаг полиции. `is_paused`: поверх игры открыт экран, и других игроков рядом нет.
    pub fn step(&mut self, beat: &mut Beat, dt: f64, is_paused: bool) -> Option<SirenSound> {
        if is_paused {
            self.chase.hold(beat);
        }
        let dt = shared::js::min(LONGEST_STEP, dt);
        if dt <= 0.0 || is_paused {
            return None;
        }
        self.suspect.measure(beat.player, dt);
        self.forget_dead(beat);
        self.wanted.step(dt);
        let siren = self.chase.step(beat, &mut self.wanted, dt);
        self.patrol.step(beat, &mut self.wanted, &self.suspect, dt);
        siren
    }

    pub fn accuse(&mut self, beat: &Beat, crime: Crime) {
        if !beat.is_player_present() {
            return;
        }
        if !self.wanted.is_on() {
            self.patrol.summon();
        }
        self.wanted.commit(crime, beat.player.spot());
    }

    /// Игрок стрелял по людям.
    pub fn witness(&mut self, beat: &Beat, people: &[Witnessed]) {
        for &Witnessed { is_officer, has_survived } in people {
            let crime = match (is_officer, has_survived) {
                (false, true) => Crime::Scared,
                (false, false) => Crime::Person,
                (true, true) => Crime::Wounded,
                (true, false) => Crime::Police,
            };
            self.accuse(beat, crime);
        }
    }

    pub fn officer(&self, number: u8) -> Option<&Cop> {
        self.patrol.cops.iter().flatten().find(|cop| cop.number == number)
    }

    /// Своя полиция, какой её должны видеть другие игроки.
    pub fn report(&self, world: &dyn PoliceWorld) -> Vec<ReportedOfficer> {
        let cops = self.patrol.cops.iter().flatten().map(|cop| ReportedOfficer {
            number: cop.number,
            health: cop.health.ceil() as u8,
            place: Movement {
                weapon: if cop.is_aiming { Weapon::Pistol } else { Weapon::Empty },
                x: cop.x,
                y: cop.y,
                height: cop.height,
                yaw: cop.yaw,
                pitch: cop.pitch_radians(),
                ..Movement::STILL
            },
        });
        let cars = self.chase.units().iter().filter_map(|unit| {
            let car = world.car(unit.car)?;
            let [x, y] = car.place();
            let place = Movement { mode: Mode::Car, x, y, height: car.height + FLOOR, yaw: car.motion.yaw, ..Movement::STILL };
            Some(ReportedOfficer { number: unit.number, health: 100, place })
        });
        cops.chain(cars).collect()
    }
}
