//! Сеть целиком: от сообщений сервера до кадра, на ненастоящем соединении.

use play::health::PlayerBody;
use play::net::Movement;
use play::net::city::SharedCity;
use play::net::fight::FightEvent;
use play::net::pilot::{CarPlace, Glider, PlayerView};
use play::net::protocol::*;
use play::net::rams::CarOwner;
use play::net::report::ReportedOfficer;
use play::net::session::{Net, NetEvent, NetScene};
use play::net::track::Push;
use play::weapon::crates::Cell;
use shared::math::Vec3;
use shared::motion::{PlayerMode, Stance as OwnStance};
use shared::random::SeededRandom;
use std::cell::RefCell;
use world::physics::standing::StandingCars;

use crate::connection::Sockets;
use crate::seats::Car;
use crate::support::{person, snapshot, welcome};
use crate::town::Town;

struct Sky(Scene);

impl SharedCity for Sky {
    fn scene(&self) -> Scene {
        self.0.clone()
    }

    fn salute_left(&self) -> f64 {
        0.0
    }

    fn set_flood(&mut self, is_flooded: bool) {
        self.0.flooded = is_flooded;
    }

    fn finish_flood(&mut self) {}

    fn set_daytime(&mut self, daytime: Daytime) {
        self.0.daytime = daytime;
    }

    fn set_weather(&mut self, weather: Weather) {
        self.0.weather = weather;
    }

    fn raise_bridge(&mut self, is_raised: bool) {
        self.0.raised = is_raised;
    }

    fn play_salute(&mut self, _: f64) {}
}

struct Stand {
    net: Net<Sockets>,
    sockets: Sockets,
    player: PlayerBody,
    view: PlayerView,
    health: f64,
    stars: u8,
    car: Car,
    standing: RefCell<StandingCars>,
    sky: Sky,
    town: Town,
    random: SeededRandom,
    force: Vec<ReportedOfficer>,
    now: f64,
}

impl Stand {
    fn new(game: Game) -> Self {
        let sockets = Sockets::default();
        let car = CarPlace { x: 0.0, y: 0.0, height: 0.0, yaw: 0.0 };
        let view = PlayerView {
            mode: PlayerMode::Walk,
            stance: OwnStance::Stand,
            x: 1.0,
            y: 2.0,
            eye_height: 1.72,
            yaw: 0.0,
            pitch: 0.0,
            is_jet: false,
            car,
            glider: None,
        };
        Self {
            net: Net::new(sockets.clone(), "ws://server".to_owned(), "Я".to_owned(), game, 0.0),
            sockets,
            player: PlayerBody::default(),
            view,
            health: 100.0,
            stars: 0,
            car: Car::new(false),
            standing: RefCell::default(),
            sky: Sky(Scene { daytime: Daytime::Day, weather: Weather::Clear, flooded: false, raised: false }),
            town: Town::default(),
            random: SeededRandom::new(1),
            force: Vec::new(),
            now: 0.0,
        }
    }

    /// Игрок 1 в городе, рядом Аня под номером 2.
    fn entered() -> Self {
        let mut stand = Self::new(Game::City);
        stand.hear(&welcome(1, vec![person(2, "Аня")]));
        stand.step(16.0);
        stand
    }

    fn hear(&self, message: &ServerMessage) {
        self.sockets.say(message);
    }

    fn step(&mut self, time: f64) -> Vec<NetEvent> {
        self.now += time;
        let mut scene = NetScene {
            player: &mut self.player,
            view: self.view,
            weapon: Weapon::Empty,
            health: self.health,
            stars: self.stars,
            car: &mut self.car,
            yard: &self.standing,
            town: &mut self.sky,
            city: &mut self.town,
            random: &mut self.random,
            force: &self.force,
            own_officer: &|_| None,
            now: self.now,
        };
        self.net.step(&mut scene)
    }

    /// Забирает всё, что ушло на сервер.
    fn sent(&self) -> Vec<ClientMessage> {
        std::mem::take(&mut self.sockets.last().borrow_mut().sent)
    }
}

fn walking(x: f64, y: f64) -> Movement {
    Movement { x, y, ..Movement::STILL }
}

