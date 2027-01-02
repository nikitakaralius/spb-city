//! Общие машины города. Свободные стоят среди прочих стоящих, занятых тут нет: их рисует водитель.

use indexmap::IndexMap;
use shared::js::{cos, hypot, sin};

use super::models::VehicleKind;
use crate::physics::standing::{CarId, StandingCar, StandingCars};

#[cfg(test)]
mod tests;

/// На столько оси ниже дороги.
const AXLES: f64 = 0.15;
/// Как часто убирать стоянки из-под общих машин, секунды.
const CLEAR_PAUSE: f64 = 0.25;
const HALF_LENGTH: f64 = 2.2;
const HALF_WIDTH: f64 = 0.95;
const REACH: f64 = 1.2;
const MAX_STEP: f64 = 1.5;

/// У каждой машины свой цвет, одинаковый в играх у всех.
pub fn color_of_number(number: u8) -> f64 {
    (f64::from(number) * 0.618) % 1.0
}

/// Где стоит игрок и какая под ним земля.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Footing {
    pub x: f64,
    pub y: f64,
    pub ground: f64,
}

/// Стоит ли игрок у кузова так близко, что может сесть.
pub fn is_beside_car(car: &StandingCar, player: Footing) -> bool {
    let (dx, dy) = (player.x - car.x, player.y - car.y);
    let (sin_yaw, cos_yaw) = (sin(car.yaw), cos(car.yaw));
    (car.z + AXLES - player.ground).abs() < MAX_STEP
        && (dx * sin_yaw + dy * cos_yaw).abs() < HALF_LENGTH + REACH
        && (dx * cos_yaw - dy * sin_yaw).abs() < HALF_WIDTH + REACH
}

/// Общая машина из сети.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FleetCar {
    pub number: u8,
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub yaw: f64,
    pub has_driver: bool,
}

/// Машина игрока: ведёт он её или она ждёт на улице.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OwnCar {
    pub is_driving: bool,
    /// Машина, в которую он сядет.
    pub parked: Option<CarId>,
    pub color_seed: f64,
}

/// Посадка: её делает тот, кто ведёт игрока.
pub trait Seat {
    /// Игрок на ногах и может сесть.
    fn can_sit(&self) -> bool;

    /// Готов ли салон; если нет, начинает его собирать.
    fn prepare_cabin(&mut self) -> bool;

    /// Убирает `own.parked` с улицы и сажает игрока за руль.
    fn sit(&mut self, cars: &mut StandingCars, own: &mut OwnCar);
}

/// Улица вокруг игрока.
pub struct FleetStreet<'a> {
    pub cars: &'a mut StandingCars,
    pub own: &'a mut OwnCar,
    pub seat: &'a mut dyn Seat,
    pub player: Footing,
}

/// Общие машины. Ближайшая свободная становится машиной игрока, поэтому посадка и салон работают как с одной своей.
#[derive(Clone, Debug, Default)]
pub struct CityFleet {
    free: IndexMap<u8, CarId>,
    driven: Option<u8>,
    boarding: Option<u8>,
    clear_pause: f64,
}

impl CityFleet {
    /// Машину, из которой только что вышли, поставил сам игрок: она становится общей под своим номером.
    fn adopt_left_car(&mut self, cars: &mut StandingCars, own: &OwnCar) {
        if own.is_driving {
            return;
        }
        let Some(number) = self.driven.take() else { return };
        let Some(id) = own.parked.filter(|_| !self.free.contains_key(&number)) else { return };
        if let Some(car) = cars.get_mut(id) {
            (car.is_anchored, car.lit) = (true, 1.0);
            self.free.insert(number, id);
        }
    }

    fn remove(&mut self, number: u8, street: &mut FleetStreet<'_>) {
        let Some(id) = self.free.shift_remove(&number) else { return };
        street.cars.remove(id);
        if street.own.parked == Some(id) {
            street.own.parked = None;
        }
    }

    fn put(
        &mut self,
        place: &FleetCar,
        cars: &mut StandingCars,
        ground: &mut dyn FnMut(f64, f64, f64) -> Option<f64>,
        dress: &dyn Fn(&mut StandingCar),
    ) {
        let &FleetCar { number, x, y, height, yaw, .. } = place;
        let id = *self.free.entry(number).or_insert_with(|| {
            let color_seed = color_of_number(number);
            let mut car =
                StandingCar { kind: Some(VehicleKind::Classic), color_seed, lit: 1.0, is_anchored: true, ..StandingCar::default() };
            dress(&mut car);
            cars.add(car)
        });
        let surface = ground(x, y, height + 1.5).or_else(|| ground(x, y, height + 6.0)).unwrap_or(height);
        if let Some(car) = cars.get_mut(id) {
            (car.x, car.y, car.yaw, car.z) = (x, y, yaw, surface - AXLES);
        }
    }

