use play::battle::Order;
use play::battle::garage::{Fleet, Garage, SharedCar, advise_car};
use play::battle::orders::Spot;
use play::battle::round::BattleRound;
use play::car::Advice;
use play::net::protocol::{Cars, ClientMessage, Died, Parked, Phase, PlayerId, Round, ServerMessage, Weapon, Zone};
use play::net::wire::Angle;

use crate::support::{placed, ring, round_at, welcome};

const OWN: PlayerId = 7;
const OTHER: PlayerId = 9;
const PLACE: Spot = Spot { x: 1.0, y: 2.0, height: 0.25, yaw: 0.0 };
const LEFT: Spot = Spot { x: 50.0, y: 60.0, height: 0.5, yaw: 1.0 };

/// Машины, в которые игрок садится мгновенно.
struct Street {
    driven: Option<u8>,
    is_beside: bool,
    shown: Vec<SharedCar>,
}

impl Fleet for Street {
    fn is_driving(&self) -> bool {
        self.driven.is_some()
    }

    fn get_out(&mut self) {
        self.driven = None;
    }

    fn driven(&self) -> Option<u8> {
        self.driven
    }

    fn set(&mut self, cars: &[SharedCar]) {
        self.shown = cars.to_vec();
    }

    fn is_beside(&self, _: u8) -> bool {
        self.is_beside
    }

    fn board(&mut self, number: u8) -> bool {
        self.driven = Some(number);
        true
    }

    fn place_of(&mut self, _: u8) -> Option<Spot> {
        Some(LEFT)
    }

    fn hand_over(&mut self, number: u8) {
        self.driven = Some(number);
    }
}

fn car_at(number: u8, driver: PlayerId, place: Spot) -> Parked {
    let Spot { x, y, height, yaw } = place;
    Parked { number, x: x as f32, y: y as f32, height: height as f32, yaw: Angle(yaw), driver }
}

fn car(number: u8, driver: PlayerId) -> Parked {
    car_at(number, driver, PLACE)
}

struct Stand {
    garage: Garage,
    street: Street,
    orders: Vec<Order>,
}

impl Stand {
    fn new() -> Self {
        let street = Street { driven: None, is_beside: true, shown: Vec::new() };
        let mut stand = Self { garage: Garage::default(), street, orders: Vec::new() };
        stand.hear(&welcome(OWN, false));
        stand.tell(vec![car(1, 0), car(2, 0), car(3, OTHER)]);
        stand
    }

    fn hear(&mut self, message: &ServerMessage) {
        self.garage.receive(message, &mut self.street, &mut self.orders);
    }

    fn tell(&mut self, cars: Vec<Parked>) {
        self.hear(&ServerMessage::Cars(Cars { cars }));
    }

    fn ask(&mut self, number: u8) {
        self.garage.ask(number, 0.0, &mut self.orders);
    }

    fn step(&mut self, now: f64) {
        self.garage.step(now, &mut self.street, &mut self.orders);
    }

    fn sit_in(&mut self, number: u8) {
        self.ask(number);
        self.tell(vec![car(number, OWN)]);
    }

    fn free(&self) -> Vec<u8> {
        self.street.shown.iter().filter(|car| car.driver.is_none()).map(|car| car.number).collect()
    }

    fn said(&self) -> usize {
        self.orders.iter().filter(|order| matches!(order, Order::Say(_))).count()
    }

    /// Просьбы сесть и места, где оставлены машины.
    fn sent(&self) -> Vec<String> {
        let name = |order: &Order| match order {
            Order::Send(ClientMessage::Board(board)) => Some(format!("board {}", board.number)),
            Order::Send(ClientMessage::Park(park)) => Some(format!("park {} {}", park.x, park.y)),
            _ => None,
        };
        self.orders.iter().filter_map(name).collect()
    }
}

#[test]
fn receive_part_of_cars_keeps_rest() {
    // Arrange
    let mut stand = Stand::new();

    // Act
    stand.tell(vec![car(2, OTHER)]);

    // Assert
    assert_eq!((stand.free(), stand.street.shown.len()), (vec![1], 3));
}

#[test]
fn ask_twice_sends_once_and_waits_for_server() {
    // Arrange
    let mut stand = Stand::new();

    // Act
    stand.ask(1);
    stand.ask(1);

    // Assert
    assert_eq!((stand.street.driven, stand.sent()), (None, vec!["board 1".to_owned()]));
}

#[test]
fn receive_server_names_player_driver_seats() {
    // Arrange
    let mut stand = Stand::new();

    // Act
    stand.sit_in(1);

    // Assert
    assert_eq!((stand.street.driven, stand.free()), (Some(1), vec![2]));
}

#[test]
fn receive_someone_was_faster_tells_and_stays_on_foot() {
    // Arrange
    let mut stand = Stand::new();
    stand.ask(1);

    // Act
    stand.tell(vec![car(1, OTHER)]);

    // Assert
    assert_eq!((stand.street.driven, stand.said()), (None, 1));
}

#[test]
fn receive_player_walked_away_gives_car_back_where_it_stands() {
    // Arrange
    let mut stand = Stand::new();
    stand.street.is_beside = false;

    // Act
    stand.sit_in(1);

    // Assert
    assert_eq!((stand.street.driven, stand.free()), (None, vec![1, 2]));
    assert_eq!(stand.sent(), ["board 1", "park 1 2"]);
}

