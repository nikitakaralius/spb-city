//! Пешие полицейские: живой список и то, как каждый ведёт себя, пока идёт розыск.

mod arrival;
mod behavior;
mod cop;
mod marksmanship;
mod movement;
mod rivals;
mod shooting;

use std::f64::consts::PI;

use shared::js::{exp, hypot, max, min, or};
use shared::math::Vec3;

use super::Beat;
use super::field::Field;
use super::suspect::Suspect;
use super::wanted::Wanted;
use super::world::{EYES, VIEW};
use arrival::{Arrival, FARTHEST};

pub use cop::Cop;
pub use marksmanship::{CAUSE, WOUND, hit_chance, miss_point, shot_pause};
pub use shooting::PoliceShot;

/// Больше пеших полицейских не бывает: столько для них готово фигур.
pub const SLOTS: usize = 8;
const RANGE: f64 = 26.0;
const FORGOTTEN: f64 = 200.0;
const RUNNING: f64 = 3.0;
const FLINCH: f64 = 0.4;
const RUN_STEP: f64 = 2.7;
const WALK_STEP: f64 = 1.45;

#[derive(Clone, Debug, Default)]
pub struct Patrol {
    pub cops: [Option<Cop>; SLOTS],
    pub field: Field,
    arrival: Arrival,
}

impl Patrol {
    /// Полицейские на ногах.
    pub fn alive(&self) -> impl Iterator<Item = &Cop> {
        self.cops.iter().flatten().filter(|cop| !cop.is_down)
    }

    /// Стоит ли на этом месте площадки полицейский этого игрока.
    pub fn has(&self, slot: usize) -> bool {
        self.cops.get(slot).is_some_and(Option::is_some)
    }

    pub fn is_deployed(&self) -> bool {
        self.cops.iter().any(Option::is_some)
    }

    /// Вызывает полицию впервые.
    pub fn summon(&mut self) {
        self.arrival.start();
    }

    pub fn dismiss(&mut self, beat: &mut Beat) {
        for cop in self.cops.iter_mut().filter_map(Option::take) {
            beat.world.revive(cop.slot);
        }
    }

    /// Отнимает здоровье у полицейского с этой фигурой, раненый сбивается с прицела. `true`: остался на ногах.
    pub fn endure(&mut self, slot: usize, damage: f64) -> bool {
        let Some(Some(cop)) = self.cops.get_mut(slot) else { return false };
        cop.health = max(0.0, cop.health - damage);
        cop.ready = min(cop.ready, behavior::REACTION - FLINCH);
        cop.kick = 0.7;
        cop.health > 0.0
    }

    /// В полицейского попал другой игрок с места `from`.
    pub fn struck(&mut self, beat: &mut Beat, number: u8, damage: f64, from: [f64; 2]) {
        let Some(cop) = self.alive().find(|cop| cop.number == number && cop.health > 0.0).copied() else { return };
        let (dx, dy) = (cop.x - from[0], cop.y - from[1]);
        let length = or(hypot(&[dx, dy]), 1.0);
        if !self.endure(cop.slot, damage) {
            beat.world.fell(cop.slot, Vec3::new(dx / length, 0.0, -dy / length));
        }
    }

    fn remove(&mut self, beat: &mut Beat, slot: usize) {
        beat.world.revive(slot);
        self.cops[slot] = None;
    }

    fn look(beat: &mut Beat, wanted: &mut Wanted, cop: &mut Cop, dt: f64) {
        cop.watch -= dt;
        if cop.watch <= 0.0 {
            cop.watch = beat.random.between(0.22, 0.34);
            let player = beat.player;
            cop.has_sight = beat.is_player_present() && beat.world.sees_player(player, cop.place(), cop.height + EYES, VIEW);
        }
        cop.lost = if cop.has_sight { 0.0 } else { cop.lost + dt };
        if cop.has_sight {
            wanted.seen(beat.player.spot());
        }
    }

    /// Стреляет в того, кто в розыске и на виду, иначе ищет своего игрока. `true`: полицейского можно убрать.
    fn chase(&self, beat: &mut Beat, wanted: &mut Wanted, suspect: &Suspect, cop: &mut Cop, distance: f64, dt: f64) -> bool {
        if wanted.is_on() {
            Self::look(beat, wanted, cop, dt);
        }
        let is_ready = wanted.is_on() && beat.is_player_present() && cop.lost < 0.5 && distance < RANGE;
        let away = if is_ready { distance } else { f64::INFINITY };
        if let Some(rival) = rivals::target(beat, self, cop, away, RANGE, dt) {
            let gap = hypot(&[rival.x - cop.x, rival.y - cop.y]);
            self.fight(beat, wanted, cop, &rival, gap, dt);
            return distance > FORGOTTEN;
        }
        if !wanted.is_on() {
            return self.leave(beat, cop, dt);
        }
        if is_ready {
            self.fight(beat, wanted, cop, &suspect.prey(beat.player), distance, dt);
        } else {
            self.search(beat, wanted, cop, dt);
        }
        distance > FARTHEST * 2.0 || (cop.stuck > 3.0 && !beat.world.is_on_screen(beat.player, cop.place(), cop.height))
    }

    fn act(&mut self, beat: &mut Beat, wanted: &mut Wanted, suspect: &Suspect, mut cop: Cop, dt: f64) {
        if cop.is_down {
            return;
        }
        let slot = cop.slot;
        if beat.world.is_down(slot) {
            (cop.is_down, cop.age, cop.health) = (true, 0.0, 0.0);
            self.cops[slot] = Some(cop);
            self.arrival.replace(wanted);
            return;
        }
        let distance = hypot(&[beat.player.x - cop.x, beat.player.y - cop.y]);
        cop.kick *= exp(-dt * 12.0);
        let is_gone = self.chase(beat, wanted, suspect, &mut cop, distance, dt);
        cop.keep_apart(beat.world, self.alive(), dt);
        cop.phase += (cop.pace * dt * PI * 2.0) / if cop.pace > RUNNING { RUN_STEP } else { WALK_STEP };
        self.cops[slot] = Some(cop);
        if is_gone {
            self.remove(beat, slot);
        }
    }

    fn bury(&mut self, beat: &mut Beat, dt: f64) {
        for slot in 0..SLOTS {
            let Some(cop) = self.cops[slot].as_mut().filter(|cop| cop.is_down) else { continue };
            cop.age += dt;
            if beat.world.is_buried(slot) {
                self.remove(beat, slot);
            }
        }
    }

    pub fn step(&mut self, beat: &mut Beat, wanted: &mut Wanted, suspect: &Suspect, dt: f64) {
        if !wanted.is_on() && !self.is_deployed() {
            self.field.reset();
            return;
        }
        if let Some(spot) = wanted.spot.filter(|_| wanted.is_on()) {
            self.field.step(beat.world, spot, dt);
        }
        if !beat.world.are_figures_ready() {
            return;
        }
        self.bury(beat, dt);
        if wanted.is_on() {
            self.arrive(beat, wanted, suspect, dt);
        }
        for slot in 0..SLOTS {
            if let Some(cop) = self.cops[slot] {
                self.act(beat, wanted, suspect, cop, dt);
            }
        }
    }
}
