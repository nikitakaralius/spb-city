//! Самокаты боя: общие, как машины, но под игроком это те же ноги. Стрельба, ящики и лечение на них работают.

mod layer;
pub mod ride;
mod screen;
mod sharing;

use std::collections::HashMap;

pub use layer::{ScooterLayers, scooter_mesh};
pub use screen::{Charge, Offer, draw_map};
use shared::js::{clamp, cos, hypot, max, sin};
use shared::motion::{PlayerMode, Stance, heading_of};
pub use sharing::{FreeScooter, OwnScooter, Rider, Scooters};
use sound::engines::{Mix, hear_scooter};

use super::BattleTown;
use super::orders::{Order, Spot, distance};
use super::round::BattleRound;
use crate::health::feet::Feet;
use crate::health::{PlayerBody, Scene};
use crate::net::peers::Peer;
use crate::net::pilot::EYES;
use crate::net::protocol::{Mode, Phase, ServerMessage};

/// Заряд полного самоката в метрах. С меньшим, чем `SPENT`, он не заводится.
pub const FULL: f64 = 600.0;
pub const SPENT: f64 = 10.0;
const REACH: f64 = 2.6;
const STEP_UP: f64 = 2.0;
const SEEN: f64 = 350.0;
const GLOW_REACH: f64 = 70.0;
const MOST_ON_MAP: usize = 3;
const LEFT_ASIDE: f64 = 0.6;
/// Свой самокат выше и чуть впереди: иначе от первого лица не видно руля.
const TALL: f64 = 1.34;
const AHEAD: f64 = 0.5;

/// Самокат на улице. `tall` и `ahead` вытягивают и сдвигают свой.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShownScooter {
    pub number: u8,
    /// Место в осях города и высота.
    pub place: [f64; 3],
    pub yaw: f64,
    pub lean: f64,
    pub tall: f64,
    pub ahead: f64,
}

impl ShownScooter {
    const fn new(number: u8, place: [f64; 3], yaw: f64) -> Self {
        Self { number, place, yaw, lean: 0.0, tall: 1.0, ahead: 0.0 }
    }
}

/// Ноги игрока вместе с местом, где он оставит самокат.
struct Legs<'a> {
    feet: &'a mut Feet,
    player: &'a PlayerBody,
    scene: &'a Scene,
    place: Spot,
}

impl Rider for Legs<'_> {
    fn mount(&mut self) -> bool {
        self.feet.mount(self.player, self.scene, self.player.yaw)
    }

    fn dismount(&mut self) {
        self.feet.dismount();
    }

    fn is_riding(&self) -> bool {
        self.feet.stance() == Stance::Ride
    }

    fn place(&self) -> Spot {
        self.place
    }
}

/// Всё, на что самокаты смотрят за один вызов.
pub struct Street<'a> {
    pub player: &'a PlayerBody,
    pub scene: &'a Scene,
    pub feet: &'a mut Feet,
    pub town: &'a dyn BattleTown,
    pub round: &'a BattleRound,
    /// Соседи рядом.
    pub peers: &'a [Peer],
    /// Есть ли связь с сервером.
    pub is_ready: bool,
    /// Рядом машина, в которую игрок сядет той же клавишей.
    pub can_board_car: bool,
    /// Часы игры, мс.
    pub now: f64,
}

/// Что слышно от самокатов.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScooterSound {
    pub own: Option<Mix>,
    pub other: Option<Mix>,
}

/// Самокаты боя целиком.
#[derive(Clone, Debug, Default)]
pub struct ScooterRental {
    pub scooters: Scooters,
    /// Куда смотрит руль у чужих.
    headings: HashMap<u8, f64>,
    spot: Spot,
    before: [f64; 2],
}

impl ScooterRental {
    /// Рядом с тем местом, где сошёл, а не под ногами, если там не стена и не вода.
    fn aside(&self, town: &dyn BattleTown) -> Spot {
        let Spot { x, y, height, yaw } = self.spot;
        let [x, y] = [x + cos(yaw) * LEFT_ASIDE, y - sin(yaw) * LEFT_ASIDE];
        if town.is_inside_building(x, y) || town.has_water(x, y) { self.spot } else { Spot { x, y, height, yaw } }
    }

