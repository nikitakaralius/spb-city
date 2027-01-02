//! Стаи голубей и чаек: посадка, испуг, полёт, крылья.

mod alarm;
mod flight;
mod landing;
mod pose;
mod shapes;

use shared::js;
use shared::math::length2;
use shared::motion::PlayerMode;
use shared::random::Random;

use super::slots::SlotMesh;
use super::stock::DrawShape;
use super::street::{StreetEvent, StreetFrame};
use crate::physics::rigid::RigidBody;
use landing::Ledge;

/// Сколько голубей и чаек в наборе для слабых устройств и в добавке к нему.
const SETS: [[usize; 2]; 2] = [[10, 4], [14, 6]];
/// У птицы три слота: тушка и два крыла.
const SLOTS_PER_BIRD: usize = 3;
/// Полный оборот, каким его взяла старая игра.
#[allow(clippy::approx_constant, reason = "от точного числа сдвинутся места птиц")]
const TURN: f64 = 6.283;
const FARTHEST: f64 = 95.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Species {
    Pigeon,
    Gull,
}

impl Species {
    const fn size(self) -> f64 {
        if matches!(self, Self::Gull) { 1.35 } else { 1.0 }
    }

    const fn flock_size(self, is_rich: bool) -> usize {
        match (self, is_rich) {
            (Self::Gull, true) | (Self::Pigeon, false) => 10,
            (Self::Gull, false) => 4,
            (Self::Pigeon, true) => 24,
        }
    }
}

/// Куда сесть: место на карте, высота и курс.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Perch {
    at: [f64; 2],
    height: f64,
    heading: f64,
}

/// Координаты карты: `at` на восток и на север.
#[derive(Clone, Debug)]
pub struct Bird {
    pub species: Species,
    pub is_present: bool,
    pub is_flying: bool,
    pub at: [f64; 2],
    pub height: f64,
    /// На восток, вверх, на север.
    velocity: [f64; 3],
    heading: f64,
    roll: f64,
    pitch: f64,
    first_slot: usize,
    is_lite: bool,
    flight_time: f64,
    takeoff_delay: f64,
    flap_phase: f64,
    flap_strength: f64,
    wing_open: f64,
    /// Где сядет.
    target: Perch,
    /// Летит садиться.
    is_landing: bool,
    /// Куда удирать.
    away: [f64; 2],
    car_check: f64,
    wall_check: f64,
    /// Своё случайное число, от 0 до 1.
    seed: f64,
}

#[derive(Clone, Debug)]
struct Flock {
    species: Species,
    at: [f64; 2],
    is_present: bool,
    spawn_timer: f64,
    ledge: Option<Ledge>,
    /// Голуби сидят на карнизе.
    is_perched: bool,
    ledge_offset: f64,
    next_sound: f64,
    /// Сколько ещё кружить.
    fly: f64,
    orbit: [f64; 2],
    /// В какую сторону кружит.
    turn: f64,
    has_destination: bool,
    /// Сколько ещё сидеть.
    rest: f64,
}

impl Flock {
    const fn new(species: Species) -> Self {
        Self {
            species,
            at: [0.0; 2],
            is_present: false,
            spawn_timer: 0.0,
            ledge: None,
            is_perched: false,
            ledge_offset: 0.0,
            next_sound: 0.0,
            fly: 0.0,
            orbit: [0.0; 2],
            turn: 1.0,
            has_destination: false,
            rest: 0.0,
        }
    }

