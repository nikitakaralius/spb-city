//! Батл-рояль: общее состояние боя и части, которые на него смотрят. О чём бой просит игру, он складывает в список `Order`.

pub mod air;
mod allowed;
pub mod garage;
pub mod loot;
pub mod orders;
pub mod round;
pub mod scooters;
pub mod story;
pub mod zone;

pub use allowed::is_allowed;
pub use orders::Order;

use air::gliders::Flyer;
use air::{Air, AirSound};
use crate::car::Advice;
use garage::{Fleet, Garage, advise_car};
use loot::{HealingView, Loot, Looting};
use round::BattleRound;
use scooters::{Charge, Offer, ScooterRental, ScooterSound, Street};
use story::{Gliding, Page, Setting, Story};

use crate::health::feet::Feet;
use crate::health::{Health, PlayerBody, Scene};
use crate::net::peers::{Mark, Peer};
use crate::net::pilot::{Pilot, PlayerView};
use crate::net::protocol::{PlayerId, ServerMessage};
use crate::shots::Terrain;
use crate::weapon::gun::Gun;

/// Город, в котором идёт бой.
pub trait BattleTown: Terrain {
    fn is_inside_building(&self, x: f64, y: f64) -> bool;

    /// Высота крыши над точкой, не больше нуля: крыши нет.
    fn roof(&self, x: f64, y: f64) -> f64;
}

/// Всё, что бою нужно от игры за один вызов.
pub struct Arena<'a> {
    pub town: &'a dyn BattleTown,
    pub fleet: &'a mut dyn Fleet,
    pub gun: &'a mut Gun,
    pub health: &'a mut Health,
    pub feet: &'a mut Feet,
    pub player: &'a PlayerBody,
    pub scene: &'a Scene,
    pub view: &'a PlayerView,
    pub pilot: &'a Pilot,
    /// Соседи рядом.
    pub peers: &'a [Peer],
    /// Все игроки на карте.
    pub marks: &'a [Mark],
    pub names: &'a dyn Fn(PlayerId) -> String,
    pub glider: Option<Gliding>,
    pub can_open_glider: bool,
    /// Рядом машина, в которую игрок может сесть.
    pub can_board_car: bool,
    pub is_touch: bool,
    /// Игрок уже прыгал из самолёта и сходил с самоката сам.
    pub knows_jump: bool,
    pub knows_scooter: bool,
    /// Есть ли связь с сервером.
    pub is_ready: bool,
    /// Часы сервера и часы игры, мс.
    pub now: f64,
    pub time: f64,
}

/// Что показать и озвучить в этом кадре.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BattleView {
    pub page: Page,
    pub healing: HealingView,
    pub charge: Option<Charge>,
    pub offer: Option<Offer>,
    pub advice: Advice,
    /// Игрок снаружи круга: по краям экрана голубоватая пелена.
    pub is_cold: bool,
    pub air: AirSound,
    pub scooters: ScooterSound,
}

#[derive(Clone, Debug, Default)]
pub struct Battle {
    pub round: BattleRound,
    pub air: Air,
    pub garage: Garage,
    pub scooters: ScooterRental,
    pub loot: Loot,
    pub story: Story,
    was_ready: bool,
}

/// Части игры, которые нужны одной части боя.
macro_rules! looting {
    ($battle:ident, $arena:ident) => {
        Looting {
            gun: &mut *$arena.gun,
            health: &mut *$arena.health,
            player: $arena.player,
            phase: $battle.round.phase(),
            is_ready: $arena.is_ready,
        }
    };
}

fn street<'a>(round: &'a BattleRound, arena: &'a mut Arena<'_>) -> Street<'a> {
    Street {
        player: arena.player,
        scene: arena.scene,
        feet: arena.feet,
        town: arena.town,
        round,
        peers: arena.peers,
        is_ready: arena.is_ready,
        can_board_car: arena.can_board_car,
        now: arena.time,
    }
}

