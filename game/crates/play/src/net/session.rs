//! Игра вместе с другими целиком: что пришло от сервера, что видно в этом кадре и о чём рассказать.

use shared::js::{clamp, max, min};
use shared::random::Random;

use super::cabin::{Cabin, CabinOrder, Driver, OwnCar};
use super::city::{Author, CitySync, SharedCity};
use super::clock::Clock;
use super::fight::{Fight, FightEvent, FightScene};
use super::figures::{Figure, Figures, SLOTS};
use super::guest_cars::{CarLook, GuestCars, Yard, player_look};
use super::guests;
use super::link::{Connector, Link, LinkEvent};
use super::officers::Officers;
use super::peers::{Peer, Peers};
use super::pilot::{Pilot, PilotWatch, PlayerView};
use super::protocol::{ClientMessage, Force, Game, Harm, Mode, Motion, Reason, Rope, Seat, ServerMessage, Take, Taken, Wanted, Weapon};
use super::rams::{CarOwner, Rams};
use super::report::{ForceReport, OwnReport, ReportedOfficer};
use super::ropes::Ropes;
use super::roster::Roster;
use super::screen::{Connection, Status};
use super::secrecy::Secrecy;
use super::slides::{Scrape, Slides};
use super::track::Push;
use super::troupe::Actor;
use crate::health::PlayerBody;
use crate::people::{Target, Who};
use crate::police::chase::{Ear, SirenSound};
use crate::police::patrol::PoliceShot;
use crate::police::wanted::Crime;
use crate::shots::PersonId;
use crate::weapon::city::City;
use crate::weapon::crates::Cell;
use crate::weapon::far_shot::Listener;
use crate::weapon::gun::ShotReport;

const BATTLE_SLOTS: usize = 24;
const WHOLE: f64 = 100.0;
const PING_EVERY: f64 = 2000.0;
const QUICK_PINGS: u32 = 5;
const QUICK_PAUSE: f64 = 250.0;
const LONGEST_STEP: f64 = 0.1;

/// Игра вокруг сети в этом кадре.
pub struct NetScene<'a> {
    pub player: &'a mut PlayerBody,
    /// Где игрок в мире: в машине, под куполом или на ногах.
    pub view: PlayerView,
    /// Что в руках. Ничего, если сейчас из него не выстрелить.
    pub weapon: Weapon,
    pub health: f64,
    /// Сколько звёзд розыска.
    pub stars: u8,
    pub car: &'a mut dyn OwnCar,
    pub yard: &'a dyn Yard,
    /// Погода, вода и мост.
    pub town: &'a mut dyn SharedCity,
    /// Во что попадают пули.
    pub city: &'a mut dyn City,
    pub random: &'a mut dyn Random,
    /// Полиция, которая гонится за игроком: `Police::report`.
    pub force: &'a [ReportedOfficer],
    /// `Police::officer`.
    pub own_officer: &'a dyn Fn(PersonId) -> Option<u8>,
    /// Свои часы, мс.
    pub now: f64,
}

/// Что игре сделать после шага сети.
#[derive(Clone, Debug, PartialEq)]
pub enum NetEvent {
    /// Сообщение сервера для боя: `Battle::receive`.
    Message(ServerMessage),
    /// Ящик города открыт: `Loot::open_crate`. `wait` в миллисекундах.
    OpenCrate {
        cell: Cell,
        wait: f64,
        is_own: bool,
    },
    /// Следы пуль, награды, раны. Просьб отправить здесь уже нет.
    Fight(FightEvent),
    /// Крупная надпись посреди экрана.
    Say(&'static str),
    /// Чужая машина толкнула свою. `car`: 0 у игрока, иначе номер полицейской.
    Shove {
        car: u8,
        push: Push,
    },
    /// Чужой подкат рядом.
    Scrape(Scrape),
    /// Под этим телом растекается кровь.
    Bleed(Actor),
    Siren(SirenSound),
}

/// Связь с другими играми. Без сервера все вокруг просто не видны.
pub struct Net<C> {
    link: Link<C>,
    is_battle: bool,
    pub clock: Clock,
    pub peers: Peers,
    pub cabin: Cabin,
    pub figures: Figures,
    pub cars: GuestCars,
    pub officers: Officers,
    pub fight: Fight,
    pub roster: Roster,
    pub secrecy: Secrecy,
    pub status: Status,
    city: CitySync,
    ropes: Ropes,
    rams: Rams,
    slides: Slides,
    own: OwnReport,
    force: ForceReport,
    watch: PilotWatch,
    pilot: Option<Pilot>,
    around: Vec<Peer>,
    shown: Vec<Peer>,
    connection: Connection,
    pings: u32,
    pinged: f64,
    stars: u8,
    previous: f64,
}

impl NetScene<'_> {
    fn ear(&self) -> Ear {
        Ear { x: self.player.x, y: self.player.y, yaw: self.player.yaw }
    }
}