#[test]
fn step_before_welcome_sends_only_greeting() {
    // Arrange
    let mut stand = Stand::new(Game::City);

    // Act
    for _ in 0..10 {
        stand.step(100.0);
    }

    // Assert
    assert!(matches!(&stand.sent()[..], [ClientMessage::Hello(hello)] if hello.name == "Я"));
    assert!(!stand.net.is_ready() && stand.net.targets().is_empty());
}

#[test]
fn step_after_welcome_tells_place_and_pings_five_times_quickly() {
    // Arrange
    let mut stand = Stand::entered();
    let first = stand.sent();

    // Act
    for _ in 0..200 {
        stand.step(16.0);
    }

    // Assert
    let moves =
        first.iter().filter_map(|message| if let ClientMessage::Move(motion) = message { Some((motion.x, motion.y)) } else { None });
    assert_eq!(moves.collect::<Vec<_>>(), [(1.0, 2.0)]);
    let pings = |sent: &[ClientMessage]| sent.iter().filter(|message| matches!(message, ClientMessage::Ping(_))).count();
    assert_eq!((pings(&first), pings(&stand.sent())), (1, 5));
}

#[test]
fn step_neighbor_walks_nearby_is_drawn_named_and_can_be_shot() {
    // Arrange
    let mut stand = Stand::entered();

    // Act
    stand.hear(&snapshot(0.0, &[(2, 100, 0, walking(5.0, 6.0))]));
    stand.step(16.0);

    // Assert
    let targets: Vec<_> = stand.net.targets().iter().map(|guest| (guest.body.x, guest.body.z)).collect();
    assert_eq!(targets, [(5.0, -6.0)]);
    assert_eq!(stand.net.shown().iter().map(|peer| peer.name.as_str()).collect::<Vec<_>>(), ["Аня"]);
    assert!(stand.net.figures.muzzle(2).is_some());
}

#[test]
fn step_neighbor_drives_stands_among_cars_and_his_ram_shoves_own_car() {
    // Arrange
    let mut stand = Stand::entered();
    stand.hear(&snapshot(0.0, &[(2, 100, 0, Movement { mode: Mode::Car, ..walking(5.0, 6.0) })]));
    stand.step(16.0);
    let rammed = Rammed { by: 2, target: 1, car: 0, officer: 0, x: 3.0, y: 0.0, spin: 0.5 };

    // Act
    stand.hear(&ServerMessage::Rammed(rammed));
    let events = stand.step(16.0);

    // Assert
    assert_eq!(stand.standing.borrow().iter().filter(|(_, car)| car.is_foreign).count(), 1);
    assert!(events.contains(&NetEvent::Shove { car: 0, push: Push { x: 3.0, y: 0.0, spin: 0.5 } }));
    assert!(stand.net.is_settled(0, CarOwner { target: 2, officer: 0 }, stand.now));
}

#[test]
fn struck_own_car_hits_neighbor_tells_server_once() {
    // Arrange
    let mut stand = Stand::entered();
    stand.sent();
    let other = CarOwner { target: 2, officer: 0 };

    // Act
    for _ in 0..2 {
        stand.net.struck(0, other, Push { x: 1.0, y: 0.0, spin: 0.0 }, stand.now);
    }
    stand.step(16.0);
    stand.step(16.0);

    // Assert
    let rams: Vec<_> = stand.sent().into_iter().filter(|message| matches!(message, ClientMessage::Ram(_))).collect();
    assert_eq!(rams, [ClientMessage::Ram(Ram { car: 0, target: 2, officer: 0, x: 2.0, y: 0.0, spin: 0.0 })]);
}

#[test]
fn step_stars_and_police_are_told_when_someone_listens() {
    // Arrange
    let mut stand = Stand::entered();
    stand.sent();
    stand.stars = 2;
    stand.force = vec![ReportedOfficer { number: 3, health: 100, place: walking(7.0, 7.0) }];

    // Act
    for _ in 0..3 {
        stand.step(16.0);
    }

    // Assert
    let sent = stand.sent();
    assert_eq!(sent.iter().filter(|message| **message == ClientMessage::Wanted(Wanted { stars: 2 })).count(), 1);
    assert_eq!(sent.iter().filter(|message| matches!(message, ClientMessage::Police(force) if force.officers.len() == 1)).count(), 1);
}

