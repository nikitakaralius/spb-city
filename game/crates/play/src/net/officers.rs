//! Полиция, которая гонится за другими игроками: её ведут их игры, здесь она видна и слышна.

use indexmap::IndexMap;
use shared::people::Pose;
use world::physics::standing::StandingCars;
use world::traffic::cars::BodyScale;

use super::Movement;
use super::gait::Walking;
use super::guest_cars::{CarLook, GuestCars};
use super::guests;
use super::protocol::{Mode, Officer, Patrol, PlayerId, Weapon};
use super::rams::CarOwner;
use super::track::{Push, Track};
use super::troupe::{Actor, Troupe, officer_pose};
use crate::people::{Target, Who};
use crate::police::chase::{Ear, MODELS, Siren, SirenSound, lights_of};
use crate::police::squad::{BARREL, FOREIGN_SLOTS, build_squad};
use crate::police::world::PoliceCar;
use crate::shots::Terrain;
use shared::math::Vec3;

const BEHIND: f64 = 220.0;
const SILENCE: f64 = 1500.0;
/// Столько миллисекунд после своего попадания падение полицейского считается своим.
const CREDIT: f64 = 2000.0;

#[derive(Clone, Debug)]
struct NearCop {
    track: Track,
    walking: Walking,
}

/// Что слышно и кто упал за кадр.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OfficersFrame {
    /// Под ними растекается кровь.
    pub fallen: Vec<Actor>,
    pub siren: Option<SirenSound>,
}

#[derive(Clone, Debug)]
pub struct Officers {
    near: IndexMap<CarOwner, NearCop>,
    heard: IndexMap<PlayerId, f64>,
    wounded: IndexMap<CarOwner, f64>,
    pub cars: GuestCars,
    pub troupe: Troupe,
    siren: Siren,
}

impl Default for Officers {
    fn default() -> Self {
        Self {
            near: IndexMap::new(),
            heard: IndexMap::new(),
            wounded: IndexMap::new(),
            cars: GuestCars::default(),
            troupe: Troupe::new(build_squad(FOREIGN_SLOTS)),
            siren: Siren::default(),
        }
    }
}

const fn number_of(CarOwner { target, officer }: CarOwner) -> u32 {
    (target as u32) << 8 | officer as u32
}

const fn owner_of(id: u32) -> CarOwner {
    CarOwner { target: (id >> 8) as PlayerId, officer: id as u8 }
}

fn look_of(owner: CarOwner) -> CarLook {
    let (kind, color_seed) = MODELS[number_of(owner) as usize % MODELS.len()];
    let scale = BodyScale { height: PoliceCar::SIZE, length: 1.0, width: 1.0 };
    CarLook { kind, color_seed, scale, mass: PoliceCar::MASS }
}

impl Officers {
    /// Отвечает, сколько полицейских упало от пуль этого игрока. `now` по своим часам.
    pub fn receive(&mut self, Patrol { id, officers }: &Patrol, now: f64) -> usize {
        self.near.retain(|owner, _| owner.target != *id || officers.iter().any(|officer| officer.number == owner.officer));
        self.heard.insert(*id, now);
        officers.iter().filter(|officer| self.see(*id, officer, now)).count()
    }

    fn see(&mut self, target: PlayerId, Officer { number, health, motion }: &Officer, now: f64) -> bool {
        let owner = CarOwner { target, officer: *number };
        let motion = Movement::from(motion);
        let Some(cop) = self.near.get_mut(&owner) else {
            self.near.insert(owner, NearCop { track: Track::behind(motion, BEHIND), walking: Walking::new(*health, None) });
            return false;
        };
        let has_died = cop.walking.health > 0 && *health == 0;
        cop.walking.health = *health;
        cop.track.push(motion);
        has_died && self.wounded.swap_remove(&owner).is_some_and(|at| now - at < CREDIT)
    }