impl<C: Connector> Net<C> {
    /// Подключается. Звать, когда игрок вошёл в город.
    pub fn new(connector: C, address: String, nickname: String, game: Game, now: f64) -> Self {
        let is_battle = game == Game::Battle;
        Self {
            link: Link::new(connector, address, nickname.clone(), game, now),
            is_battle,
            clock: Clock::default(),
            peers: Peers::default(),
            cabin: Cabin::default(),
            figures: Figures::new(if is_battle { BATTLE_SLOTS } else { SLOTS }),
            cars: GuestCars::default(),
            officers: Officers::default(),
            fight: Fight::default(),
            roster: Roster::new(is_battle, nickname),
            secrecy: Secrecy::new(is_battle),
            status: Status::new(is_battle),
            city: CitySync::default(),
            ropes: Ropes::default(),
            rams: Rams::default(),
            slides: Slides::default(),
            own: OwnReport::default(),
            force: ForceReport::default(),
            watch: PilotWatch::default(),
            pilot: None,
            around: Vec::new(),
            shown: Vec::new(),
            connection: Connection::default(),
            pings: 0,
            pinged: f64::NEG_INFINITY,
            stars: 0,
            previous: now,
        }
    }

    pub fn is_ready(&self) -> bool {
        self.link.is_ready()
    }

    /// Время по часам сервера.
    pub fn time(&self, now: f64) -> f64 {
        self.clock.now(now)
    }

    pub fn connection(&self) -> Connection {
        Connection { is_ready: self.is_ready(), people: self.roster.people(), kills: self.fight.kills, ..self.connection }
    }

    fn fighting<R>(&mut self, scene: &mut NetScene, act: impl FnOnce(&mut Fight, &mut FightScene) -> R) -> R {
        let Ear { x, y, yaw } = scene.ear();
        let mut around = FightScene {
            city: &mut *scene.city,
            random: &mut *scene.random,
            listener: Listener { x, y, yaw, eye_height: scene.player.eye_height },
            peers: &mut self.peers,
            figures: &self.figures,
            cars: &self.cars,
            yard: scene.yard,
            crew: &self.cabin.crew,
            officers: &mut self.officers,
            own_force: scene.force,
            own_officer: scene.own_officer,
            now: scene.now,
        };
        act(&mut self.fight, &mut around)
    }

    /// Просьбы отправить выполняет сразу, остальное отдаёт игре.
    fn finish(&mut self, happened: Vec<FightEvent>, events: &mut Vec<NetEvent>) {
        for event in happened {
            if let FightEvent::Send(message) = event {
                self.link.send(&message);
            } else {
                events.push(NetEvent::Fight(event));
            }
        }
    }

    fn answer(&mut self, orders: Vec<CabinOrder>, events: &mut Vec<NetEvent>) {
        for order in orders {
            match order {
                CabinOrder::Say(text) => events.push(NetEvent::Say(text)),
                CabinOrder::Ask { driver, seat, model } => {
                    if let Ok(driver) = driver.try_into() {
                        self.link.send(&ClientMessage::Seat(Seat { driver, seat, model: model as u8 }));
                    }
                }
            }
        }
    }

    /// Просьбы о местах, которые игрок сделал клавишами.
    pub fn obey(&mut self, orders: Vec<CabinOrder>) -> Vec<NetEvent> {
        let mut events = Vec::new();
        self.answer(orders, &mut events);
        events
    }

    fn open_crate(&self, taken: &Taken, is_fresh: bool, now: f64) -> NetEvent {
        NetEvent::OpenCrate {
            cell: Cell { column: taken.column.into(), row: taken.row.into() },
            wait: taken.until - self.clock.now(now),
            is_own: is_fresh && Some(taken.by) == self.peers.own(),
        }
    }