    fn pick_nearest(&self, street: &mut FleetStreet<'_>) {
        let mut nearest: Option<(f64, CarId)> = None;
        for &id in self.free.values() {
            let Some(car) = street.cars.get(id) else { continue };
            let distance = hypot(&[car.x - street.player.x, car.y - street.player.y]);
            if nearest.is_none_or(|(best, _)| distance < best) {
                nearest = Some((distance, id));
            }
        }
        street.own.parked = nearest.map(|(_, id)| id);
    }

    fn take_seat(&mut self, street: &mut FleetStreet<'_>) {
        let Some(number) = self.boarding else { return };
        let free = self.free.get(&number).and_then(|id| Some((*id, street.cars.get(*id)?.color_seed)));
        let Some((id, color_seed)) = free.filter(|_| street.seat.can_sit()) else {
            self.boarding = None;
            return;
        };
        if !street.seat.prepare_cabin() {
            return;
        }
        (street.own.parked, street.own.color_seed) = (Some(id), color_seed);
        self.free.shift_remove(&number);
        self.driven = self.boarding.take();
        street.seat.sit(street.cars, street.own);
    }

    /// Ставит все машины по словам сервера. `dress`: размер кузова под модель игрока.
    pub fn set(
        &mut self,
        cars: &[FleetCar],
        street: &mut FleetStreet<'_>,
        ground: &mut dyn FnMut(f64, f64, f64) -> Option<f64>,
        dress: &dyn Fn(&mut StandingCar),
    ) {
        self.adopt_left_car(street.cars, street.own);
        if !cars.iter().any(|car| Some(car.number) == self.boarding) {
            self.boarding = None;
        }
        let standing: Vec<&FleetCar> = cars.iter().filter(|car| !car.has_driver && Some(car.number) != self.driven).collect();
        let is_gone = |number: &u8| Some(*number) != self.boarding && standing.iter().all(|car| car.number != *number);
        let gone: Vec<u8> = self.free.keys().copied().filter(is_gone).collect();
        for number in gone {
            self.remove(number, street);
        }
        for car in standing {
            self.put(car, street.cars, ground, dress);
        }
        self.clear_pause = 0.0;
        if !street.own.is_driving {
            self.pick_nearest(street);
        }
    }

    /// Сажает игрока в свободную машину, как только готов салон.
    pub fn board(&mut self, number: u8, street: &mut FleetStreet<'_>) -> bool {
        self.adopt_left_car(street.cars, street.own);
        if street.own.is_driving || !self.free.contains_key(&number) {
            return false;
        }
        self.boarding = Some(number);
        self.take_seat(street);
        true
    }

    /// Кадр. Иногда отвечает машинами, из-под которых пора убрать стоянки.
    pub fn step(&mut self, dt: f64, street: &mut FleetStreet<'_>) -> Option<Vec<CarId>> {
        self.adopt_left_car(street.cars, street.own);
        self.take_seat(street);
        if !street.own.is_driving {
            self.pick_nearest(street);
        }
        self.clear_pause -= dt;
        if self.clear_pause > 0.0 {
            return None;
        }
        self.clear_pause = CLEAR_PAUSE;
        Some(self.free().collect())
    }

    /// Машина под рукой.
    pub fn near(&self, cars: &StandingCars, own: &OwnCar, player: Footing) -> Option<u8> {
        let id = own.parked.filter(|_| !own.is_driving)?;
        let (number, _) = self.free.iter().find(|(_, car)| **car == id)?;
        cars.get(id).is_some_and(|car| is_beside_car(car, player)).then_some(*number)
    }

    /// Можно ли садиться в машину под рукой прямо сейчас. `ask` спрашивает сервер; без боя спрашивать некого.
    pub fn may_board(&self, own: &OwnCar, ask: Option<&mut dyn FnMut(u8) -> bool>) -> bool {
        let Some(ask) = ask else { return true };
        let parked = self.free.iter().find(|(_, id)| Some(**id) == own.parked);
        parked.is_some_and(|(number, _)| ask(*number))
    }

    /// Машина, в которой игрок едет или в которую садится.
    pub fn driven(&self, own: &OwnCar) -> Option<u8> {
        if own.is_driving { self.driven } else { self.boarding }
    }

    /// Руль перешёл от того, с кем игрок ехал.
    pub fn hand_over(&mut self, number: u8, own: &mut OwnCar) {
        (self.boarding, self.driven) = (None, Some(number));
        own.color_seed = color_of_number(number);
    }

    /// Достаёт ли игрок до свободной машины.
    pub fn is_beside(&self, number: u8, cars: &StandingCars, player: Footing) -> bool {
        self.free.get(&number).and_then(|id| cars.get(*id)).is_some_and(|car| is_beside_car(car, player))
    }

    /// Где стоит свободная машина.
    pub fn place_of(&mut self, number: u8, cars: &mut StandingCars, own: &OwnCar) -> Option<FleetCar> {
        self.adopt_left_car(cars, own);
        let car = cars.get(*self.free.get(&number)?)?;
        Some(FleetCar { number, x: car.x, y: car.y, height: car.z + AXLES, yaw: car.yaw, has_driver: false })
    }

    /// Свободные машины.
    pub fn free(&self) -> impl Iterator<Item = CarId> + '_ {
        self.free.values().copied()
    }
}