    /// Место птицы в стае: на карнизе и парапете в ряд, на земле кружком.
    fn seat(&self, bird: &Bird, index: usize, count: usize, frame: &StreetFrame) -> Perch {
        let (is_gull, count, seed) = (self.species == Species::Gull, count as f64, bird.seed);
        if let Some(ledge) = self.ledge.filter(|_| is_gull || self.is_perched) {
            let along = ((index as f64 + 0.5 + (seed - 0.5) * 0.6) / count)
                * js::min(ledge.length, if is_gull { 8.0 } else { count * 0.75 })
                + if is_gull { self.ledge_offset } else { js::max(0.0, ledge.length - count * 0.75) * 0.4 };
            return Perch {
                at: [ledge.start[0] + ledge.direction[0] * along, ledge.start[1] + ledge.direction[1] * along],
                height: ledge.height,
                heading: js::atan2(ledge.outward[0], ledge.outward[1]) + (seed - 0.5),
            };
        }
        let angle = (seed * 37.0) % TURN;
        let radius = 0.4 + seed.sqrt() * 2.6;
        let at = [self.at[0] + js::sin(angle) * radius, self.at[1] + js::cos(angle) * radius];
        Perch { at, height: frame.street.ground(at[0], at[1], 1.0).unwrap_or(0.15), heading: (seed * 91.0) % TURN }
    }
}

impl Bird {
    fn new(species: Species, first_slot: usize, is_lite: bool, random: &mut dyn Random) -> Self {
        Self {
            species,
            is_present: false,
            is_flying: false,
            at: [0.0; 2],
            height: 0.0,
            velocity: [0.0; 3],
            heading: 0.0,
            roll: 0.0,
            pitch: 0.0,
            first_slot,
            is_lite,
            flight_time: 0.0,
            takeoff_delay: 0.0,
            flap_phase: random.unit() * 6.0,
            flap_strength: 1.0,
            wing_open: 0.0,
            target: Perch::default(),
            is_landing: false,
            away: [0.0; 2],
            car_check: 0.0,
            wall_check: 0.0,
            seed: random.unit(),
        }
    }

    fn settle(&mut self, perch: Perch) {
        self.is_present = true;
        self.is_flying = false;
        self.velocity = [0.0; 3];
        (self.roll, self.pitch, self.wing_open) = (0.0, 0.0, 0.0);
        self.sit_at(perch);
    }

    fn sit_at(&mut self, Perch { at, height, heading }: Perch) {
        (self.at, self.height, self.heading) = (at, height, heading);
    }

    /// Отправляет садиться, сама птица остаётся в полёте.
    fn aim_at(&mut self, perch: Perch) {
        self.target = perch;
        (self.heading, self.roll, self.pitch, self.wing_open) = (perch.heading, 0.0, 0.0, 0.0);
        self.is_flying = true;
        self.is_landing = true;
        self.takeoff_delay = 0.0;
        self.flight_time = js::max(self.flight_time, 1.0);
    }

    fn startle(&mut self, away: [f64; 2], delay: f64) {
        if !self.is_flying {
            self.is_flying = true;
            self.takeoff_delay = delay;
            self.flight_time = 0.0;
            self.away = away;
        }
    }
}

/// Две стаи вокруг игрока: голуби и чайки.
#[derive(Clone, Debug)]
pub struct Birds {
    pub birds: Vec<Bird>,
    flocks: [Flock; 2],
    clock: f64,
}

/// Заводит слоты птиц набора. Возвращает первый.
pub(super) fn add_slots(mesh: &mut SlotMesh, is_lite: bool, draw: &mut DrawShape) -> usize {
    let first = mesh.slot_count();
    for species in species_of(is_lite) {
        mesh.append(&draw(&mut |builder| shapes::body(builder, species)));
        for side in [-1.0, 1.0] {
            mesh.append(&draw(&mut |builder| shapes::wing(builder, side, species)));
        }
    }
    first
}

fn species_of(is_lite: bool) -> impl Iterator<Item = Species> {
    let [pigeons, gulls] = SETS[usize::from(!is_lite)];
    (0..pigeons + gulls).map(move |index| if index < pigeons { Species::Pigeon } else { Species::Gull })
}

impl Birds {
    pub(super) fn new([lite_slot, rich_slot]: [usize; 2], random: &mut dyn Random) -> Self {
        let mut birds = Vec::new();
        for (is_lite, first_slot) in [(true, lite_slot), (false, rich_slot)] {
            for (index, species) in species_of(is_lite).enumerate() {
                birds.push(Bird::new(species, first_slot + index * SLOTS_PER_BIRD, is_lite, random));
            }
        }
        Self { birds, flocks: [Flock::new(Species::Pigeon), Flock::new(Species::Gull)], clock: 0.0 }
    }

