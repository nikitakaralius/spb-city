//! Места в машинах: выбор места, езда пассажиром и передача руля.

use shared::driving::vehicles::vehicles;
use shared::js::hypot;
use shared::math::wrap_angle;
use shared::motion::PlayerMode;
use world::physics::driving::{CabinPose, Crew, LABELS, Occupant, seat_occupant};

use super::Movement;
use super::peers::Peer;
use super::pilot::EYES;
use super::protocol::{Mode, PlayerId, Seats};
use crate::health::PlayerBody;

const REACH: f64 = 3.8;
const STEP_HEIGHT: f64 = 1.6;
/// Быстрее машина уже едет: не сесть и не выйти.
const STANDING: f64 = 1.5;
const RETRY: f64 = 600.0;
/// С этим местом просят выйти.
pub const OUT: u8 = 255;
/// Взгляд пассажира, который только что сел.
const LOOK: f64 = -0.04;
const WAIT: &str = "Дождитесь остановки машины";

/// Машина самого игрока.
pub trait OwnCar {
    /// Машина на улице вместе с игроком, даже если руль пока пуст.
    fn is_on(&self) -> bool;
    fn place(&self) -> CabinPose;
    /// Скорость по осям кузова.
    fn velocity(&self) -> [f64; 2];
    /// Номер машины в гараже.
    fn model(&self) -> usize;
    /// Салон загрузился, за руль можно.
    fn is_ready(&mut self) -> bool;
    /// Гасит скорость и газ.
    fn stop(&mut self);
    /// Оставляет машину на улице.
    fn leave(&mut self);
    /// Забирает машину без следа: её ведёт другой.
    fn vanish(&mut self);
    /// Куда выйти из машины, которая стоит здесь: x, y и высота земли.
    fn exit_spot(&self, car: CabinPose) -> [f64; 3];
    /// Берёт ту же машину на том же месте.
    fn take(&mut self, model: usize, place: CabinPose) -> bool;
    /// Игрок пересел за руль или из-за руля: нажатые клавиши забыть.
    fn change_seat(&mut self, is_driving: bool);
}

/// О чём салон просит игру.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CabinOrder {
    Say(&'static str),
    /// Попросить у сервера место `seat` в машине водителя `driver`, `OUT`: выйти.
    Ask {
        driver: i32,
        seat: u8,
        model: usize,
    },
}

/// Чужая машина в этом кадре.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Driver {
    pub id: i32,
    pub place: CabinPose,
    pub velocity: [f64; 2],
}

impl Driver {
    pub fn new(id: PlayerId, place: &Movement) -> Self {
        let Movement { x, y, height, yaw, vx, vy, .. } = *place;
        Self { id: id.into(), place: CabinPose { x, y, height, yaw }, velocity: [vx, vy] }
    }

    fn is_standing(&self) -> bool {
        hypot(&self.velocity) <= STANDING
    }
}

/// Клавиши салона.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CabinKey {
    /// Shift+F.
    Toggle,
    /// F.
    Leave,
    /// Цифра от 0 до 4.
    Seat(u8),
    Escape,
}

/// Кнопка места.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeatButton {
    pub seat: u8,
    pub text: String,
    pub is_taken: bool,
    pub is_own: bool,
}

/// Панель выбора места.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeatPanel {
    pub caption: String,
    pub has_exit: bool,
    /// Список мест, если он открыт.
    pub seats: Option<Vec<SeatButton>>,
}

pub struct Cabin {
    pub crew: Crew,
    is_enabled: bool,
    is_open: bool,
    attempt: f64,
    /// Машина, в которой игрок ехал в прошлом кадре.
    previous: Option<Driver>,
    /// Ближайшая машина, в которую можно сесть.
    nearest: Option<Driver>,
    pending: Option<u8>,
}

impl Default for Cabin {
    fn default() -> Self {
        Self {
            crew: Crew::default(),
            is_enabled: false,
            is_open: false,
            attempt: f64::NEG_INFINITY,
            previous: None,
            nearest: None,
            pending: None,
        }
    }
}

impl Cabin {
    fn own_driver(&self, car: &dyn OwnCar) -> Driver {
        Driver { id: self.crew.me, place: car.place(), velocity: car.velocity() }
    }

    /// Чьи места показывать: своей машины или ближайшей.
    fn owner(&self) -> Option<Occupant> {
        let id = self.crew.own().map(|row| row.driver).or(self.nearest.map(|driver| driver.id))?;
        self.crew.rows.iter().find(|row| self.is_enabled && row.driver == id && row.id == id).copied()
    }

