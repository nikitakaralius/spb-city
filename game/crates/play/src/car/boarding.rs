//! Посадка в машину и выход из неё: своя машина города и общие машины боя.

use shared::js::round;
use shared::math::length2;
use shared::motion::PlayerMode;
use world::physics::driving::Crew;
use world::physics::standing::{CarId, StandingCar, StandingCars};
use world::traffic::fleet::{CityFleet, FleetCar, FleetStreet, Footing, OwnCar, Seat, is_beside_car};

use super::crash::Crash;
use super::delivery::{CarDelivery, DeliveryStreet, PlayerPlace};
use super::obstacles::{AXLES, CarStreet};
use super::player::{CarSpot, DriverLook, PlayerCar};
use crate::battle::garage::{Fleet, SharedCar};
use crate::battle::orders::Spot;

/// Сколько горит метка над машиной, секунды.
const MARK_TIME: f64 = 8.0;
/// Салон ещё собирается: столько ждём молча.
const SILENCE: f64 = 0.35;

/// Игрок глазами посадки.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pedestrian {
    pub place: PlayerPlace,
    /// Высота под ногами.
    pub ground: f64,
    pub yaw: f64,
    /// Едет пассажиром, участвует в гонке или переносится в другое место.
    pub is_busy: bool,
}

impl Pedestrian {
    fn footing(&self) -> Footing {
        Footing { x: self.place.x, y: self.place.y, ground: self.ground }
    }
}

/// Что сделать остальной игре.
#[derive(Clone, Debug, PartialEq)]
pub enum BoardingNews {
    /// Сел за руль: режим `Car`, картинку прикрыть прошлым кадром.
    TookSeat,
    /// Вышел и стоит здесь: `Locomotion::stand_beside_car`.
    Stood([f64; 3]),
    /// Сначала надо встать на ноги: машина отмечена, дальше игрок идёт к ней сам.
    GoWalking,
    Say(String),
}

/// Ждёт салона, привозит машину к игроку и помнит, долго ли показывать, где она.
#[derive(Clone, Debug, Default)]
pub struct Boarding {
    /// Сколько уже ждёт салона.
    waiting: Option<f64>,
    has_told: bool,
    mark_left: f64,
    delivery: CarDelivery,
}

struct NearStreet<'a, 'b> {
    car: &'a mut PlayerCar,
    street: &'a mut CarStreet<'b>,
    person: Pedestrian,
}

impl DeliveryStreet for NearStreet<'_, '_> {
    fn parked_car(&self) -> Option<[f64; 2]> {
        self.car.parked().and_then(|id| self.street.standing.get(id)).map(|car| [car.x, car.y])
    }

    fn is_ready(&self) -> bool {
        self.street.tiles.are_ready(self.person.place.x, self.person.place.y, 300.0, 150.0)
    }

    fn park_near(&mut self) -> bool {
        let Pedestrian { place: PlayerPlace { x, y, .. }, yaw, ground, .. } = self.person;
        self.car.park_near(self.street, CarSpot { x, y, heading: yaw, ground })
    }
}

fn parked<'a>(car: &PlayerCar, standing: &'a StandingCars) -> Option<&'a StandingCar> {
    car.parked().and_then(|id| standing.get(id))
}

/// Стоит ли игрок у своей машины так, что может сесть.
pub fn can_board(car: &PlayerCar, standing: &StandingCars, person: &Pedestrian) -> bool {
    person.place.mode == PlayerMode::Walk && parked(car, standing).is_some_and(|car| is_beside_car(car, person.footing()))
}

/// Выходит из машины: игрок встаёт рядом.
pub fn get_out(car: &mut PlayerCar, street: &mut CarStreet<'_>, crew: &Crew) -> BoardingNews {
    let place = car.exit_spot(street, crew, None);
    car.leave(street.standing);
    BoardingNews::Stood(place)
}

impl Boarding {
    /// Показывать ли, где машина.
    pub fn is_car_marked(&self) -> bool {
        self.mark_left > 0.0
    }

    pub fn mark_car(&mut self) {
        self.mark_left = MARK_TIME;
    }

    /// Игрок просит посадить его: сажает, заводит или показывает, где машина. Просьбу сесть в общую машину боя решает сервер.
    pub fn want(
        &mut self,
        car: &mut PlayerCar,
        standing: &mut StandingCars,
        person: &Pedestrian,
        look: &mut DriverLook,
        is_battle: bool,
    ) -> Option<BoardingNews> {
        if person.is_busy || person.place.mode == PlayerMode::Car {
            return None;
        }
        if person.place.mode != PlayerMode::Walk {
            self.mark_car();
            return Some(BoardingNews::GoWalking);
        }
        if !can_board(car, standing, person) {
            return Some(self.point_at_car(parked(car, standing), person, is_battle));
        }
        if !car.is_ready {
            self.waiting.get_or_insert(0.0);
            return None;
        }
        self.sit(car, standing, look)
    }

    fn point_at_car(&mut self, parked: Option<&StandingCar>, person: &Pedestrian, is_battle: bool) -> BoardingNews {
        let Some(car) = parked else {
            return BoardingNews::Say(if is_battle { "Свободных машин нет" } else { "Рядом нет дороги" }.into());
        };
        self.mark_car();
        let distance = round(length2(car.x - person.place.x, car.y - person.place.y));
        BoardingNews::Say(format!("Машина в {distance} м, подойди к ней"))
    }

    fn sit(&mut self, car: &mut PlayerCar, standing: &mut StandingCars, look: &mut DriverLook) -> Option<BoardingNews> {
        self.waiting = None;
        self.has_told = false;
        car.board(standing, look).then_some(BoardingNews::TookSeat)
    }