fn setting<'a>(round: &'a BattleRound, arena: &'a Arena<'_>) -> Setting<'a> {
    Setting {
        round,
        town: arena.town,
        marks: arena.marks,
        names: arena.names,
        place: [arena.player.x, arena.player.y],
        yaw: arena.player.yaw,
        mode: arena.player.mode,
        glider: arena.glider,
        can_open_glider: arena.can_open_glider,
        is_dead: arena.health.life.is_dead(),
        is_out: arena.health.life.is_out(),
        cause: &arena.health.life.cause,
        is_ready: arena.is_ready,
        is_touch: arena.is_touch,
        knows_jump: arena.knows_jump,
        now: arena.now,
        time: arena.time,
    }
}

impl Battle {
    /// До первого слова сервера ящики закрыты, а игрока нельзя ранить.
    pub fn new(gun: &mut Gun, health: &mut Health) -> Self {
        Loot::apply_phase(gun, health, None);
        Self::default()
    }

    pub fn receive(&mut self, message: &ServerMessage, arena: &mut Arena, orders: &mut Vec<Order>) {
        self.round.receive(message);
        self.garage.receive(message, arena.fleet, orders);
        self.scooters.receive(message, &mut street(&self.round, arena), orders);
        let own = Some(self.round.own());
        self.loot.receive(message, own, &mut looting!(self, arena), orders);
        self.story.receive(message, &setting(&self.round, arena), orders);
    }

    /// Клавиша F или кнопка самоката. Отвечает, было ли что делать.
    pub fn press_scooter(&mut self, arena: &mut Arena, orders: &mut Vec<Order>) -> bool {
        !arena.can_board_car && self.scooters.press(&mut street(&self.round, arena), orders)
    }

    /// Ноги просят сойти с самоката.
    pub fn leave_scooter(&mut self, arena: &mut Arena, orders: &mut Vec<Order>) {
        self.scooters.leave(&mut street(&self.round, arena), orders);
    }

    /// Клавиша 4 или кнопка аптечки.
    pub fn press_heal(&mut self, arena: &mut Arena) {
        self.loot.press_heal(&looting!(self, arena));
    }

    /// Клавиша экранов боя при закрытом меню. Отвечает, пригодилась ли.
    pub fn press_key(&mut self, key: story::StoryKey, is_repeat: bool, arena: &Arena, orders: &mut Vec<Order>) -> bool {
        self.story.press(key, is_repeat, &setting(&self.round, arena), orders)
    }

    /// Кнопка экрана боя.
    pub fn act(&mut self, action: story::Action, arena: &Arena, orders: &mut Vec<Order>) {
        self.story.act(action, &setting(&self.round, arena), orders);
    }

    /// Просит у сервера машину. Сажает, когда он ответит.
    pub fn ask_car(&mut self, number: u8, arena: &Arena, orders: &mut Vec<Order>) {
        if arena.is_ready {
            self.garage.ask(number, arena.time, orders);
        } else {
            orders.push(Order::Say("Нет связи с сервером"));
        }
    }

    /// Каждый кадр, пока игрок в игре. `dt` не больше десятой доли секунды.
    pub fn step(&mut self, arena: &mut Arena, dt: f64, orders: &mut Vec<Order>) -> BattleView {
        let mut view = BattleView { page: self.story.step(&setting(&self.round, arena), orders), ..BattleView::default() };
        if !arena.is_ready {
            if std::mem::take(&mut self.was_ready) {
                self.loot.pause(arena.gun);
            }
            return view;
        }
        self.was_ready = true;
        let place = [arena.player.x, arena.player.y];
        let flyers: Vec<Flyer> = std::iter::once(arena.pilot.into()).chain(arena.peers.iter().map(Flyer::from)).collect();
        view.air = self.air.step(arena.view, self.round.plane(arena.now).as_ref(), &flyers, dt);
        view.is_cold = zone::is_cold(&self.round, place, arena.now);
        self.garage.step(arena.time, arena.fleet, orders);
        view.advice = advise_car(&self.round, place, arena.now);
        let knows_leaving = arena.knows_scooter || arena.is_touch;
        let mut street = street(&self.round, arena);
        view.scooters = self.scooters.step(&mut street, dt, orders);
        (view.charge, view.offer) = (self.scooters.charge(), self.scooters.offer(&street, knows_leaving));
        let town = arena.town;
        let mut looting = looting!(self, arena);
        self.loot.step(&mut looting, town, dt, orders);
        view.healing = self.loot.view(&looting);
        view
    }
}
