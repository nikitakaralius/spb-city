//! Доставка машины к игроку из `client/tests/engine/car-delivery.test.ts` и проезды в стенах из `player-collisions.test.ts`.

use play::car::{CarDelivery, DeliveryStreet, PlayerPlace, cut_walls_at_roads};
use shared::city::Road;
use shared::motion::PlayerMode;
use world::physics::ground::WallSegment;

const FRAME: f64 = 0.5;

struct Street {
    x: f64,
    car: Option<[f64; 2]>,
    is_ready: bool,
    has_road: bool,
    deliveries: u32,
    delivery: CarDelivery,
}

struct Near<'a>(&'a mut Option<[f64; 2]>, [bool; 2], f64);

impl DeliveryStreet for Near<'_> {
    fn parked_car(&self) -> Option<[f64; 2]> {
        *self.0
    }

    fn is_ready(&self) -> bool {
        self.1[0]
    }

    fn park_near(&mut self) -> bool {
        if self.1[1] {
            *self.0 = Some([self.2 + 8.0, 0.0]);
        }
        self.1[1]
    }
}

impl Street {
    fn new() -> Self {
        Self { x: 0.0, car: None, is_ready: true, has_road: true, deliveries: 0, delivery: CarDelivery::default() }
    }

    fn go_by(&mut self, x: f64, mode: PlayerMode) {
        self.x = x;
        let mut near = Near(&mut self.car, [self.is_ready, self.has_road], x);
        self.deliveries += u32::from(self.delivery.step(FRAME, PlayerPlace { mode, x, y: 0.0 }, &mut near));
    }

    fn walk_to(&mut self, x: f64) {
        self.go_by(x, PlayerMode::Walk);
    }

    fn car_x(&self) -> Option<f64> {
        self.car.map(|[x, _]| x)
    }
}

#[test]
fn step_game_starts_puts_car_near_player() {
    // Arrange
    let mut street = Street::new();

    // Act
    street.walk_to(0.0);

    // Assert
    assert_eq!((street.car_x(), street.deliveries), (Some(8.0), 1));
}

#[test]
fn step_player_walks_far_away_leaves_car_where_it_was() {
    // Arrange
    let mut street = Street::new();
    street.walk_to(0.0);

    // Act
    for step in 1..=100 {
        street.walk_to(f64::from(step) * 5.0);
    }

    // Assert
    assert_eq!((street.car_x(), street.deliveries), (Some(8.0), 1));
}

#[test]
fn step_player_jumps_brings_car_only_across_city() {
    for (to, expected) in [(2000.0, 2008.0), (40.0, 8.0)] {
        // Arrange
        let mut street = Street::new();
        street.walk_to(0.0);

        // Act
        street.walk_to(to);

        // Assert
        assert_eq!(street.car_x(), Some(expected), "прыжок на {to} м");
    }
}

#[test]
fn step_player_arrives_by_transport_brings_car_only_on_street() {
    for mode in [PlayerMode::Fly, PlayerMode::Boat, PlayerMode::Tram, PlayerMode::Sub, PlayerMode::Roof] {
        // Arrange
        let mut street = Street::new();
        street.walk_to(0.0);

        // Act
        for step in 0..=40 {
            street.go_by(f64::from(step) * 10.0, mode);
        }
        let during = street.car_x();
        street.walk_to(400.0);

        // Assert
        assert_eq!((during, street.car_x()), (Some(8.0), Some(408.0)), "{mode:?}");
    }
}

#[test]
fn step_city_is_still_loading_waits_and_then_brings_car() {
    // Arrange
    let mut street = Street { is_ready: false, ..Street::new() };
    (0..50).for_each(|_| street.walk_to(0.0));
    let during = street.car_x();

    // Act
    street.is_ready = true;
    street.walk_to(0.0);

    // Assert
    assert_eq!((during, street.car_x()), (None, Some(8.0)));
}

#[test]
fn step_no_road_nearby_stops_searching_until_next_arrival() {
    // Arrange
    let mut street = Street { has_road: false, ..Street::new() };
    (0..50).for_each(|_| street.walk_to(0.0));
    street.has_road = true;

    // Act
    street.walk_to(0.0);
    let during = street.car_x();
    street.walk_to(1000.0);

    // Assert
    assert_eq!((during, street.car_x()), (None, Some(1008.0)));
}

#[test]
fn cut_walls_at_roads_road_crosses_one_wall_leaves_gap_only_there() {
    // Arrange
    let wall = |y: f64| WallSegment { top: 3.0, bottom: 7.0, ..WallSegment::new([0.0, y], [20.0, y]) };
    let car_road = Road { class: 1, width: 6.0, points: vec![10.0, -10.0, 10.0, 10.0], ..Road::default() };
    let footpath = Road { class: 5, width: 6.0, points: vec![4.0, -10.0, 4.0, 10.0], ..Road::default() };

    // Act
    let walls = cut_walls_at_roads(&[wall(0.0), wall(30.0)], [&car_road, &footpath]);

    // Assert
    let ends: Vec<_> = walls.iter().map(|wall| [wall.from, wall.to].map(|[x, y]| [(x * 1e6).round() / 1e6, y])).collect();
    assert_eq!(ends, [[[0.0, 0.0], [6.6, 0.0]], [[13.4, 0.0], [20.0, 0.0]], [[0.0, 30.0], [20.0, 30.0]]]);
    assert!(walls.iter().all(|wall| (wall.top, wall.bottom) == (3.0, 7.0)));
}