    fn begin(&mut self, scene: &NetScene, time: f64, is_back: bool) {
        self.clock.start(time, scene.now);
        (self.connection.was_ready, self.connection.refused) = (true, None);
        (self.pings, self.pinged, self.stars) = (0, f64::NEG_INFINITY, 0);
        self.own.forget();
        if !is_back {
            self.fight.begin();
        }
        if if is_back { scene.health == 0.0 } else { scene.health < WHOLE } {
            self.harm(scene.health);
        }
    }

    fn receive(&mut self, message: ServerMessage, scene: &mut NetScene, events: &mut Vec<NetEvent>) {
        let now = scene.now;
        if let ServerMessage::Seats(seats) = &message {
            let mut orders = Vec::new();
            self.cabin.receive(seats, scene.player, scene.car, &mut orders);
            self.answer(orders, events);
            return;
        }
        self.secrecy.receive(&message, self.peers.own());
        self.ropes.receive(&message, now);
        self.roster.receive(&message);
        match &message {
            ServerMessage::Welcome(welcome) => {
                self.cabin.welcome(welcome.id.into(), scene.player, scene.car);
                self.begin(scene, welcome.time, welcome.back);
            }
            ServerMessage::Fired(fired) if !fired.quiet => self.secrecy.heard(fired.id, self.clock.now(now)),
            ServerMessage::Taken(taken) => events.push(self.open_crate(taken, true, now)),
            ServerMessage::Pong(pong) => self.clock.learn(pong.stamp, pong.time, now),
            ServerMessage::Refused(refused) => self.connection.refused = Some(refused.reason),
            ServerMessage::Police(patrol) => {
                for _ in 0..self.officers.receive(patrol, now) {
                    self.felled(events);
                }
            }
            ServerMessage::Rammed(rammed) if Some(rammed.target) == self.peers.own() => {
                events.extend(self.rams.receive(rammed, now).map(|(car, push)| NetEvent::Shove { car, push }));
            }
            ServerMessage::Left(left) => self.officers.forget(left.id),
            _ => {}
        }
        let happened = self.fighting(scene, |fight, around| fight.receive(&message, around));
        self.finish(happened, events);
        if let Some(news) = self.peers.receive(&message) {
            self.status.tell(news, now);
        }
        let time = self.clock.now(now);
        match &message {
            ServerMessage::Welcome(welcome) => {
                self.city.enter(welcome.city.first(), scene.town, time);
                events.extend(welcome.crates.iter().map(|taken| self.open_crate(taken, false, now)));
            }
            ServerMessage::City(told) => {
                let author = Author { is_own: Some(told.by) == self.peers.own(), name: self.peers.name(told.by) };
                if let Some(text) = self.city.receive(told, author, scene.town, time) {
                    self.status.tell(text, now);
                }
            }
            _ => {}
        }
        events.push(NetEvent::Message(message));
    }

    /// Упал полицейский другого игрока.
    fn felled(&mut self, events: &mut Vec<NetEvent>) {
        let kill = self.fight.felled();
        events.extend([NetEvent::Fight(kill), NetEvent::Fight(FightEvent::Accuse(Crime::Police))]);
    }

    fn drop_all(&mut self, scene: &mut NetScene) {
        self.cabin.drop_out(scene.player, scene.car);
        self.peers.clear();
        self.roster.clear();
        self.officers.clear();
        self.ropes.clear();
    }

    /// Уходит совсем: пассажир выходит, чужие машины пропадают с улиц.
    pub fn leave(&mut self, scene: &mut NetScene) {
        self.drop_all(scene);
        scene.yard.lend(&mut |standing| {
            self.cars.show(standing, &[]);
            self.officers.cars.show(standing, &[]);
        });
    }