    fn close_if_alone(&mut self) {
        self.is_open &= self.owner().is_some();
    }

    /// Что показать. `has_keys`: играют с клавиатурой, подсказать клавиши.
    pub fn panel(&self, has_keys: bool) -> Option<SeatPanel> {
        let owner = self.owner()?;
        let own = self.crew.own();
        let rows = self.crew.seats(owner.id);
        let caption = match own {
            _ if self.is_open => "Закрыть".to_owned(),
            Some(row) if row.seat != 0 => LABELS[row.seat].to_owned(),
            Some(_) => format!("Сменить место · {}/5", rows.len()),
            None => format!("Сесть в {}", vehicles()[owner.model].model),
        };
        let button = |seat: usize| {
            let taken = rows.iter().find(|row| row.seat == seat);
            let is_own = taken.is_some_and(|row| row.id == self.crew.me);
            let state = match taken {
                Some(_) if is_own => " · вы",
                Some(_) => " · занято",
                None if own.is_some_and(|row| row.seat == 0) => " · свободно",
                None => "",
            };
            let key = if has_keys { format!("{seat} · ") } else { String::new() };
            SeatButton { seat: seat as u8, text: format!("{key}{}{state}", LABELS[seat]), is_taken: taken.is_some(), is_own }
        };
        let seats = [1, 2, 3, 4, 0].into_iter().filter(|&seat| seat != 0 || own.is_some());
        Some(SeatPanel {
            caption: caption + if has_keys { " · Shift+F" } else { "" },
            has_exit: own.is_some_and(|row| row.seat != 0),
            seats: self.is_open.then(|| seats.map(button).collect()),
        })
    }

    /// Открывает или закрывает список мест.
    pub fn toggle(&mut self) {
        self.is_open = !self.is_open;
        self.close_if_alone();
    }

    /// Нажали кнопку места.
    pub fn choose(&mut self, seat: u8, car: &mut dyn OwnCar, orders: &mut Vec<CabinOrder>) {
        let Some(owner) = self.owner().filter(|_| self.is_open) else { return };
        let own = self.crew.own().copied();
        let is_taken = self.crew.seats(owner.id).iter().any(|row| row.seat == usize::from(seat));
        if is_taken || usize::from(seat) >= LABELS.len() || (seat == 0 && own.is_none()) {
            return;
        }
        let place = if owner.id == self.crew.me { Some(self.own_driver(car)) } else { self.previous.or(self.nearest) };
        let changes_wheel = own.is_none_or(|row| seat == 0 || row.seat == 0);
        if changes_wheel && !place.is_some_and(|place| place.is_standing()) {
            orders.push(CabinOrder::Say(WAIT));
            return;
        }
        if seat == 0 && !car.is_ready() {
            orders.push(CabinOrder::Say("Салон загружается. Попробуйте ещё раз"));
            return;
        }
        self.pending = Some(seat);
        self.is_open = false;
        orders.push(CabinOrder::Ask { driver: owner.id, seat, model: owner.model });
    }

    /// Просит выпустить пассажира.
    pub fn exit(&self, orders: &mut Vec<CabinOrder>) {
        let Some(own) = self.crew.own().filter(|row| row.seat != 0) else { return };
        orders.push(if self.previous.is_some_and(|car| !car.is_standing()) {
            CabinOrder::Say(WAIT)
        } else {
            CabinOrder::Ask { driver: own.driver, seat: OUT, model: own.model }
        });
    }

    /// Отвечает, забрал ли салон клавишу себе.
    pub fn press_key(&mut self, key: CabinKey, is_repeat: bool, car: &mut dyn OwnCar, orders: &mut Vec<CabinOrder>) -> bool {
        let is_used = match key {
            CabinKey::Toggle => true,
            CabinKey::Leave => self.crew.is_riding(),
            CabinKey::Seat(_) | CabinKey::Escape => self.is_open,
        };
        if self.owner().is_none() || !is_used {
            return false;
        }
        if !is_repeat {
            match key {
                CabinKey::Toggle => self.toggle(),
                CabinKey::Leave => self.exit(orders),
                CabinKey::Seat(seat) => self.choose(seat, car, orders),
                CabinKey::Escape => self.is_open = false,
            }
        }
        true
    }