    fn hide(&mut self, flock: usize, mesh: &mut SlotMesh) {
        self.flocks[flock].is_present = false;
        let species = self.flocks[flock].species;
        for bird in self.birds.iter_mut().filter(|bird| bird.species == species) {
            bird.is_present = false;
            for slot in 0..SLOTS_PER_BIRD {
                mesh.hide(bird.first_slot + slot);
            }
        }
    }

    fn spawn(&mut self, flock: usize, frame: &StreetFrame, random: &mut dyn Random) {
        let flock = &mut self.flocks[flock];
        flock.spawn_timer = 1.2;
        flock.is_perched = false;
        if !flock.find_place([16.0, 44.0], frame, random) {
            return;
        }
        flock.is_present = true;
        let count = flock.species.flock_size(frame.is_rich);
        let birds = self.birds.iter_mut().filter(|bird| bird.species == flock.species && (frame.is_rich || bird.is_lite));
        for (index, bird) in birds.enumerate() {
            bird.settle(flock.seat(bird, index, count, frame));
        }
        flock.spawn_timer = 6.0;
    }

    fn land(&mut self, flock: usize, frame: &StreetFrame, random: &mut dyn Random) {
        let flock = &mut self.flocks[flock];
        flock.has_destination = true;
        flock.choose_destination(frame, random);
        let count = flock.species.flock_size(frame.is_rich);
        let birds = self.birds.iter_mut().filter(|bird| bird.species == flock.species && bird.is_present);
        for (index, bird) in birds.enumerate() {
            bird.aim_at(flock.seat(bird, index, count, frame));
        }
        flock.rest = 9.0 + random.unit() * 10.0;
    }

    fn leave_perch(&mut self, flock: usize, frame: &StreetFrame) {
        let flock = &mut self.flocks[flock];
        flock.fly = 0.8;
        flock.has_destination = false;
        flock.orbit = flock.at;
        flock.turn = 1.0;
        for bird in self.birds.iter_mut().filter(|bird| bird.species == flock.species && bird.is_present) {
            bird.startle([frame.player.x - bird.at[0], frame.player.y - bird.at[1]], bird.seed * 0.9);
        }
    }

    pub(super) fn step(
        &mut self,
        frame: &StreetFrame,
        bodies: &[RigidBody],
        mesh: &mut SlotMesh,
        random: &mut dyn Random,
        events: &mut Vec<StreetEvent>,
    ) {
        let (dt, player) = (frame.dt, &frame.player);
        self.clock += dt;
        let is_day = frame.night < 0.7;
        let is_active = player.eyes < 40.0 && frame.mode != PlayerMode::Sub;
        for index in 0..self.flocks.len() {
            let flock = &mut self.flocks[index];
            flock.spawn_timer -= dt;
            let is_away_for_winter = flock.species == Species::Gull && frame.is_winter();
            let distance = length2(flock.at[0] - player.x, flock.at[1] - player.y);
            if flock.is_present && (distance > FARTHEST || is_away_for_winter || !is_active) {
                self.hide(index, mesh);
            }
            let flock = &self.flocks[index];
            if !flock.is_present && flock.spawn_timer < 0.0 && is_active && is_day && frame.water < -1.0 && !is_away_for_winter {
                self.spawn(index, frame, random);
            }
            if !self.flocks[index].is_present {
                continue;
            }
            let is_any_flying = self.scare(index, frame, bodies, random, events);
            let flock = &mut self.flocks[index];
            if is_any_flying {
                flock.fly -= dt;
                if flock.fly < 0.0 && !flock.has_destination {
                    self.land(index, frame, random);
                }
            } else if flock.is_perched {
                flock.rest -= dt;
                if flock.rest < 0.0 && is_day {
                    self.leave_perch(index, frame);
                }
            }
            let flock = &mut self.flocks[index];
            let species = flock.species;
            for bird in self.birds.iter_mut().filter(|bird| bird.species == species && bird.is_present) {
                let wing_open = bird.step(flock, dt, self.clock, frame.street);
                bird.pose(wing_open, mesh);
            }
        }
    }
}
