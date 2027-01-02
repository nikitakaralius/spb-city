use super::*;

#[derive(Debug)]
struct Driver {
    is_cabin_ready: bool,
    is_on_foot: bool,
}

impl Seat for Driver {
    fn can_sit(&self) -> bool {
        self.is_on_foot
    }

    fn prepare_cabin(&mut self) -> bool {
        self.is_cabin_ready
    }

    fn sit(&mut self, cars: &mut StandingCars, own: &mut OwnCar) {
        cars.remove(own.parked.take().unwrap());
        own.is_driving = true;
        self.is_on_foot = false;
    }
}

struct Street {
    cars: StandingCars,
    own: OwnCar,
    driver: Driver,
    player: Footing,
    fleet: CityFleet,
}

const fn place(number: u8, x: f64) -> FleetCar {
    FleetCar { number, x, y: 0.0, height: 0.15, yaw: 0.0, has_driver: false }
}

const fn taken(number: u8, x: f64) -> FleetCar {
    FleetCar { has_driver: true, ..place(number, x) }
}

impl Street {
    fn new() -> Self {
        Self {
            cars: StandingCars::default(),
            own: OwnCar::default(),
            driver: Driver { is_cabin_ready: true, is_on_foot: true },
            player: Footing { x: 0.0, y: 0.0, ground: 0.15 },
            fleet: CityFleet::default(),
        }
    }

