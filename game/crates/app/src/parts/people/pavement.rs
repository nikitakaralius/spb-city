//! Улица для людей под огнём и под колёсами: куда льётся кровь, где земля, кто кричит.

use super::{Crowded, People};
use crate::world::World;
use play::car::{self, Ahead};
use play::people::{DangerousCar, PeopleWorld, Seen, Street, Target, TownPeople};
use play::shots::{Pools, Spill, Terrain};
use render::particles::{ParticleCloud, Puff};
use shared::math::Vec3;
use shared::random::Random;
use std::cell::RefCell;
use world::physics::ground::CityGround;

/// Чем город отвечает людям.
struct Pavement<'a> {
    ground: &'a CityGround,
    water_level: f64,
    cloud: &'a mut ParticleCloud,
    pools: &'a mut Pools,
    cries: &'a mut Vec<f64>,
    clock: f64,
}

impl Terrain for Pavement<'_> {
    fn ground(&self, x: f64, y: f64, below: Option<f64>) -> Option<f64> {
        self.ground.height(x, y, below.unwrap_or(f64::INFINITY))
    }

    fn has_water(&self, x: f64, y: f64) -> bool {
        self.ground.is_water(x, y)
    }

    fn water_level(&self) -> f64 {
        self.water_level
    }
}

impl PeopleWorld for Pavement<'_> {
    fn is_inside_building(&self, x: f64, y: f64) -> bool {
        self.ground.is_inside_building(x, y)
    }

    fn spill(&mut self, spill: Spill, random: &mut dyn Random) {
        self.pools.add(spill, self.clock, random);
    }

    fn emit(&mut self, puff: &Puff, random: &mut dyn Random) {
        self.cloud.emit(puff, random);
    }

    fn cry_out(&mut self, voice: f64) {
        self.cries.push(voice);
    }
}

/// Дело среди людей под огнём.
pub fn among_people<T>(world: &mut World, random: &mut dyn Random, work: impl FnOnce(&mut TownPeople, &mut Street<'_>) -> T) -> T {
    let water_level = world.outdoors.flood.water_level();
    let World { people, ground, props, player, car, .. } = world;
    let state = &car.vehicle.state;
    let car = car.vehicle.own.is_driving.then(|| DangerousCar {
        x: state.x,
        y: state.y,
        yaw: state.heading,
        speed: state.speed,
        side_speed: state.side_speed,
    });
    let People { around: Crowded { town, folk, crowd, stage, guests }, pools, cries, clock, .. } = people;
    let mut pavement = Pavement { ground, water_level, cloud: &mut props.particles.cloud, pools, cries, clock: *clock };
    let viewer = [player.x, player.y, player.yaw];
    let mut street = Street { world: &mut pavement, people: folk, crowd, stage, guests, viewer, car, now: *clock, random };
    work(town, &mut street)
}

/// Прохожие на пути машины.
pub struct Crossing<'a> {
    around: &'a mut Crowded,
    pavement: Pavement<'a>,
    random: &'a mut dyn Random,
    viewer: [f64; 3],
    /// кого уже нашёл луч: по номеру их потом бьют
    found: RefCell<Vec<(u64, Target)>>,
}

impl<'a> Crossing<'a> {
    pub fn new(
        people: &'a mut People,
        ground: &'a CityGround,
        water_level: f64,
        cloud: &'a mut ParticleCloud,
        viewer: [f64; 3],
        random: &'a mut dyn Random,
    ) -> Self {
        let People { around, pools, cries, clock, .. } = people;
        let pavement = Pavement { ground, water_level, cloud, pools, cries, clock: *clock };
        Self { around, pavement, random, viewer, found: RefCell::default() }
    }
}

impl car::People for Crossing<'_> {
    fn trace(&self, from: Vec3, direction: Vec3, reach: f64) -> Option<Ahead> {
        let Crowded { town, folk, crowd, stage, guests } = &*self.around;
        let seen = Seen { ground: &self.pavement, people: folk, crowd, stage, guests };
        let (target, _) = town.trace(&seen, from.to_array(), direction.to_array(), reach)?;
        let play::shots::PersonId(person) = target.who.into();
        self.found.borrow_mut().push((person, target));
        Some(Ahead { person, is_lying: target.is_down })
    }

    fn hit(&mut self, person: u64, direction: Vec3, force: f64) {
        let found = self.found.get_mut().iter().rfind(|(number, _)| *number == person);
        let Some((_, target)) = found.copied() else { return };
        let Self { around: Crowded { town, folk, crowd, stage, guests }, pavement, random, viewer, .. } = self;
        let now = pavement.clock;
        let mut street =
            Street { world: pavement, people: folk, crowd, stage, guests, viewer: *viewer, car: None, now, random: &mut **random };
        town.hit(&mut street, &target, direction.to_array(), force);
    }
}