    fn tell(&mut self, scene: &NetScene) {
        let now = scene.now;
        let time = self.clock.now(now);
        let pause = if self.pings < QUICK_PINGS { QUICK_PAUSE } else { PING_EVERY };
        if now - self.pinged >= pause {
            (self.pinged, self.pings) = (now, self.pings + 1);
            self.link.ping(now);
        }
        if !self.cabin.crew.is_riding()
            && let Some(motion) = self.own.report(&scene.view.movement(scene.weapon), now, time)
        {
            self.link.send(&ClientMessage::Move(Motion::from(&motion)));
        }
        if scene.stars != self.stars {
            self.stars = scene.stars;
            self.link.send(&ClientMessage::Wanted(Wanted { stars: scene.stars }));
        }
        for ram in self.rams.take() {
            self.link.send(&ClientMessage::Ram(ram));
        }
        if self.peers.online() > 0
            && let Some(officers) = self.force.report(scene.force, now, time)
        {
            self.link.send(&ClientMessage::Police(Force { officers }));
        }
        if !self.is_battle
            && let Some(change) = self.city.step(scene.town, now, time)
        {
            self.link.send(&ClientMessage::Change(change));
        }
    }

    fn show(&mut self, scene: &mut NetScene, dt: f64, events: &mut Vec<NetEvent>) {
        let time = self.clock.now(scene.now);
        let pilot = self.watch.step(&scene.view, self.peers.own(), dt);
        self.around = self.peers.step(time, dt);
        self.shown = self.around.iter().filter(|peer| self.cabin.is_visible(peer)).cloned().collect();
        let in_cars = || self.shown.iter().filter(|peer| peer.place.mode == Mode::Car);

        let drivers: Vec<Driver> = in_cars().map(|peer| Driver::new(peer.id, &peer.place)).collect();
        let mut orders = Vec::new();
        self.cabin.step(&drivers, scene.player, scene.car, scene.now, &mut orders);

        let has_figure = |peer: &&Peer| !matches!(peer.place.mode, Mode::Car | Mode::Jet);
        let own = if pilot.place.mode.is_in_air() && pilot.place.mode != Mode::Jet { Figure::of_pilot(&pilot) } else { None };
        let figures: Vec<Figure> = self.shown.iter().filter(has_figure).map(Figure::from).chain(own).collect();
        let ground = |x: f64, y: f64, below: f64| scene.city.ground(x, y, Some(below));
        let fallen = self.figures.show(&figures, self.peers.online() > 0, [scene.player.x, scene.player.y], ground);
        let fallen: Vec<Actor> = figures.iter().filter(|figure| fallen.contains(&figure.id)).map(Figure::actor).collect();

        let owner = |peer: &Peer| CarOwner { target: peer.id, officer: 0 };
        let look = |peer: &Peer| -> CarLook { player_look(peer.id, &self.cabin.crew) };
        let guests: Vec<_> = in_cars().map(|peer| (owner(peer), peer.place, look(peer))).collect();
        scene.yard.lend(&mut |standing| self.cars.show(standing, &guests));

        let Ear { x, y, yaw } = scene.ear();
        events.extend(self.slides.step(&self.shown, [x, y], yaw).into_iter().map(NetEvent::Scrape));
        let officers = self.officers.step(scene.yard, &*scene.city, scene.ear(), [scene.now, time], dt);
        events.extend(fallen.into_iter().chain(officers.fallen).map(NetEvent::Bleed));
        events.extend(officers.siren.map(NetEvent::Siren));
        self.pilot = Some(pilot);
        self.answer(orders, events);
    }

    /// Только принять. Так спрятанная игра не копит новости: кадров у неё нет, а сервер шлёт дальше.
    pub fn listen(&mut self, scene: &mut NetScene) -> Vec<NetEvent> {
        let mut events = Vec::new();
        for event in self.link.step(scene.now) {
            match event {
                LinkEvent::Message(message) => self.receive(message, scene, &mut events),
                LinkEvent::Closed => self.drop_all(scene),
            }
        }
        events
    }

    /// Один кадр: принять, рассказать о себе, расставить остальных.
    pub fn step(&mut self, scene: &mut NetScene) -> Vec<NetEvent> {
        let dt = min(LONGEST_STEP, max(0.0, scene.now - self.previous) / 1000.0);
        self.previous = scene.now;
        let mut events = self.listen(scene);
        if self.is_ready() {
            self.tell(scene);
        }
        self.show(scene, dt, &mut events);
        self.fight.screen.step(dt);
        events
    }

    /// Игрок выстрелил.
    pub fn shot(&mut self, report: &ShotReport, scene: &mut NetScene) -> Vec<NetEvent> {
        let happened = self.fighting(scene, |fight, around| fight.shot(report, around));
        let mut events = Vec::new();
        self.finish(happened, &mut events);
        events
    }

