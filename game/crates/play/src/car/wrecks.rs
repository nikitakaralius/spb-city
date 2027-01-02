use std::collections::HashMap;
use std::f64::consts::PI;

use shared::js::{cos, hypot, max, min, sin};
use world::physics::contacts::CarOwner;
use world::physics::standing::{CarId, ParkedSpot, StandingCar, StruckBody};

use super::collision::{CIRCLE_RADIUS, CIRCLES};
use super::street::{CrashStreet, ParkedPlace, TrafficCar};

const DRIVER_NOTICES: f64 = 1.2;
const LIMIT: usize = 40;
const FORGET_DISTANCE: f64 = 220.0;
const ROOM: f64 = CIRCLE_RADIUS * 2.0;
const TILE_MARGIN: f64 = 5.0;

/// Учёт сдвинутых машин: забирает их с парковки и из потока, забывает далёкие.
#[derive(Clone, Debug, Default)]
pub(super) struct Wrecks {
    pub bodies: Vec<CarId>,
    /// Растёт, когда со стоянки пропала машина.
    pub version: u32,
    /// Чем стали машины, которых на прежнем месте уже нет.
    loosened: HashMap<CarOwner, CarId>,
}

fn circles_of(car: &StandingCar) -> [[f64; 2]; 4] {
    CIRCLES.map(|offset| [car.x + sin(car.yaw) * offset, car.y + cos(car.yaw) * offset])
}

fn do_overlap(first: &StandingCar, second: &StandingCar) -> bool {
    hypot(&[first.x - second.x, first.y - second.y]) < TILE_MARGIN
        && circles_of(first).iter().any(|a| circles_of(second).iter().any(|b| hypot(&[a[0] - b[0], a[1] - b[1]]) < ROOM))
}

/// Скорость сближения с машиной потока: она ещё едет по правилам движения, а не как тело.
fn closing_speed(car: &TrafficCar, [vx, vy]: [f64; 2], [nx, ny]: [f64; 2]) -> f64 {
    -((vx - sin(car.yaw) * car.speed) * nx + (vy - cos(car.yaw) * car.speed) * ny)
}

impl Wrecks {
    fn enlist(&mut self, street: &mut impl CrashStreet, car: StandingCar) -> CarId {
        let id = street.standing_mut().add(car);
        self.bodies.push(id);
        id
    }

    fn hide(&mut self, street: &mut impl CrashStreet, spot: ParkedSpot) {
        if street.parked(spot).is_some() {
            street.hide_parked(spot);
            self.version += 1;
        }
    }

    fn loosen_parked(&mut self, street: &mut impl CrashStreet, spot: ParkedSpot, place: ParkedPlace) -> CarId {
        let ParkedPlace { x, y, yaw, look } = place;
        let body = StruckBody { is_awake: true, grip: 1.0, home: Some(spot), ..StruckBody::default() };
        let z = if look >= 1.0 { 0.17 } else { 0.03 } - 0.05;
        let id = self.enlist(street, StandingCar { x, y, z, yaw, color_seed: look % 1.0, body: Some(body), ..StandingCar::default() });
        self.hide(street, spot);
        id
    }

    fn loosen_traffic(&mut self, street: &mut impl CrashStreet, id: u32, car: TrafficCar) -> CarId {
        street.remove_traffic(id);
        let TrafficCar { x, y, z, yaw, speed, kind, color_seed, scale, .. } = car;
        let body = StruckBody { is_awake: true, grip: 0.75, has_driver: true, ..StruckBody::default() };
        let (vx, vy) = (sin(yaw) * speed, cos(yaw) * speed);
        let kind = Some(kind);
        self.enlist(
            street,
            StandingCar { x, y, z, yaw, vx, vy, kind, color_seed, scale, lit: 1.0, body: Some(body), ..StandingCar::default() },
        )
    }

    /// Тело для стоящей машины.
    fn loosen_standing(&mut self, street: &mut impl CrashStreet, id: CarId) -> Option<CarId> {
        let car = street.standing_mut().get_mut(id)?;
        if car.is_anchored {
            return None;
        }
        if car.body.is_none() {
            *car = StandingCar { is_shown: true, vx: 0.0, vy: 0.0, spin: 0.0, mass: StandingCar::MASS, ..*car };
            car.body = Some(StruckBody { is_awake: true, grip: 1.0, ..StruckBody::default() });
            self.bodies.push(id);
        }
        Some(id)
    }

