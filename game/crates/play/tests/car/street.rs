//! Улица для столкновений: стены, едущие, стоящие и припаркованные машины.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use play::car::{Ahead, CrashStreet, ParkedPlace, People, TrafficCar};
use play::net::track::Push;
use render::particles::Puff;
use serde_json::{Value, json};
use shared::math::Vec3;
use world::physics::contacts::{CarOwner, Contacts, Hit, Pressed};
use world::physics::standing::{CarId, ParkedSpot, StandingCars};

const TILE: f64 = 500.0;

/// Стена: середина, половины длины и ширины.
#[derive(Clone, Copy)]
pub struct Wall {
    pub x: f64,
    pub y: f64,
    pub length: f64,
    pub width: f64,
}

pub type Ground = fn(f64, f64) -> Option<f64>;

pub struct Street {
    pub standing: StandingCars,
    pub traffic: BTreeMap<u32, TrafficCar>,
    /// Место `None`: машину убрали.
    pub parked: Vec<Option<[f64; 4]>>,
    pub own: Option<CarId>,
    pub walls: Vec<Wall>,
    pub ground: Ground,
    pub is_blow_told: bool,
    pub told: Vec<(Option<CarId>, CarId, Push)>,
    /// Какую машину двигали, когда спрашивали землю.
    pub moved: RefCell<Vec<Option<CarId>>>,
    moving: Cell<Option<CarId>>,
    contacts: Contacts,
}

impl Default for Street {
    fn default() -> Self {
        Self {
            standing: StandingCars::default(),
            traffic: BTreeMap::new(),
            parked: Vec::new(),
            own: None,
            walls: Vec::new(),
            ground: |_, _| Some(0.0),
            is_blow_told: false,
            told: Vec::new(),
            moved: RefCell::default(),
            moving: Cell::default(),
            contacts: Contacts::default(),
        }
    }
}

impl CrashStreet for Street {
    fn gather(&mut self, _at: [f64; 2], _ground: f64, _reach: f64, moving: CarId) {
        self.moving.set(Some(moving));
        self.contacts.clear();
        for wall in &self.walls {
            self.contacts.add_box([wall.x, wall.y], 0.0, [wall.length, wall.width], Hit::Solid);
        }
        for index in 0..self.parked.len() {
            let spot = ParkedSpot { tile: 0, index };
            if let Some(place) = self.parked(spot) {
                let hit = Hit::Car(Some(CarOwner::Parked(spot)));
                self.contacts.add_box([place.x, place.y], place.yaw, [2.15, 0.9], hit);
            }
        }
        for (&id, car) in &self.traffic {
            self.contacts.add_box([car.x, car.y], car.yaw, [2.15, 0.9], Hit::Car(Some(CarOwner::Traffic(id))));
        }
        for (id, car) in self.standing.iter().filter(|&(id, car)| car.is_shown && id != moving) {
            self.contacts.add_box([car.x, car.y], car.yaw, [2.2, 0.95], Hit::Car(Some(CarOwner::Standing(id))));
        }
    }

    fn press(&self, x: f64, y: f64, radius: f64) -> Pressed {
        self.contacts.press(x, y, radius)
    }

    fn ground(&self, x: f64, y: f64, _max_height: f64) -> Option<f64> {
        self.moved.borrow_mut().push(self.moving.get());
        (self.ground)(x, y)
    }

    fn standing(&self) -> &StandingCars {
        &self.standing
    }

    fn standing_mut(&mut self) -> &mut StandingCars {
        &mut self.standing
    }

    fn own_parked(&self) -> Option<CarId> {
        self.own
    }

    fn tile_of(&self, x: f64, y: f64) -> Option<usize> {
        ((0.0..TILE).contains(&x) && (0.0..TILE).contains(&y)).then_some(0)
    }

    fn parked_count(&self, _tile: usize) -> usize {
        self.parked.len()
    }

    fn parked(&self, spot: ParkedSpot) -> Option<ParkedPlace> {
        self.parked.get(spot.index).copied().flatten().map(|place| ParkedPlace::in_tile([0.0, 0.0], place))
    }

    fn hide_parked(&mut self, spot: ParkedSpot) {
        self.parked[spot.index] = None;
    }

    fn traffic(&self, id: u32) -> Option<TrafficCar> {
        self.traffic.get(&id).copied()
    }

    fn remove_traffic(&mut self, id: u32) {
        self.traffic.remove(&id);
    }

    fn is_blow_told(&self, _own: Option<CarId>, _foreign: CarId) -> bool {
        self.is_blow_told
    }

    fn tell_blow(&mut self, own: Option<CarId>, foreign: CarId, push: Push) {
        self.told.push((own, foreign, push));
    }
}

/// Прохожие: каждый луч находит следующего по кругу.
#[derive(Default)]
pub struct Crowd {
    /// Лежит ли.
    pub people: Vec<bool>,
    pub asked: RefCell<Vec<(Vec3, Vec3, f64)>>,
    pub hits: Vec<(u64, Vec3, f64)>,
}

impl Crowd {
    pub fn of(people: &[bool]) -> Self {
        Self { people: people.to_vec(), ..Self::default() }
    }
}

impl People for Crowd {
    fn trace(&self, from: Vec3, direction: Vec3, reach: f64) -> Option<Ahead> {
        let mut asked = self.asked.borrow_mut();
        asked.push((from, direction, reach));
        let person = (asked.len() - 1).checked_rem(self.people.len())?;
        Some(Ahead { person: person as u64, is_lying: self.people[person] })
    }

    fn hit(&mut self, person: u64, direction: Vec3, force: f64) {
        self.hits.push((person, direction, force));
    }
}

/// Пучок частиц так, как его записывала старая игра.
pub fn emitted(puff: &Puff) -> Value {
    let (place, velocity, [red, green, blue]) = (puff.place, puff.velocity, puff.color);
    json!([
        "DB.emit",
        puff.count,
        place.x,
        place.y,
        place.z,
        velocity.x,
        velocity.y,
        velocity.z,
        puff.spread,
        puff.size,
        puff.life,
        puff.gravity,
        red,
        green,
        blue,
        puff.alpha,
    ])
}

pub fn near(actual: f64, expected: f64) -> bool {
    (actual - expected).abs() < 1e-9
}