    fn release(&mut self, player: &mut PlayerBody, car: &mut dyn OwnCar) {
        if let Some(previous) = self.previous.take() {
            if car.is_on() && previous.id == self.crew.me {
                car.leave();
            }
            if player.mode == PlayerMode::Walk {
                let [x, y, ground] = car.exit_spot(previous.place);
                let eyes = ground + EYES;
                *player = PlayerBody { x, y, ground, eye_height: eyes, camera_height: eyes, rise: 0.0, ..*player };
            }
        }
        self.is_open = false;
    }

    fn sit_back(&mut self, before: Option<Occupant>, after: Occupant, player: &mut PlayerBody, car: &mut dyn OwnCar) {
        match before.filter(|row| row.seat != 0) {
            None => {
                (self.is_open, player.pitch) = (false, LOOK);
                self.previous = (after.driver == self.crew.me).then(|| self.own_driver(car));
                if self.previous.is_some() {
                    car.stop();
                    car.change_seat(false);
                    player.mode = PlayerMode::Walk;
                }
            }
            // за руль сел другой: его кузов занимает место нашего
            Some(before) if before.driver == self.crew.me && after.driver != self.crew.me => {
                car.vanish();
                self.previous = self.previous.map(|previous| Driver { id: after.driver, ..previous });
            }
            Some(_) => {}
        }
    }

    fn take_wheel(&mut self, before: Occupant, after: Occupant, player: &mut PlayerBody, car: &mut dyn OwnCar) {
        let place = if before.driver == self.crew.me {
            Some(car.place())
        } else {
            self.previous.map(|previous| previous.place).or_else(|| self.crew.cars.get(&before.driver).copied())
        };
        if place.is_some_and(|place| car.take(after.model, place)) {
            car.change_seat(true);
            player.mode = PlayerMode::Car;
        }
        (self.previous, self.is_open) = (None, false);
    }

    /// Сервер рассказал, кто где сидит.
    pub fn update(&mut self, rows: &[Occupant], player: &mut PlayerBody, car: &mut dyn OwnCar, orders: &mut Vec<CabinOrder>) {
        let before = self.crew.own().copied();
        self.crew.rows = rows.iter().filter(|row| row.seat < LABELS.len() && row.model < vehicles().len()).copied().collect();
        self.is_enabled = true;
        let after = self.crew.own().copied();
        if self.pending.take().is_some_and(|seat| after.is_none_or(|row| row.seat != usize::from(seat))) {
            orders.push(CabinOrder::Say("Место уже занято или машина движется"));
        }
        match (before.filter(|row| row.seat != 0), after) {
            (Some(_), None) => self.release(player, car),
            (Some(before), Some(after)) if after.seat == 0 => self.take_wheel(before, after, player, car),
            (_, Some(after)) if after.seat != 0 => self.sit_back(before, after, player, car),
            _ => {}
        }
        self.close_if_alone();
    }

    pub fn receive(&mut self, seats: &Seats, player: &mut PlayerBody, car: &mut dyn OwnCar, orders: &mut Vec<CabinOrder>) {
        let row = |row: &super::protocol::Occupant| Occupant {
            id: row.id.into(),
            driver: row.driver.into(),
            seat: row.seat.into(),
            model: row.model.into(),
        };
        self.update(&seats.rows.iter().map(row).collect::<Vec<_>>(), player, car, orders);
    }

    /// Везёт пассажира вместе с машиной и ищет ближайшую свободную. `drivers`: чужие машины этого кадра.
    pub fn step(&mut self, drivers: &[Driver], player: &mut PlayerBody, car: &mut dyn OwnCar, now: f64, orders: &mut Vec<CabinOrder>) {
        let me = self.crew.me;
        let own = self.crew.own().copied();
        let is_driving = car.is_on() && (player.mode == PlayerMode::Car || own.is_some_and(|row| row.driver == me));
        let model = car.model();
        let is_known = self.crew.is_riding() || own.is_some_and(|row| row.model == model);
        if self.is_enabled && is_driving && !is_known && now - self.attempt >= RETRY {
            self.attempt = now;
            orders.push(CabinOrder::Ask { driver: me, seat: 0, model });
        }
        if !is_driving {
            self.attempt = f64::NEG_INFINITY;
        }
        let local = self.own_driver(car);
        let cars = drivers.iter().copied().chain(is_driving.then_some(local));
        self.crew.project(cars.map(|driver| (driver.id, driver.place)));
        if is_driving && own.is_none() {
            self.crew.bodies.push(seat_occupant(Occupant { id: me, driver: me, seat: 0, model }, local.place));
        }
        self.nearest = None;
        match own {
            Some(row) if row.seat != 0 && player.mode == PlayerMode::Walk => {
                let found = if row.driver == me { Some(local) } else { drivers.iter().find(|driver| driver.id == row.driver).copied() };
                if let Some(car) = found {
                    self.carry(row, car, player);
                }
            }
            Some(row) if row.seat != 0 => orders.push(CabinOrder::Ask { driver: row.driver, seat: OUT, model: row.model }),
            None if player.mode == PlayerMode::Walk => self.nearest = self.find_nearest(drivers, player),
            _ => {}
        }
        self.close_if_alone();
    }