    /// Хозяин вышел из игры.
    pub fn forget(&mut self, owner: PlayerId) {
        self.heard.shift_remove(&owner);
        self.near.retain(|cop, _| cop.target != owner);
    }

    pub fn clear(&mut self) {
        self.near.clear();
        self.heard.clear();
    }

    pub fn place(&self, owner: CarOwner) -> Option<&Movement> {
        self.near.get(&owner)?.walking.shown.as_ref()
    }

    /// Этот игрок попал в чужого полицейского.
    pub fn hit(&mut self, owner: CarOwner, now: f64) {
        self.wounded.insert(owner, now);
    }

    pub fn nudge(&mut self, owner: CarOwner, push: Push) {
        if let Some(cop) = self.near.get_mut(&owner) {
            cop.track.nudge(push);
        }
    }

    pub fn recoil(&mut self, owner: CarOwner) {
        if let Some(cop) = self.near.get_mut(&owner) {
            cop.walking.kick = 1.0;
        }
    }

    pub fn muzzle(&self, owner: CarOwner) -> Option<Vec3> {
        self.troupe.muzzle(number_of(owner), BARREL)
    }

    pub fn targets(&self) -> Vec<Target> {
        let target = |Target { who, body, .. }: Target| match who {
            Who::Player(guest) => Some(guests::officer(owner_of(guest.id), body)),
            Who::Man(_) => None,
        };
        self.troupe.targets().into_iter().filter_map(target).collect()
    }

    /// `now` по своим часам, `time` по часам сервера.
    pub fn step(&mut self, standing: &mut StandingCars, land: &dyn Terrain, ear: Ear, [now, time]: [f64; 2], dt: f64) -> OfficersFrame {
        let silent: Vec<PlayerId> = self.heard.iter().filter(|&(_, at)| now - at > SILENCE).map(|(&owner, _)| owner).collect();
        for owner in silent {
            self.forget(owner);
        }
        let (mut cops, mut poses, mut drivers) = (Vec::new(), Vec::<Pose>::new(), Vec::new());
        for (&owner, NearCop { track, walking }) in &mut self.near {
            let place = track.show(time, dt);
            walking.step(place, dt);
            if place.mode == Mode::Car {
                drivers.push((owner, place, look_of(owner)));
                continue;
            }
            let Movement { x, y, height, yaw, pitch, .. } = place;
            let actor = Actor { id: number_of(owner), x, y, height, yaw, pitch, dead: walking.dead, ..Actor::default() };
            cops.push(actor);
            poses.push(officer_pose(walking, place.weapon != Weapon::Empty, pitch));
        }
        let ground = |x: f64, y: f64, below: f64| land.ground(x, y, Some(below));
        let fallen = self.troupe.show(&cops, !cops.is_empty(), [ear.x, ear.y], ground, |stage, slot, shown| {
            if let Some((number, place)) = shown {
                stage.show(slot, place, &poses[number]);
            }
        });
        let fallen = cops.into_iter().filter(|cop| fallen.contains(&cop.id)).collect();
        if self.near.is_empty() {
            self.troupe.stage.dismiss();
        }
        self.cars.show(standing, &drivers);
        let siren = self.siren.step(ear, true, drivers.iter().map(|(_, place, _)| [place.x, place.y]), dt);
        OfficersFrame { fallen, siren }
    }

    /// Все, кого видно: чей, где и сколько здоровья.
    pub fn all(&self) -> impl Iterator<Item = (CarOwner, Movement, u8)> {
        self.near.iter().filter_map(|(&owner, cop)| Some((owner, cop.walking.shown?, cop.walking.health)))
    }

    /// Откуда светят мигалки двух ближайших машин, в осях сцены.
    pub fn lights(&self, ear: Ear) -> Option<[[f64; 2]; 2]> {
        let cars = self.all().filter(|(_, place, _)| place.mode == Mode::Car);
        lights_of(ear, cars.map(|(_, place, _)| [place.x, place.y]))
    }
}
