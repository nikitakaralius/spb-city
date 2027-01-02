use indexmap::IndexMap;
use shared::js::max;

use crate::battle::orders::{Order, Spot};
use crate::net::protocol::{ClientMessage, Mount, Park, PlayerId, Scooter, ServerMessage};

/// Ноги игрока, которые встают на самокат.
pub trait Rider {
    /// Встаёт. `false`: ноги заняты.
    fn mount(&mut self) -> bool;

    fn dismount(&mut self);

    fn is_riding(&self) -> bool;

    /// Где оставить самокат, на котором едет игрок.
    fn place(&self) -> Spot;
}

/// Самокат, на котором никто не едет.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FreeScooter {
    pub number: u8,
    pub charge: f64,
    pub place: Spot,
}

/// Самокат под игроком: сколько метров ещё проедет.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OwnScooter {
    pub number: u8,
    pub charge: f64,
}

#[derive(Clone, Copy, Debug)]
struct Ridden {
    number: u8,
    asked: f64,
    /// Сервер согласился.
    is_confirmed: bool,
    /// Сколько проехал с последнего слова сервера.
    way: f64,
}

const ANSWER_TIME: f64 = 3000.0;

/// Кто на каком самокате. Встаёт и сходит сразу, не дожидаясь сервера: самокат должен быть быстрее, чем бежать.
/// Если сервер отдал его другому, игрок сходит.
#[derive(Clone, Debug, Default)]
pub struct Scooters {
    all: IndexMap<u8, Scooter>,
    own: PlayerId,
    ridden: Option<Ridden>,
    left: Option<FreeScooter>,
}

fn send_dismount(place: &Spot) -> Order {
    Order::Send(ClientMessage::Dismount(Park::from(place)))
}

impl Scooters {
    fn charge_left(&self, ridden: &Ridden) -> f64 {
        max(0.0, self.all.get(&ridden.number).map_or(0.0, |scooter| f64::from(scooter.charge)) - ridden.way)
    }

    /// Встаёт на этот самокат. Тот, с которого только что сошёл, ждёт слова сервера.
    pub fn mount(&mut self, number: u8, rider: &mut dyn Rider, now: f64, orders: &mut Vec<Order>) -> bool {
        if self.ridden.is_some() || self.left.is_some_and(|left| left.number == number) || !rider.mount() {
            return false;
        }
        self.ridden = Some(Ridden { number, asked: now, is_confirmed: false, way: 0.0 });
        orders.push(Order::Send(ClientMessage::Mount(Mount { number })));
        true
    }

    /// Сходит и оставляет самокат здесь.
    pub fn leave(&mut self, rider: &mut dyn Rider, orders: &mut Vec<Order>) {
        let Some(ridden) = self.ridden else { return };
        let place = rider.place();
        self.left = Some(FreeScooter { number: ridden.number, charge: self.charge_left(&ridden), place });
        self.ridden = None;
        orders.push(send_dismount(&place));
        rider.dismount();
    }

    fn undo(&mut self, reason: Option<&'static str>, rider: &mut dyn Rider, orders: &mut Vec<Order>) {
        self.ridden = None;
        rider.dismount();
        orders.extend(reason.map(Order::Say));
    }

    fn hear(&mut self, scooter: &Scooter, rider: &mut dyn Rider, orders: &mut Vec<Order>) {
        let (number, driver) = (scooter.place.number, scooter.place.driver);
        self.all.insert(number, scooter.clone());
        if self.left.is_some_and(|left| left.number == number) && driver != self.own {
            self.left = None;
        }
        let Some(ridden) = self.ridden.as_mut().filter(|ridden| ridden.number == number) else { return };
        if driver == self.own {
            (ridden.is_confirmed, ridden.way) = (true, 0.0);
            return;
        }
        let reason = match (ridden.is_confirmed, driver) {
            (true, _) => None,
            (false, 0) => Some("Самокат не завёлся"),
            (false, _) => Some("Самокат уже заняли"),
        };
        self.undo(reason, rider, orders);
    }

    pub fn receive(&mut self, message: &ServerMessage, rider: &mut dyn Rider, orders: &mut Vec<Order>) {
        match message {
            ServerMessage::Welcome(welcome) => {
                self.own = welcome.id;
                if welcome.back {
                    orders.extend(self.left.map(|left| send_dismount(&left.place)));
                    return;
                }
                self.all.clear();
                self.left = None;
                if self.ridden.is_some() {
                    self.undo(None, rider, orders);
                }
            }
            ServerMessage::Scooters(scooters) => scooters.scooters.iter().for_each(|scooter| self.hear(scooter, rider, orders)),
            _ => {}
        }
    }

    /// `way`: сколько метров проехал с прошлого раза.
    pub fn step(&mut self, way: f64, rider: &mut dyn Rider, now: f64, orders: &mut Vec<Order>) {
        let Some(ridden) = &mut self.ridden else { return };
        ridden.way += way;
        let ridden = *ridden;
        if !rider.is_riding() {
            self.leave(rider, orders);
        } else if self.charge_left(&ridden) == 0.0 {
            self.leave(rider, orders);
            orders.push(Order::Say("Самокат разрядился"));
        } else if !ridden.is_confirmed && now - ridden.asked > ANSWER_TIME {
            orders.push(send_dismount(&rider.place()));
            self.undo(Some("Самокат не завёлся"), rider, orders);
        }
    }

    pub fn own(&self) -> Option<OwnScooter> {
        self.ridden.map(|ridden| OwnScooter { number: ridden.number, charge: self.charge_left(&ridden) })
    }

    /// Все, на которых никто не едет.
    pub fn free(&self) -> impl Iterator<Item = FreeScooter> + '_ {
        self.all.values().filter_map(|scooter| {
            let (number, driver) = (scooter.place.number, scooter.place.driver);
            if self.ridden.is_some_and(|ridden| ridden.number == number) {
                return None;
            }
            let standing = (driver == 0).then(|| FreeScooter { number, charge: scooter.charge.into(), place: (&scooter.place).into() });
            self.left.filter(|left| left.number == number).or(standing)
        })
    }

    /// Занятые другими: номер и кто едет.
    pub fn taken(&self) -> impl Iterator<Item = (u8, PlayerId)> + '_ {
        let places = self.all.values().map(|scooter| (scooter.place.number, scooter.place.driver));
        places.filter(|&(_, driver)| driver != 0 && driver != self.own)
    }
}