    fn legs<'a>(&self, street: &'a mut Street<'_>) -> Legs<'a> {
        Legs { place: self.aside(street.town), feet: street.feet, player: street.player, scene: street.scene }
    }

    fn nearest(&self, street: &Street) -> Option<FreeScooter> {
        let &Street { player, round, .. } = street;
        let is_open = round.result().is_none() && matches!(round.phase(), Some(Phase::Flight | Phase::Fight));
        if !street.is_ready || !Feet::is_able(player, street.scene) || player.mode != PlayerMode::Walk || !is_open {
            return None;
        }
        let away = |one: &FreeScooter| distance([one.place.x, one.place.y], player);
        let is_close = |one: &FreeScooter| away(one) < REACH && (one.place.height - player.ground).abs() < STEP_UP;
        self.scooters.free().filter(is_close).min_by(|a, b| {
            let is_spent = |one: &FreeScooter| one.charge <= SPENT;
            is_spent(a).cmp(&is_spent(b)).then(away(a).total_cmp(&away(b)))
        })
    }

    fn mark_spot(&mut self, street: &Street) {
        let player = street.player;
        let Some(ride) = street.feet.ride() else { return };
        if !player.is_in_air && !street.town.has_water(player.x, player.y) {
            self.spot = Spot { x: player.x, y: player.y, height: player.ground, yaw: ride.heading };
        }
    }

    /// Клавиша F или кнопка: встаёт или сходит. Отвечает, было ли что делать.
    pub fn press(&mut self, street: &mut Street, orders: &mut Vec<Order>) -> bool {
        if self.scooters.own().is_some() {
            self.mark_spot(street);
            self.leave(street, orders);
            orders.push(Order::LearnScooter);
            return true;
        }
        let Some(scooter) = self.nearest(street).filter(|scooter| scooter.charge > SPENT) else { return false };
        let player = street.player;
        self.spot = Spot { x: player.x, y: player.y, height: player.ground, yaw: player.yaw };
        self.before = [player.x, player.y];
        let now = street.now;
        let mut legs = self.legs(street);
        self.scooters.mount(scooter.number, &mut legs, now, orders)
    }

    /// Сходит там, где едет. Об этом просят и ноги: `FeetEvent::LeaveScooter`.
    pub fn leave(&mut self, street: &mut Street, orders: &mut Vec<Order>) {
        let mut legs = self.legs(street);
        self.scooters.leave(&mut legs, orders);
    }

    pub fn receive(&mut self, message: &ServerMessage, street: &mut Street, orders: &mut Vec<Order>) {
        let mut legs = self.legs(street);
        self.scooters.receive(message, &mut legs, orders);
    }

    pub fn step(&mut self, street: &mut Street, dt: f64, orders: &mut Vec<Order>) -> ScooterSound {
        let way = distance(self.before, street.player);
        self.before = [street.player.x, street.player.y];
        self.mark_spot(street);
        let now = street.now;
        let mut legs = self.legs(street);
        self.scooters.step(way, &mut legs, now, orders);
        self.hear(street, if dt > 0.0 { way / dt } else { 0.0 })
    }

    /// Чужие самокаты едут под своими игроками, руль смотрит по ходу. Вместе со скоростью.
    fn under_others(&mut self, peers: &[Peer]) -> Vec<(ShownScooter, f64)> {
        let shown = self.scooters.taken().filter_map(|(number, rider)| {
            let peer = peers.iter().find(|peer| peer.id == rider && peer.place.mode == Mode::Walk && peer.is_alive())?;
            let place = &peer.place;
            let speed = hypot(&[place.vx, place.vy]);
            if speed > 1.0 || !self.headings.contains_key(&number) {
                self.headings.insert(number, heading_of(place.mode.into(), [place.vx, place.vy], place.yaw));
            }
            Some((ShownScooter::new(number, [place.x, place.y, place.height], self.headings[&number]), speed))
        });
        shown.collect()
    }