#[test]
fn welcome_wounded_player_reminds_health_and_new_one_does_not() {
    for (health, is_back, expected) in [(40.2, false, Some(41)), (40.2, true, None), (0.0, true, Some(0)), (100.0, false, None)] {
        // Arrange
        let mut stand = Stand::new(Game::City);
        stand.health = health;
        let ServerMessage::Welcome(hello) = welcome(1, Vec::new()) else { panic!("не то сообщение") };

        // Act
        stand.hear(&ServerMessage::Welcome(Welcome { back: is_back, ..hello }));
        stand.step(16.0);

        // Assert
        let told = stand.sent().iter().find_map(|message| if let ClientMessage::Harm(harm) = message { Some(harm.left) } else { None });
        assert_eq!(told, expected, "здоровье {health}, вернулся: {is_back}");
    }
}

#[test]
fn taken_crate_by_self_is_own_and_known_at_entry_is_not() {
    // Arrange
    let mut stand = Stand::new(Game::City);
    let ServerMessage::Welcome(hello) = welcome(1, Vec::new()) else { panic!("не то сообщение") };
    let taken = |column, by| Taken { column, row: 4, by, until: 5000.0 };

    // Act
    stand.hear(&ServerMessage::Welcome(Welcome { crates: vec![taken(3, 1)], ..hello }));
    stand.hear(&ServerMessage::Taken(taken(5, 1)));
    let events = stand.step(0.0);

    // Assert
    let opened: Vec<_> = events
        .iter()
        .filter_map(|event| if let NetEvent::OpenCrate { cell, wait, is_own } = event { Some((*cell, *wait, *is_own)) } else { None })
        .collect();
    assert_eq!(opened, [(Cell { column: 3, row: 4 }, 5000.0, false), (Cell { column: 5, row: 4 }, 5000.0, true)]);
}

#[test]
fn closed_link_removes_everyone_and_asks_nothing_from_server() {
    // Arrange
    let mut stand = Stand::entered();
    stand.hear(&snapshot(0.0, &[(2, 100, 0, walking(5.0, 6.0))]));
    stand.step(16.0);

    // Act
    stand.sockets.lose();
    stand.step(16.0);

    // Assert
    assert!(stand.net.targets().is_empty() && stand.net.shown().is_empty() && !stand.net.is_ready());
    assert!(!stand.net.take_crate(Cell { column: 1, row: 1 }));
    assert!(stand.net.connection().was_ready);
}

#[test]
fn died_neighbor_by_own_hand_is_kill_and_passes_message_on() {
    // Arrange
    let mut stand = Stand::entered();
    let died = ServerMessage::Died(Died { id: 2, by: 1, weapon: Weapon::Rifle });

    // Act
    stand.hear(&died);
    let events = stand.step(16.0);

    // Assert
    assert!(events.iter().any(|event| matches!(event, NetEvent::Fight(FightEvent::Kill(kill)) if kill.name == "Аня")));
    assert!(events.contains(&NetEvent::Message(died)));
    assert_eq!(stand.net.connection().kills, 1);
}

#[test]
fn rope_anchor_and_release_reach_server_in_city_axes() {
    // Arrange
    let mut stand = Stand::entered();
    stand.sent();

    // Act
    stand.net.rope(Some(Vec3::new(1.0, 2.0, -3.0)));
    stand.net.rope(None);

    // Assert
    let rope = |held, x, y, height| ClientMessage::Rope(Rope { held, x, y, height });
    assert_eq!(stand.sent(), [rope(true, 1.0, 3.0, 2.0), rope(false, 0.0, 0.0, 0.0)]);
}

#[test]
fn catch_up_gliding_player_moves_own_figure_which_is_no_target() {
    // Arrange
    let mut stand = Stand::entered();
    let glider = Glider { is_open: true, canopy: 1.0, bank: 0.0, sink: 5.0, speed: 10.0 };
    stand.view = PlayerView { mode: PlayerMode::Glide, eye_height: 101.72, glider: Some(glider), ..stand.view };
    stand.step(16.0);

    // Act
    stand.view.x = 9.0;
    stand.net.catch_up(&stand.view);

    // Assert
    let stage = &stand.net.figures.troupe.stage;
    let figure = &stage.people()[1].figure;
    let [x, _] = stage.world(figure.x, figure.z);
    assert!((x - 9.0).abs() < 1e-9 && (figure.y - 100.0).abs() < 1e-9, "{x} {}", figure.y);
}