    /// Тело для задетой машины. Пусто, если она останется на месте: общая машина боя, автобус, трамвай, едва задетая в потоке.
    pub fn take(&mut self, street: &mut impl CrashStreet, owner: CarOwner, velocity: [f64; 2], normal: [f64; 2]) -> Option<CarId> {
        let id = match owner {
            CarOwner::Standing(id) => return self.loosen_standing(street, id),
            CarOwner::Parked(spot) => street.parked(spot).map(|place| self.loosen_parked(street, spot, place)),
            CarOwner::Traffic(number) => match street.traffic(number) {
                Some(car) if car.is_bus || car.is_in_convoy || closing_speed(&car, velocity, normal) < DRIVER_NOTICES => return None,
                found => found.map(|car| self.loosen_traffic(street, number, car)),
            },
        };
        if let Some(id) = id {
            self.loosened.insert(owner, id);
            return Some(id);
        }
        let known = self.loosened.get(&owner).copied();
        known.filter(|&id| street.standing().get(id).is_some_and(|car| car.body.is_some()))
    }

    /// Убирает припаркованные машины, внутри которых стоят эти.
    pub fn clear_parked(&mut self, street: &mut impl CrashStreet, cars: &[StandingCar]) {
        for car in cars {
            self.clear_around(street, car);
        }
    }

    fn clear_around(&mut self, street: &mut impl CrashStreet, car: &StandingCar) {
        let mut tiles = Vec::new();
        for dx in [-TILE_MARGIN, TILE_MARGIN] {
            for dy in [-TILE_MARGIN, TILE_MARGIN] {
                if let Some(tile) = street.tile_of(car.x + dx, car.y + dy).filter(|tile| !tiles.contains(tile)) {
                    tiles.push(tile);
                }
            }
        }
        for tile in tiles {
            for index in 0..street.parked_count(tile) {
                let spot = ParkedSpot { tile, index };
                let Some(ParkedPlace { x, y, yaw, .. }) = street.parked(spot) else { continue };
                let is_near = (x - car.x).abs() < TILE_MARGIN && (y - car.y).abs() < TILE_MARGIN;
                if is_near && do_overlap(car, &StandingCar { x, y, yaw, ..StandingCar::default() }) {
                    self.hide(street, spot);
                }
            }
        }
    }

    /// Город подгружается заново вместе с машиной, которую уже сдвинули.
    pub fn keep_hidden(&mut self, street: &mut impl CrashStreet, home: Option<ParkedSpot>) {
        if let Some(spot) = home {
            self.hide(street, spot);
        }
    }

    pub fn forget_far(&mut self, street: &mut impl CrashStreet, [px, py]: [f64; 2]) {
        let distance = |street: &dyn Fn(CarId) -> Option<[f64; 2]>, id: CarId| street(id).map(|[x, y]| hypot(&[x - px, y - py]));
        let place = |id: CarId| street.standing().get(id).map(|car| [car.x, car.y]);
        let farthest = if self.bodies.len() > LIMIT {
            self.bodies.iter().filter_map(|&id| distance(&place, id)).fold(f64::NEG_INFINITY, max)
        } else {
            f64::INFINITY
        };
        let reach = min(FORGET_DISTANCE, farthest);
        let (kept, forgotten): (Vec<CarId>, Vec<CarId>) =
            self.bodies.iter().partition(|&&id| distance(&place, id).is_some_and(|distance| distance < reach));
        self.bodies = kept;
        let own = street.own_parked();
        for id in forgotten {
            if Some(id) == own {
                if let Some(car) = street.standing_mut().get_mut(id) {
                    car.body = None;
                }
            } else {
                street.standing_mut().remove(id);
            }
            self.loosened.retain(|_, loose| *loose != id);
        }
    }
}

/// Курс припаркованной машины из её поворота в плитке.
pub(super) fn yaw_of(turn: f64) -> f64 {
    PI - turn
}

impl ParkedPlace {
    /// Из записи плитки: вправо и вниз от её угла `origin`, поворот, цвет.
    pub fn in_tile(origin: [f64; 2], [right, down, turn, look]: [f64; 4]) -> Self {
        Self { x: origin[0] + right, y: origin[1] - down, yaw: yaw_of(turn), look }
    }
}