#[test]
fn step_no_answer_tells_and_lets_ask_again() {
    // Arrange
    let mut stand = Stand::new();
    stand.ask(1);

    // Act
    stand.step(10_000.0);
    stand.ask(1);

    // Assert
    assert_eq!((stand.said(), stand.sent().len()), (1, 2));
}

#[test]
fn step_player_left_car_parks_once_and_shows_it_there() {
    // Arrange
    let mut stand = Stand::new();
    stand.sit_in(1);

    // Act
    stand.street.driven = None;
    stand.step(0.0);
    stand.step(0.0);

    // Assert
    assert_eq!(stand.sent(), ["board 1", "park 50 60"]);
    assert_eq!(stand.street.shown.iter().find(|car| car.number == 1).map(|car| car.place), Some(LEFT));
    assert_eq!(stand.free(), [1, 2]);
}

#[test]
fn ask_just_left_car_seats_only_after_server_freed_it() {
    // Arrange
    let mut stand = Stand::new();
    stand.sit_in(1);
    stand.street.driven = None;
    stand.step(0.0);
    stand.ask(1);

    // Act
    stand.tell(vec![car(2, OTHER)]);
    let early = stand.street.driven;
    stand.tell(vec![car_at(1, 0, LEFT)]);
    stand.tell(vec![car_at(1, OWN, LEFT)]);

    // Assert
    assert_eq!((early, stand.street.driven), (None, Some(1)));
}

#[test]
fn receive_own_death_in_car_leaves_car_on_street() {
    // Arrange
    let mut stand = Stand::new();
    stand.sit_in(1);

    // Act
    stand.hear(&ServerMessage::Died(Died { id: OWN, by: OTHER, weapon: Weapon::Rifle }));
    stand.step(0.0);

    // Assert
    assert_eq!((stand.street.driven, stand.sent()), (None, vec!["board 1".to_owned(), "park 50 60".to_owned()]));
}

#[test]
fn receive_server_gave_driven_car_to_other_gets_out_without_parking() {
    // Arrange
    let mut stand = Stand::new();
    stand.sit_in(1);

    // Act
    stand.tell(vec![car(1, OTHER)]);
    stand.step(0.0);

    // Assert
    assert_eq!((stand.street.driven, stand.sent()), (None, vec!["board 1".to_owned()]));
}

#[test]
fn receive_welcome_while_driving_starts_from_empty_city() {
    // Arrange
    let mut stand = Stand::new();
    stand.sit_in(1);

    // Act
    stand.hear(&welcome(OTHER, false));
    stand.step(0.0);

    // Assert
    assert_eq!((stand.street.driven, stand.street.shown.len(), stand.sent().len()), (None, 0, 1));
}

#[test]
fn receive_welcome_back_to_same_battle_keeps_driving() {
    // Arrange
    let mut stand = Stand::new();
    stand.sit_in(1);

    // Act
    stand.hear(&welcome(OWN, true));
    stand.tell(vec![car(1, OWN), car(2, 0)]);

    // Assert
    assert_eq!((stand.street.driven, stand.sent()), (Some(1), vec!["board 1".to_owned()]));
}

#[test]
fn receive_welcome_back_after_car_was_left_tells_place_again() {
    // Arrange
    let mut stand = Stand::new();
    stand.sit_in(1);
    stand.street.driven = None;
    stand.step(0.0);

    // Act
    stand.hear(&welcome(OWN, true));
    stand.tell(vec![car(1, OWN)]);

    // Assert
    assert_eq!(stand.sent(), ["board 1", "park 50 60", "park 50 60"]);
    assert!(stand.free().contains(&1));
}

const SINCE: f64 = 100_000.0;

fn round(phase: Phase) -> BattleRound {
    let zone = Zone { stage: 0, from: ring(0.0, 0.0, 600.0), to: ring(0.0, 0.0, 200.0), since: SINCE, until: SINCE + 60_000.0, harm: 1 };
    let mut round = BattleRound::default();
    round.receive(&welcome(1, false));
    round.receive(&ServerMessage::Round(Round { zone, ..round_at(phase) }));
    round
}

#[test]
fn advise_hurries_only_those_who_will_not_make_it_on_foot() {
    for (phase, x, now, is_hurried) in [
        (Phase::Fight, 500.0, SINCE - 10_000.0, true),
        (Phase::Fight, 500.0, SINCE - 90_000.0, false),
        (Phase::Fight, 250.0, SINCE - 10_000.0, false),
        (Phase::Fight, 50.0, SINCE + 10_000.0, false),
        (Phase::Fight, 620.0, 0.0, true),
        (Phase::Flight, 500.0, SINCE - 10_000.0, false),
    ] {
        // Act
        let advice = advise_car(&round(phase), [x, 0.0], now);

        // Assert
        assert_eq!(advice, Advice { reach: if is_hurried { 300.0 } else { 70.0 }, is_hurried }, "{phase:?} {x} {now}");
    }
}

#[test]
fn advise_gathering_and_defeated_shows_no_cars() {
    // Arrange
    let mut defeated = round(Phase::Fight);
    defeated.receive(&placed(1, 5, 0));

    // Act
    let reaches = [round(Phase::Gathering), defeated].map(|round| advise_car(&round, [620.0, 0.0], SINCE).reach);

    // Assert
    assert_eq!(reaches, [0.0, 0.0]);
}