    fn hear(&mut self, street: &Street, speed: f64) -> ScooterSound {
        let player = street.player;
        let away = |one: &ShownScooter| distance([one.place[0], one.place[1]], player);
        let others = self.under_others(street.peers);
        let other = others.iter().min_by(|(a, _), (b, _)| away(a).total_cmp(&away(b))).map(|(one, speed)| {
            let right = (one.place[0] - player.x) * cos(player.yaw) - (one.place[1] - player.y) * sin(player.yaw);
            hear_scooter(*speed, away(one), clamp(right / max(3.0, away(one)), -0.8, 0.8))
        });
        ScooterSound { own: self.scooters.own().map(|_| hear_scooter(speed, 0.0, 0.0)), other }
    }

    pub fn charge(&self) -> Option<Charge> {
        self.scooters.own().map(|own| Charge::new(own.charge / FULL))
    }

    /// Что предложить. `knows_leaving`: игрок уже сходил сам или играет пальцем, подсказка не нужна.
    pub fn offer(&self, street: &Street, knows_leaving: bool) -> Option<Offer> {
        if street.can_board_car {
            return None;
        }
        if self.scooters.own().is_some() {
            return (!knows_leaving).then_some(Offer::Leave);
        }
        let scooter = self.nearest(street)?;
        Some(if scooter.charge > SPENT { Offer::Mount { charge: scooter.charge / FULL } } else { Offer::Empty })
    }

    pub fn draw(&mut self, scene: &mut render::scene::Scene, layers: &mut ScooterLayers, street: &Street) {
        let player = street.player;
        let away = |one: &ShownScooter| distance([one.place[0], one.place[1]], player);
        let own = self.scooters.own().zip(street.feet.ride()).map(|(own, ride)| ShownScooter {
            lean: ride.lean,
            tall: TALL,
            ahead: AHEAD,
            ..ShownScooter::new(own.number, [player.x, player.y, player.eye_height - EYES], ride.heading)
        });
        let standing: Vec<(ShownScooter, bool)> = self
            .scooters
            .free()
            .map(|one| {
                let Spot { x, y, height, yaw } = one.place;
                (ShownScooter::new(one.number, [x, y, height], yaw), one.charge > SPENT)
            })
            .filter(|(one, _)| away(one) < SEEN)
            .map(|(mut one, is_charged)| {
                let [x, y, height] = one.place;
                one.place[2] = street.town.ground(x, y, Some(height + 1.5)).unwrap_or(height);
                (one, is_charged)
            })
            .collect();
        let has_glow = self.scooters.own().is_none() && player.mode == PlayerMode::Walk;
        let is_lit = |(one, is_charged): &&(ShownScooter, bool)| has_glow && *is_charged && away(one) < GLOW_REACH;
        let lit: Vec<[f64; 3]> = standing.iter().filter(is_lit).map(|(one, _)| one.place).collect();
        let others = self.under_others(street.peers).into_iter().map(|(one, _)| one);
        let shown: Vec<ShownScooter> = own.into_iter().chain(others).chain(standing.iter().map(|(one, _)| *one)).collect();
        layers.show(scene, &shown, &lit);
    }

    /// Ближайшие заряженные самокаты для миникарты.
    pub fn on_map(&self, player: &PlayerBody, scale: f64, edge: f64) -> Vec<[f64; 2]> {
        if self.scooters.own().is_some() || player.mode != PlayerMode::Walk {
            return Vec::new();
        }
        let away = |place: &[f64; 2]| distance(*place, player);
        let charged = self.scooters.free().filter(|one| one.charge > SPENT).map(|one| [one.place.x, one.place.y]);
        let mut close: Vec<[f64; 2]> = charged.filter(|place| away(place) * scale < edge).collect();
        close.sort_by(|a, b| away(a).total_cmp(&away(b)));
        close.truncate(MOST_ON_MAP);
        close
    }
}