    /// Выстрелил полицейский, который гонится за игроком.
    pub fn officer_shot(&mut self, shot: &PoliceShot, scene: &mut NetScene) {
        if self.peers.online() > 0 {
            let event = self.fighting(scene, |fight, around| fight.officer_shot(shot, around));
            self.finish(vec![event], &mut Vec::new());
        }
    }

    /// Разорвался снаряд своего истребителя.
    pub fn blast(&mut self, rays: Vec<super::protocol::Ray>, is_quiet: bool) {
        let event = self.fight.blast(rays, is_quiet);
        self.finish(vec![event], &mut Vec::new());
    }

    /// Игра сама ранила игрока: осталось столько здоровья.
    pub fn harm(&mut self, left: f64) {
        self.link.send(&ClientMessage::Harm(Harm { left: clamp(left.ceil(), 0.0, WHOLE) as u8 }));
    }

    /// Просит сервер отдать ящик. Без связи отвечает `false`.
    pub fn take_crate(&mut self, cell: Cell) -> bool {
        let (Ok(column), Ok(row)) = (cell.column.try_into(), cell.row.try_into()) else { return false };
        self.link.send(&ClientMessage::Take(Take { column, row }))
    }

    /// За что зацепился крюк, в осях сцены. Ничего: трос отпущен.
    pub fn rope(&mut self, anchor: Option<shared::math::Vec3>) {
        let held = anchor.is_some();
        let at = anchor.unwrap_or_default();
        self.link.send(&ClientMessage::Rope(Rope { held, x: at.x as f32, y: -at.z as f32, height: at.y as f32 }));
    }

    /// Отправляет сообщение боя: `Order::Send`.
    pub fn send(&mut self, message: &ClientMessage) -> bool {
        self.link.send(message)
    }

    /// Уходит из этого боя и сразу просится в следующий.
    pub fn again(&mut self, now: f64) {
        self.link.again(now);
    }

    /// Об этом ударе уже рассказала вторая игра.
    pub fn is_settled(&self, car: u8, other: CarOwner, now: f64) -> bool {
        self.rams.is_settled(car, other, now)
    }

    /// Своя машина толкнула чужую. `car`: 0 у игрока, иначе номер полицейской.
    pub fn struck(&mut self, car: u8, other: CarOwner, push: Push, now: f64) {
        self.rams.struck(car, other, push, now);
        if other.officer == 0 {
            self.peers.nudge(other.target, push);
        } else {
            self.officers.nudge(other, push);
        }
    }

    /// Игрок сдвинулся уже после `step`: фигура под куполом летит там, куда смотрит камера.
    pub fn catch_up(&mut self, view: &PlayerView) {
        if let Some(pilot) = self.pilot.as_mut().filter(|pilot| pilot.place.mode.is_in_air()) {
            pilot.catch_up(view);
            if let Some(figure) = Figure::of_pilot(pilot) {
                self.figures.move_one(&figure);
            }
        }
    }

    /// Все чужие, в кого можно попасть.
    pub fn targets(&self) -> Vec<Target> {
        let own = u32::from(self.peers.own().unwrap_or_default());
        let figures = self.figures.targets().into_iter().filter(|target| !matches!(target.who, Who::Player(guest) if guest.id == own));
        let planes = self.around.iter().filter_map(guests::plane);
        figures.chain(self.cars.occupants(&self.cabin.crew)).chain(self.officers.targets()).chain(planes).collect()
    }

    /// Все, кто рядом, в этом кадре, даже те, кто ещё в самолёте.
    pub fn around(&self) -> &[Peer] {
        &self.around
    }

    /// Те, кого рисуют: без пассажиров и без сидящих в самолёте. Над ними имена, пока `Secrecy::is_open`.
    pub fn shown(&self) -> &[Peer] {
        &self.shown
    }

    /// Сам игрок в том же виде, что и остальные.
    pub fn pilot(&self) -> Option<&Pilot> {
        self.pilot.as_ref()
    }

    /// Тросы остальных в этом кадре.
    pub fn ropes(&self, now: f64) -> Vec<[shared::math::Vec3; 2]> {
        self.ropes.lines(&self.around, now)
    }

    pub fn refused(&self) -> Option<Reason> {
        self.connection.refused
    }
}
