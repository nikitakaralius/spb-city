//! Общие машины боя: где стоят, кто за рулём, посадка с разрешения сервера.

mod advice;

use indexmap::IndexMap;

pub use advice::{Advice, advise_car};

use super::orders::{Order, Spot};
use crate::net::protocol::{Board, ClientMessage, Park, Parked, PlayerId, ServerMessage};

/// Общая машина: где стоит и занята ли.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SharedCar {
    pub number: u8,
    pub place: Spot,
    pub driver: Option<PlayerId>,
}

/// Машины города, в которые садится игрок.
pub trait Fleet {
    /// Ведёт ли игрок машину.
    fn is_driving(&self) -> bool;

    fn get_out(&mut self);

    /// Машина, в которой игрок едет или в которую садится.
    fn driven(&self) -> Option<u8>;

    /// Все машины: свободные встают на улице, занятые рисует их водитель.
    fn set(&mut self, cars: &[SharedCar]);

    /// Достаёт ли игрок до свободной машины.
    fn is_beside(&self, number: u8) -> bool;

    /// Сажает в свободную машину, как только готов салон.
    fn board(&mut self, number: u8) -> bool;

    /// Где стоит свободная машина.
    fn place_of(&mut self, number: u8) -> Option<Spot>;

    /// Руль перешёл от того, с кем игрок ехал.
    fn hand_over(&mut self, number: u8);
}

const ANSWER_TIME: f64 = 3000.0;

fn send_park(spot: &Spot) -> Order {
    Order::Send(ClientMessage::Park(Park::from(spot)))
}

/// Кто за рулём общих машин. Садит и высаживает только по слову сервера.
#[derive(Clone, Debug, Default)]
pub struct Garage {
    cars: IndexMap<u8, SharedCar>,
    own: PlayerId,
    /// Какую машину попросил и когда.
    asked: Option<(u8, f64)>,
    seat: Option<u8>,
    /// Руль передали, но игрок ещё не пересел.
    handed: Option<u8>,
    left: Option<(u8, Spot)>,
}

impl Garage {
    fn driver_of(&self, number: u8) -> Option<PlayerId> {
        self.cars.get(&number)?.driver
    }

    fn is_mine(&self, number: u8) -> bool {
        self.driver_of(number) == Some(self.own)
    }

    fn show(&self, fleet: &mut dyn Fleet) {
        let shown = |car: &SharedCar| match self.left {
            Some((number, place)) if number == car.number => SharedCar { number, place, driver: None },
            _ => *car,
        };
        fleet.set(&self.cars.values().map(shown).collect::<Vec<_>>());
    }

    fn release(&mut self, number: u8, place: Spot, orders: &mut Vec<Order>) {
        self.left = Some((number, place));
        orders.push(send_park(&place));
    }

    fn forget(&mut self, fleet: &mut dyn Fleet) {
        *self = Self { own: self.own, ..Self::default() };
        if fleet.is_driving() {
            fleet.get_out();
        }
        fleet.set(&[]);
    }

    fn answer(&mut self, number: u8, fleet: &mut dyn Fleet, orders: &mut Vec<Order>) {
        let Some(driver) = self.driver_of(number).filter(|_| self.left.is_none_or(|(left, _)| left != number)) else { return };
        self.asked = None;
        if driver != self.own {
            orders.push(Order::Say("Машину уже заняли"));
        } else if fleet.is_beside(number) && fleet.board(number) {
            self.seat = Some(number);
        }
    }

    fn settle(&mut self, fleet: &mut dyn Fleet, orders: &mut Vec<Order>) {
        if self.left.is_some_and(|(number, _)| !self.is_mine(number)) {
            self.left = None;
        }
        if let Some((number, _)) = self.asked {
            self.answer(number, fleet, orders);
        }
        if self.seat.is_some_and(|number| !self.is_mine(number)) {
            (self.seat, self.handed) = (None, None);
            if fleet.is_driving() {
                fleet.get_out();
            }
        }
        let stray = self.cars.values().find(|car| car.driver == Some(self.own)).copied();
        if let Some(car) = stray.filter(|_| self.seat.is_none() && self.left.is_none()) {
            self.release(car.number, car.place, orders);
        }
    }

    /// Просит у сервера машину. Сядет игрок, когда сервер ответит.
    pub fn ask(&mut self, number: u8, now: f64, orders: &mut Vec<Order>) {
        if self.asked.is_none() {
            self.asked = Some((number, now));
            orders.push(Order::Send(ClientMessage::Board(Board { number })));
        }
    }

    /// Какую машину ведёт этот игрок: её цвет не зависит от водителя.
    pub fn number_of(&self, driver: PlayerId) -> Option<u8> {
        self.cars.values().find(|car| car.driver == Some(driver)).map(|car| car.number)
    }

    pub fn receive(&mut self, message: &ServerMessage, fleet: &mut dyn Fleet, orders: &mut Vec<Order>) {
        match message {
            ServerMessage::Welcome(welcome) => {
                self.own = welcome.id;
                if !welcome.back {
                    self.forget(fleet);
                } else if let Some((_, place)) = &self.left {
                    orders.push(send_park(place));
                }
            }
            ServerMessage::Cars(cars) => {
                for car in &cars.cars {
                    self.note(car);
                }
                self.settle(fleet, orders);
                self.show(fleet);
            }
            ServerMessage::Died(died) if died.id == self.own && fleet.is_driving() => fleet.get_out(),
            _ => {}
        }
    }

    fn note(&mut self, parked: &Parked) {
        let number = parked.number;
        let car = SharedCar { number, place: parked.into(), driver: (parked.driver != 0).then_some(parked.driver) };
        let was_others = self.driver_of(number).is_some_and(|driver| driver != self.own);
        if was_others && car.driver == Some(self.own) && self.asked.is_none() {
            (self.handed, self.seat) = (Some(number), Some(number));
        }
        self.cars.insert(number, car);
    }

    /// `now`: часы игры, мс.
    pub fn step(&mut self, now: f64, fleet: &mut dyn Fleet, orders: &mut Vec<Order>) {
        if let Some(number) = self.handed {
            if !fleet.is_driving() {
                return;
            }
            fleet.hand_over(number);
            self.handed = None;
        }
        if let Some(number) = self.seat.filter(|&number| fleet.driven() != Some(number)) {
            self.seat = None;
            let place = fleet.place_of(number).unwrap_or_else(|| self.cars[&number].place);
            self.release(number, place, orders);
            self.show(fleet);
        }
        if self.asked.is_some_and(|(_, at)| now - at > ANSWER_TIME) {
            self.asked = None;
            orders.push(Order::Say("Не получилось сесть, попробуй ещё раз"));
        }
    }
}