    fn carry(&mut self, row: Occupant, car: Driver, player: &mut PlayerBody) {
        let CabinPose { height, yaw, .. } = car.place;
        let head = seat_occupant(row, car.place).head;
        player.yaw = self.previous.map_or(yaw, |previous| wrap_angle(player.yaw + wrap_angle(yaw - previous.place.yaw)));
        (player.x, player.y, player.ground, player.rise) = (head.x, head.y, height, 0.0);
        (player.eye_height, player.camera_height) = (head.height, head.height);
        self.previous = Some(car);
    }

    fn find_nearest(&self, drivers: &[Driver], player: &PlayerBody) -> Option<Driver> {
        let mut closest = (REACH, None);
        for driver in drivers {
            let away = hypot(&[driver.place.x - player.x, driver.place.y - player.y]);
            let is_far = away > closest.0 || (driver.place.height - player.ground).abs() > STEP_HEIGHT;
            let has_driver = self.crew.rows.iter().any(|row| row.id == driver.id && row.driver == driver.id);
            if !is_far && driver.is_standing() && has_driver {
                closest = (away, Some(*driver));
            }
        }
        closest.1
    }

    /// Связь пропала: пассажир выходит.
    pub fn drop_out(&mut self, player: &mut PlayerBody, car: &mut dyn OwnCar) {
        if self.crew.is_riding() {
            self.release(player, car);
        }
        *self = Self::default();
    }

    /// Сервер назвал номер игрока.
    pub fn welcome(&mut self, id: i32, player: &mut PlayerBody, car: &mut dyn OwnCar) {
        self.drop_out(player, car);
        self.crew.me = id;
    }

    /// Кого рисовать. Пассажиров рисует салон. Стоящая машина остаётся под номером прежнего водителя, даже когда руль пуст.
    pub fn is_visible(&self, peer: &Peer) -> bool {
        let id = i32::from(peer.id);
        let row = self.crew.rows.iter().find(|row| row.id == id);
        peer.place.mode != Mode::Plane && row.is_none_or(|row| row.driver == id && peer.place.mode == Mode::Car)
    }
}

/// Без сервера: места раздаёт сама игра, руль можно оставить пустым.
pub struct OfflineCabin {
    pub cabin: Cabin,
}

const LOCAL: i32 = -2;

impl Default for OfflineCabin {
    fn default() -> Self {
        let mut cabin = Cabin { is_enabled: true, ..Cabin::default() };
        cabin.crew.me = LOCAL;
        Self { cabin }
    }
}

impl OfflineCabin {
    /// Сразу выполняет просьбы о местах, остальные отдаёт игре.
    pub fn answer(&mut self, orders: Vec<CabinOrder>, player: &mut PlayerBody, car: &mut dyn OwnCar) -> Vec<&'static str> {
        let (mut said, mut more) = (Vec::new(), Vec::new());
        for order in orders {
            match order {
                CabinOrder::Say(text) => said.push(text),
                CabinOrder::Ask { seat: OUT, .. } => self.cabin.update(&[], player, car, &mut more),
                CabinOrder::Ask { seat, model, .. } => {
                    self.cabin.update(&[Occupant { id: LOCAL, driver: LOCAL, seat: seat.into(), model }], player, car, &mut more);
                }
            }
        }
        said.extend(more.into_iter().filter_map(|order| if let CabinOrder::Say(text) = order { Some(text) } else { None }));
        said
    }

    pub fn step(&mut self, player: &mut PlayerBody, car: &mut dyn OwnCar, now: f64) -> Vec<&'static str> {
        let mut orders = Vec::new();
        if !car.is_on() && self.cabin.crew.own().is_some() {
            self.cabin.update(&[], player, car, &mut orders);
        }
        self.cabin.step(&[], player, car, now, &mut orders);
        self.answer(orders, player, car)
    }
}
