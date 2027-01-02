use play::battle::Order;
use play::battle::orders::Spot;
use play::battle::scooters::{FreeScooter, OwnScooter, Rider, Scooters};
use play::net::protocol::{ClientMessage, Parked, PlayerId, Scooter, Scooters as Told, ServerMessage};
use play::net::wire::Angle;

use crate::support::welcome;

const OWN: PlayerId = 7;
const OTHER: PlayerId = 9;
const PLACE: Spot = Spot { x: 1.0, y: 2.0, height: 0.25, yaw: 0.0 };
const LEFT: Spot = Spot { x: 50.0, y: 60.0, height: 0.5, yaw: 1.0 };

struct Legs {
    is_riding: bool,
    is_able: bool,
}

impl Rider for Legs {
    fn mount(&mut self) -> bool {
        self.is_riding = self.is_able;
        self.is_able
    }

    fn dismount(&mut self) {
        self.is_riding = false;
    }

    fn is_riding(&self) -> bool {
        self.is_riding
    }

    fn place(&self) -> Spot {
        LEFT
    }
}

fn scooter_at(number: u8, driver: PlayerId, charge: f32, place: Spot) -> Scooter {
    let Spot { x, y, height, yaw } = place;
    Scooter { place: Parked { number, x: x as f32, y: y as f32, height: height as f32, yaw: Angle(yaw), driver }, charge }
}

fn scooter(number: u8, driver: PlayerId) -> Scooter {
    scooter_at(number, driver, 100.0, PLACE)
}

struct Stand {
    scooters: Scooters,
    legs: Legs,
    orders: Vec<Order>,
}

impl Stand {
    fn new() -> Self {
        let legs = Legs { is_riding: false, is_able: true };
        let mut stand = Self { scooters: Scooters::default(), legs, orders: Vec::new() };
        stand.hear(&welcome(OWN, false));
        stand.tell(vec![scooter(1, 0), scooter(2, 0), scooter(3, OTHER)]);
        stand
    }

    fn riding() -> Self {
        let mut stand = Self::new();
        stand.mount(1);
        stand.tell(vec![scooter(1, OWN)]);
        stand
    }

    fn hear(&mut self, message: &ServerMessage) {
        self.scooters.receive(message, &mut self.legs, &mut self.orders);
    }

    fn tell(&mut self, scooters: Vec<Scooter>) {
        self.hear(&ServerMessage::Scooters(Told { scooters }));
    }

    fn mount(&mut self, number: u8) -> bool {
        self.scooters.mount(number, &mut self.legs, 0.0, &mut self.orders)
    }

    fn leave(&mut self) {
        self.scooters.leave(&mut self.legs, &mut self.orders);
    }

    fn step(&mut self, way: f64, now: f64) {
        self.scooters.step(way, &mut self.legs, now, &mut self.orders);
    }

    fn said(&self) -> Vec<&'static str> {
        self.orders.iter().filter_map(|order| if let Order::Say(text) = order { Some(*text) } else { None }).collect()
    }

    fn sent(&self) -> Vec<String> {
        let name = |order: &Order| match order {
            Order::Send(ClientMessage::Mount(mount)) => Some(format!("mount {}", mount.number)),
            Order::Send(ClientMessage::Dismount(park)) => Some(format!("dismount {} {}", park.x, park.y)),
            _ => None,
        };
        self.orders.iter().filter_map(name).collect()
    }
}

#[test]
fn mount_free_scooter_rides_at_once_and_asks_server() {
    // Arrange
    let mut stand = Stand::new();

    // Act
    let is_mounted = stand.mount(1);

    // Assert
    assert_eq!((is_mounted, stand.legs.is_riding, stand.sent()), (true, true, vec!["mount 1".to_owned()]));
    assert_eq!(stand.scooters.own(), Some(OwnScooter { number: 1, charge: 100.0 }));
    assert_eq!(stand.scooters.free().map(|one| one.number).collect::<Vec<_>>(), [2]);
    assert_eq!(stand.scooters.taken().collect::<Vec<_>>(), [(3, OTHER)]);
}

#[test]
fn mount_legs_busy_asks_nothing() {
    // Arrange
    let mut stand = Stand::new();
    stand.legs.is_able = false;

    // Act
    let is_mounted = stand.mount(1);

    // Assert
    assert_eq!((is_mounted, stand.sent().len(), stand.scooters.own()), (false, 0, None));
}

#[test]
fn receive_another_scooter_before_answer_keeps_riding() {
    // Arrange
    let mut stand = Stand::new();
    stand.mount(1);

    // Act
    stand.tell(vec![scooter(2, OTHER)]);

    // Assert
    assert!(stand.legs.is_riding && stand.said().is_empty());
}

#[test]
fn receive_given_to_another_hops_off_and_says_why() {
    // Arrange
    let mut stand = Stand::new();
    stand.mount(1);

    // Act
    stand.tell(vec![scooter(1, OTHER)]);

    // Assert
    assert_eq!((stand.legs.is_riding, stand.scooters.own()), (false, None));
    assert_eq!((stand.said(), stand.sent().len()), (vec!["Самокат уже заняли"], 1));
}

#[test]
fn leave_after_ride_leaves_scooter_here_with_spent_charge() {
    // Arrange
    let mut stand = Stand::riding();
    stand.step(30.0, 0.0);

    // Act
    stand.leave();
    let is_mounted_again = stand.mount(1);
    let left = stand.scooters.free().find(|one| one.number == 1);
    stand.tell(vec![scooter_at(1, 0, 71.0, LEFT)]);

    // Assert
    assert_eq!((stand.legs.is_riding, is_mounted_again), (false, false));
    assert_eq!(stand.sent(), ["mount 1", "dismount 50 60"]);
    assert_eq!(left, Some(FreeScooter { number: 1, charge: 70.0, place: LEFT }));
    assert!(stand.mount(1));
}

#[test]
fn step_charge_is_over_hops_off() {
    // Arrange
    let mut stand = Stand::riding();

    // Act
    stand.step(99.0, 0.0);
    let was_riding = stand.legs.is_riding;
    stand.step(2.0, 0.0);

    // Assert
    assert_eq!((was_riding, stand.legs.is_riding, stand.said()), (true, false, vec!["Самокат разрядился"]));
    assert_eq!(stand.sent().last().map(String::as_str), Some("dismount 50 60"));
}

#[test]
fn step_legs_left_scooter_tells_server() {
    // Arrange
    let mut stand = Stand::riding();
    stand.legs.is_riding = false;

    // Act
    stand.step(0.0, 0.0);

    // Assert
    assert_eq!((stand.scooters.own(), stand.sent().last().map(String::as_str)), (None, Some("dismount 50 60")));
}

#[test]
fn step_server_is_silent_hops_off_in_three_seconds() {
    // Arrange
    let mut stand = Stand::new();
    stand.mount(1);

    // Act
    stand.step(0.0, 3100.0);

    // Assert
    assert_eq!((stand.legs.is_riding, stand.said()), (false, vec!["Самокат не завёлся"]));
    assert_eq!(stand.sent(), ["mount 1", "dismount 50 60"]);
}

#[test]
fn receive_welcome_back_to_same_battle_keeps_riding_or_leaves_again() {
    // Arrange
    let mut stand = Stand::riding();

    // Act
    stand.hear(&welcome(OWN, true));
    let kept = stand.scooters.own().map(|own| own.number);
    stand.leave();
    stand.hear(&welcome(OWN, true));

    // Assert
    assert_eq!((kept, stand.sent()), (Some(1), ["mount 1", "dismount 50 60", "dismount 50 60"].map(str::to_owned).to_vec()));
}