    /// Кадр. `delivers`: машину привозят к игроку сами, в бою и в гонке нет.
    pub fn step(
        &mut self,
        dt: f64,
        car: &mut PlayerCar,
        street: &mut CarStreet<'_>,
        person: &Pedestrian,
        look: &mut DriverLook,
        delivers: bool,
    ) -> Option<BoardingNews> {
        self.mark_left -= dt;
        let mut news = None;
        if let Some(waited) = self.waiting {
            if !can_board(car, street.standing, person) {
                (self.waiting, self.has_told) = (None, false);
            } else if car.is_ready {
                news = self.sit(car, street.standing, look);
            } else {
                self.waiting = Some(waited + dt);
                if waited + dt > SILENCE && !self.has_told {
                    self.has_told = true;
                    news = Some(BoardingNews::Say("Завожу".into()));
                }
            }
        }
        if delivers && !person.is_busy {
            let place = match news {
                Some(BoardingNews::TookSeat) => PlayerPlace { mode: PlayerMode::Car, ..person.place },
                _ => person.place,
            };
            if self.delivery.step(dt, place, &mut NearStreet { car, street, person: *person }) {
                self.mark_car();
            }
        }
        news
    }
}

/// Забирает общую машину с улицы и запоминает, где она стояла: за руль игрока сажают сразу после.
struct Chair {
    can_sit: bool,
    is_ready: bool,
    seat: Option<CarSpot>,
}

impl Seat for Chair {
    fn can_sit(&self) -> bool {
        self.can_sit
    }

    fn prepare_cabin(&mut self) -> bool {
        self.is_ready
    }

    fn sit(&mut self, cars: &mut StandingCars, own: &mut OwnCar) {
        let Some(car) = own.parked.take().and_then(|id| cars.remove(id)) else { return };
        self.seat = Some(CarSpot { x: car.x, y: car.y, heading: car.yaw, ground: car.z + AXLES });
        own.is_driving = true;
    }
}

/// Общие машины боя на настоящей улице: через них `battle::garage::Garage` сажает и высаживает игрока.
pub struct BattleFleet<'a, 'b> {
    pub fleet: &'a mut CityFleet,
    pub car: &'a mut PlayerCar,
    pub street: &'a mut CarStreet<'b>,
    pub crash: &'a mut Crash,
    pub crew: &'a Crew,
    pub person: Pedestrian,
    pub look: &'a mut DriverLook,
    /// Сюда ложатся посадка и выход.
    pub news: &'a mut Vec<BoardingNews>,
}

impl BattleFleet<'_, '_> {
    /// Зовёт общие машины и, если игрок сел, сажает его за руль.
    fn with_street<T>(&mut self, call: impl FnOnce(&mut CityFleet, &mut FleetStreet<'_>, &world::physics::ground::CityGround) -> T) -> T {
        let can_sit = !self.person.is_busy && self.person.place.mode == PlayerMode::Walk;
        let mut chair = Chair { can_sit, is_ready: self.car.is_ready, seat: None };
        let mut street =
            FleetStreet { cars: self.street.standing, own: &mut self.car.own, seat: &mut chair, player: self.person.footing() };
        let answer = call(self.fleet, &mut street, self.street.ground);
        if let Some(spot) = chair.seat {
            self.car.take_wheel(self.street.standing, spot, self.look);
            self.person.place.mode = PlayerMode::Car;
            self.news.push(BoardingNews::TookSeat);
        }
        answer
    }

    /// Кадр: сажает, как готов салон, и убирает обычные стоянки из-под общих машин.
    pub fn step(&mut self, dt: f64) {
        let Some(free) = self.with_street(|fleet, street, _| fleet.step(dt, street)) else { return };
        let bodies: Vec<StandingCar> = free.iter().filter_map(|&id: &CarId| self.street.standing.get(id).copied()).collect();
        self.crash.clear_parked(self.street, &bodies);
    }

    /// Номер общей машины под рукой.
    pub fn near(&self) -> Option<u8> {
        self.fleet.near(self.street.standing, &self.car.own, self.person.footing())
    }
}

impl Fleet for BattleFleet<'_, '_> {
    fn is_driving(&self) -> bool {
        self.car.own.is_driving
    }

    fn get_out(&mut self) {
        let news = get_out(self.car, self.street, self.crew);
        self.person.place.mode = PlayerMode::Walk;
        self.news.push(news);
    }

    fn driven(&self) -> Option<u8> {
        self.fleet.driven(&self.car.own)
    }

    fn set(&mut self, cars: &[SharedCar]) {
        let cars: Vec<FleetCar> = cars
            .iter()
            .map(|&SharedCar { number, place: Spot { x, y, height, yaw }, driver }| FleetCar {
                number,
                x,
                y,
                height,
                yaw,
                has_driver: driver.is_some(),
            })
            .collect();
        let garage = self.car.car.garage;
        self.with_street(|fleet, street, ground| {
            let dress = |car: &mut StandingCar| car.scale = Some(garage.exterior(car.color_seed));
            fleet.set(&cars, street, &mut |x, y, height| ground.road_height(x, y, height), &dress);
        });
    }

    fn is_beside(&self, number: u8) -> bool {
        self.fleet.is_beside(number, self.street.standing, self.person.footing())
    }

    fn board(&mut self, number: u8) -> bool {
        self.with_street(|fleet, street, _| fleet.board(number, street))
    }

    fn place_of(&mut self, number: u8) -> Option<Spot> {
        let FleetCar { x, y, height, yaw, .. } = self.fleet.place_of(number, self.street.standing, &self.car.own)?;
        Some(Spot { x, y, height, yaw })
    }

    fn hand_over(&mut self, number: u8) {
        self.fleet.hand_over(number, &mut self.car.own);
    }
}