    fn act<R>(&mut self, action: impl FnOnce(&mut CityFleet, &mut FleetStreet<'_>) -> R) -> R {
        let Self { cars, own, driver, player, fleet } = self;
        action(fleet, &mut FleetStreet { cars, own, seat: driver, player: *player })
    }

    fn set(&mut self, places: &[FleetCar]) {
        self.act(|fleet, street| fleet.set(places, street, &mut |_, _, _| Some(0.15), &|_| ()));
    }

    fn step(&mut self, dt: f64) -> Option<Vec<CarId>> {
        self.act(|fleet, street| fleet.step(dt, street))
    }

    fn board(&mut self, number: u8) -> bool {
        self.act(|fleet, street| fleet.board(number, street))
    }

    fn near(&self) -> Option<u8> {
        self.fleet.near(&self.cars, &self.own, self.player)
    }

    fn driven(&self) -> Option<u8> {
        self.fleet.driven(&self.own)
    }

    fn places(&self) -> Vec<f64> {
        self.cars.iter().map(|(_, car)| car.x).collect()
    }

    /// Выходит из машины: она остаётся стоять здесь.
    fn leave(&mut self, x: f64) {
        let car = StandingCar { x, yaw: 1.0, color_seed: self.own.color_seed, ..StandingCar::default() };
        self.own = OwnCar { is_driving: false, parked: Some(self.cars.add(car)), ..self.own };
        self.driver.is_on_foot = true;
    }
}

#[test]
fn set_free_and_taken_cars_puts_only_free_on_streets() {
    // Arrange
    let mut street = Street::new();

    // Act
    street.set(&[place(1, 0.0), taken(2, 20.0), place(3, 40.0)]);

    // Assert
    assert_eq!(street.places(), [0.0, 40.0]);
    assert_eq!(street.fleet.free.keys().copied().collect::<Vec<_>>(), [1, 3]);
}

#[test]
fn set_same_cars_again_does_not_double_them() {
    // Arrange
    let mut street = Street::new();
    street.set(&[place(1, 0.0), place(2, 20.0)]);
    let before: Vec<CarId> = street.cars.iter().map(|(id, _)| id).collect();

    // Act
    street.set(&[place(1, 0.0), place(2, 25.0)]);

    // Assert
    assert_eq!(street.cars.iter().map(|(id, _)| id).collect::<Vec<_>>(), before);
    assert_eq!(street.places(), [0.0, 25.0]);
}

#[test]
fn set_car_became_taken_removes_it_and_leaves_other_bodies_alone() {
    // Arrange
    let mut street = Street::new();
    street.cars.add(StandingCar { x: 5.0, y: 5.0, ..StandingCar::default() });
    street.set(&[place(1, 0.0)]);

    // Act
    street.set(&[taken(1, 0.0)]);

    // Assert
    assert_eq!(street.places(), [5.0]);
}

#[test]
fn set_wrong_height_puts_wheels_on_ground() {
    // Arrange
    let mut street = Street::new();

    // Act
    street.set(&[FleetCar { height: 3.0, ..place(1, 0.0) }]);

    // Assert
    assert_eq!(street.cars.iter().next().unwrap().1.z, 0.0);
}

#[test]
fn near_several_cars_is_nearest_within_reach() {
    // Arrange
    let mut street = Street::new();
    street.set(&[place(1, 30.0), place(2, 1.5)]);

    // Act
    let beside = street.near();
    street.player.x = 15.0;
    street.step(0.016);

    // Assert
    assert_eq!([beside, street.near()], [Some(2), None]);
}

#[test]
fn board_free_car_seats_in_it_with_its_color() {
    // Arrange
    let mut street = Street::new();
    street.set(&[place(1, 30.0), place(2, 1.0)]);

    // Act
    let is_seated = street.board(2);

    // Assert
    assert!(is_seated && street.own.is_driving);
    assert_eq!([street.driven(), street.near()], [Some(2), None]);
    assert_eq!(street.own.color_seed, color_of_number(2));
    assert_eq!(street.places(), [30.0]);
}

#[test]
fn board_unknown_or_taken_car_stays_on_foot() {
    // Arrange
    let mut street = Street::new();
    street.set(&[taken(1, 1.0)]);

    // Act
    let is_seated = street.board(1);

    // Assert
    assert!(!is_seated && !street.own.is_driving);
}

#[test]
fn board_cabin_is_not_ready_seats_as_soon_as_it_is() {
    // Arrange
    let mut street = Street::new();
    street.driver.is_cabin_ready = false;
    street.set(&[place(1, 1.0)]);
    street.board(1);
    street.set(&[taken(1, 1.0)]);
    let waiting = (street.own.is_driving, street.driven(), street.places());

    // Act
    street.driver.is_cabin_ready = true;
    street.step(0.016);

    // Assert
    assert_eq!(waiting, (false, Some(1), vec![1.0]));
    assert_eq!((street.own.is_driving, street.driven(), street.places()), (true, Some(1), vec![]));
}

#[test]
fn board_player_died_while_cabin_loads_does_not_seat() {
    // Arrange
    let mut street = Street::new();
    street.driver.is_cabin_ready = false;
    street.set(&[place(1, 1.0)]);
    street.board(1);

    // Act
    street.driver = Driver { is_cabin_ready: true, is_on_foot: false };
    street.step(0.016);

    // Assert
    assert_eq!((street.own.is_driving, street.driven()), (false, None));
}

#[test]
fn leave_driven_car_stays_single_under_its_number() {
    // Arrange
    let mut street = Street::new();
    street.set(&[place(1, 1.0)]);
    street.board(1);

    // Act
    street.leave(100.0);
    let parked = street.fleet.place_of(1, &mut street.cars, &street.own).unwrap();
    street.set(&[place(1, 100.0)]);

    // Assert
    assert_eq!([parked.x, parked.yaw], [100.0, 1.0]);
    assert_eq!(street.places(), [100.0]);
}

#[test]
fn may_board_without_permission_is_refused() {
    // Arrange
    let mut street = Street::new();
    let mut asked = vec![];
    street.set(&[place(4, 1.0)]);

    // Act
    let is_free = street.fleet.may_board(&street.own, None);
    let mut ask = |number| {
        asked.push(number);
        false
    };
    let is_allowed = street.fleet.may_board(&street.own, Some(&mut ask));

    // Assert
    assert!(is_free && !is_allowed);
    assert_eq!(asked, [4]);
}

#[test]
fn step_many_frames_clears_parked_now_and_then() {
    // Arrange
    let mut street = Street::new();
    street.set(&[place(1, 1.0), place(2, 9.0)]);

    // Act
    let cleared: Vec<usize> = (0..60).filter_map(|_| street.step(1.0 / 60.0)).map(|cars| cars.len()).collect();

    // Assert
    assert!((2..10).contains(&cleared.len()));
    assert_eq!(cleared[0], 2);
}
