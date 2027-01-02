//! Машины из других игр среди стоящих машин города. Физика их не двигает: ими управляет хозяин.

use std::cell::RefCell;

use indexmap::IndexMap;
use shared::driving::vehicles::vehicles;
use shared::js::{cos, sin};
use shared::math::Vec3;
use world::physics::driving::{Crew, Seated, Sphere};
use world::physics::standing::{CarId, StandingCar, StandingCars};
use world::traffic::cars::BodyScale;
use world::traffic::models::VehicleKind;

use super::Movement;
use super::guests::seated_part;
use super::protocol::PlayerId;
use super::rams::CarOwner;
use crate::people::Target;

const GOLDEN: f64 = 0.618;
/// Половина длины и ширины, внутри которых пуля попала в кузов.
const HALF_LENGTH: f64 = 2.6;
const HALF_WIDTH: f64 = 1.3;
/// Оси машины выше её места на столько.
const AXLES: f64 = 0.15;

/// Как выглядит машина гостя.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarLook {
    pub kind: VehicleKind,
    pub color_seed: f64,
    pub scale: BodyScale,
    pub mass: f64,
}

/// Машина игрока: цвет по номеру, размер по модели из гаража.
pub fn player_look(id: PlayerId, crew: &Crew) -> CarLook {
    let id = i32::from(id);
    let model = crew.rows.iter().find(|row| row.id == id && row.driver == id).map_or(0, |row| row.model);
    let (classic, own) = (&vehicles()[0], &vehicles()[model]);
    let scale = BodyScale { height: 1.0, width: own.width / classic.width, length: own.length() / classic.length() };
    CarLook { kind: VehicleKind::Classic, color_seed: f64::from(id) * GOLDEN % 1.0, scale, mass: 1.0 }
}

/// Улица, с которой на время берут стоящие машины. Пока они взяты, город о них спрашивать нельзя.
pub trait Yard {
    fn lend(&self, work: &mut dyn FnMut(&mut StandingCars));
}

impl Yard for RefCell<StandingCars> {
    fn lend(&self, work: &mut dyn FnMut(&mut StandingCars)) {
        work(&mut self.borrow_mut());
    }
}

/// Машины гостей: игроков или полиции, которая за ними гонится.
#[derive(Clone, Debug, Default)]
pub struct GuestCars {
    cars: IndexMap<CarOwner, CarId>,
}

impl GuestCars {
    /// Ставит машины этого кадра, а тех, кого больше не видно, убирает.
    pub fn show(&mut self, standing: &mut StandingCars, drivers: &[(CarOwner, Movement, CarLook)]) {
        self.cars.retain(|owner, car| {
            let is_present = drivers.iter().any(|(driver, ..)| driver == owner);
            if !is_present {
                standing.remove(*car);
            }
            is_present
        });
        for &(owner, place, look) in drivers {
            let id = *self.cars.entry(owner).or_insert_with(|| standing.add(StandingCar::default()));
            let Some(car) = standing.get_mut(id) else { continue };
            let CarLook { kind, color_seed, scale, mass } = look;
            let Movement { x, y, yaw, height, vx, vy, spin, .. } = place;
            let old = *car;
            *car =
                StandingCar { x, y, z: height - AXLES, yaw, vx, vy, spin, mass, scale: Some(scale), color_seed, kind: Some(kind), ..old };
            (car.lit, car.is_shown, car.is_foreign) = (1.0, true, true);
        }
    }

    pub fn ids(&self) -> impl Iterator<Item = (CarOwner, CarId)> {
        self.cars.iter().map(|(&owner, &id)| (owner, id))
    }

    /// Чья это машина, если её ведёт другая игра.
    pub fn driver_of(&self, car: CarId) -> Option<CarOwner> {
        self.ids().find(|&(_, id)| id == car).map(|(owner, _)| owner)
    }

    pub fn has(&self, player: PlayerId) -> bool {
        self.cars.contains_key(&CarOwner { target: player, officer: 0 })
    }

    /// Чей кузов в этой точке сцены.
    pub fn vehicle_at(&self, standing: &StandingCars, point: Vec3) -> Option<CarOwner> {
        let is_inside = |id: CarId| {
            standing.get(id).is_some_and(|car| {
                let (dx, dy, s, c) = (point.x - car.x, -point.z - car.y, sin(car.yaw), cos(car.yaw));
                (dx * s + dy * c).abs() < HALF_LENGTH && (dx * c - dy * s).abs() < HALF_WIDTH
            })
        };
        self.ids().find(|&(_, id)| is_inside(id)).map(|(owner, _)| owner)
    }

    fn is_reachable(&self, seated: &Seated, crew: &Crew) -> bool {
        let driver = seated.who.driver;
        seated.who.id != crew.me && (driver == crew.me || PlayerId::try_from(driver).is_ok_and(|driver| self.has(driver)))
    }

    /// Сидящие в машинах игроков: голова, грудь и колени каждого.
    pub fn occupants(&self, crew: &Crew) -> Vec<Target> {
        let parts = |seated: &Seated| {
            let id = PlayerId::try_from(seated.who.id).ok();
            let part = |Sphere { x, y, height, radius }: Sphere| Some(seated_part(id?, [x, y, height], radius));
            [seated.head, seated.chest, seated.knees].map(part)
        };
        crew.bodies.iter().filter(|seated| self.is_reachable(seated, crew)).flat_map(parts).flatten().collect()
    }

    /// Кого ранит пуля в этой точке: сидящего в ней, а через кузов хозяина машины. Своя машина от своих пуль защищает.
    pub fn owner_at(&self, standing: &StandingCars, crew: &Crew, point: Vec3) -> Option<PlayerId> {
        let touched = crew.touching([point.x, -point.z], point.y, 0.0, 0.0);
        if let Some(seated) = touched.iter().find(|seated| self.is_reachable(seated, crew)) {
            return PlayerId::try_from(seated.who.id).ok();
        }
        self.vehicle_at(standing, point).map(|owner| owner.target).filter(|&owner| i32::from(owner) != crew.current())
    }
}
