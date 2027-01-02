//! Места в машинах и пули по машинам: случаи из `client/tests/race/{cabin,seat-changes}.test.ts`, `client/tests/net/{car-hits,screen}.test.ts`.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use play::health::PlayerBody;
use play::net::Movement;
use play::net::cabin::{Cabin, CabinKey, CabinOrder, Driver, OUT, OfflineCabin, OwnCar};
use play::net::guest_cars::{GuestCars, player_look};
use play::net::peers::Peer;
use play::net::protocol::Mode;
use play::net::rams::CarOwner;
use play::people::{Target, Who, hit_capsule};
use shared::driving::vehicles::vehicles;
use shared::js::{cos, sin};
use shared::math::Vec3;
use shared::motion::PlayerMode;
use world::physics::driving::{CabinPose, Crew, Occupant, seat_occupant};
use world::physics::standing::{StandingCar, StandingCars};
use world::traffic::models::VehicleKind;

const PARKED: CabinPose = CabinPose { x: 12.0, y: 15.0, height: 0.15, yaw: 0.52 };

const fn row(id: i32, driver: i32, seat: usize, model: usize) -> Occupant {
    Occupant { id, driver, seat, model }
}

const DRIVER: Occupant = row(1, 1, 0, 0);
const RIDER: Occupant = row(2, 1, 1, 0);
const ANCHOR: Occupant = row(1, 1, 3, 0);
const SWAPPED: [Occupant; 2] = [row(1, 2, 3, 0), row(2, 2, 0, 0)];

/// Машина игрока, которая помнит только место и скорость.
pub struct Car {
    pub is_on: bool,
    pub place: CabinPose,
    pub speed: f64,
    pub model: usize,
}

impl Car {
    pub fn new(is_on: bool) -> Self {
        Self { is_on, place: PARKED, speed: 0.0, model: 0 }
    }
}

impl OwnCar for Car {
    fn is_on(&self) -> bool {
        self.is_on
    }

    fn place(&self) -> CabinPose {
        self.place
    }

    fn velocity(&self) -> [f64; 2] {
        [self.speed, 0.0]
    }

    fn model(&self) -> usize {
        self.model
    }

    fn is_ready(&mut self) -> bool {
        true
    }

    fn stop(&mut self) {
        self.speed = 0.0;
    }

    fn leave(&mut self) {
        self.is_on = false;
    }

    fn vanish(&mut self) {
        self.is_on = false;
    }

    fn exit_spot(&self, car: CabinPose) -> [f64; 3] {
        [car.x + 2.0, car.y, car.height]
    }

    fn take(&mut self, model: usize, place: CabinPose) -> bool {
        *self = Self { is_on: true, place, speed: 0.0, model };
        true
    }

    fn change_seat(&mut self, _: bool) {}
}

struct Stand {
    cabin: Cabin,
    player: PlayerBody,
    car: Car,
    orders: Vec<CabinOrder>,
}

impl Stand {
    fn new(me: i32, is_driving: bool) -> Self {
        let mode = if is_driving { PlayerMode::Car } else { PlayerMode::Walk };
        let player = PlayerBody { mode, x: 12.0, y: 15.0, ground: 0.15, ..PlayerBody::default() };
        let mut stand = Self { cabin: Cabin::default(), player, car: Car::new(is_driving), orders: Vec::new() };
        stand.cabin.welcome(me, &mut stand.player, &mut stand.car);
        stand
    }

    fn update(&mut self, rows: &[Occupant]) {
        self.cabin.update(rows, &mut self.player, &mut self.car, &mut self.orders);
    }

    fn frame(&mut self, drivers: &[Driver], now: f64) {
        self.cabin.step(drivers, &mut self.player, &mut self.car, now, &mut self.orders);
    }

    fn press(&mut self, key: CabinKey) -> bool {
        self.cabin.press_key(key, false, &mut self.car, &mut self.orders)
    }

    fn choose(&mut self, seat: u8) {
        self.press(CabinKey::Toggle);
        self.press(CabinKey::Seat(seat));
    }
}

fn ask(driver: i32, seat: u8, model: usize) -> CabinOrder {
    CabinOrder::Ask { driver, seat, model }
}

fn driver(id: i32, place: CabinPose) -> Driver {
    Driver { id, place, velocity: [0.0, 0.0] }
}

#[test]
fn cabin_driver_changes_seats_retakes_wheel_and_yields_it() {
    // Arrange
    let mut stand = Stand::new(1, true);
    stand.update(&[DRIVER, RIDER]);
    stand.frame(&[], 1.0);

    // Act, Assert: на ходу не пересесть, но список остаётся открытым
    stand.car.speed = 19.0;
    stand.choose(3);
    assert!(matches!(stand.orders[..], [CabinOrder::Say(_)]));
    stand.car.speed = 0.0;
    stand.press(CabinKey::Seat(3));
    assert_eq!(stand.orders.pop(), Some(ask(1, 3, 0)));

    // пересел назад
    stand.update(&[ANCHOR, RIDER]);
    stand.frame(&[], 2.0);
    assert!(stand.player.mode == PlayerMode::Walk && stand.cabin.crew.is_riding());
    let head = stand.cabin.crew.bodies.iter().find(|body| body.who.id == 1).map(|body| body.head.x);
    assert_eq!(head, Some(stand.player.x));

    // вернулся за руль
    stand.choose(0);
    assert_eq!(stand.orders.last(), Some(&ask(1, 0, 0)));
    stand.update(&[DRIVER, RIDER]);
    stand.frame(&[], 3.0);
    assert!(stand.player.mode == PlayerMode::Car && !stand.cabin.crew.is_riding() && stand.car.is_on);

    // руль забрал пассажир
    stand.update(&[ANCHOR, RIDER]);
    stand.frame(&[], 4.0);
    stand.update(&SWAPPED);
    stand.frame(&[driver(2, PARKED)], 5.0);
    assert!(stand.cabin.crew.is_riding() && !stand.car.is_on);
    assert_eq!((stand.cabin.crew.current(), stand.cabin.crew.cars.len()), (2, 1));
}

#[test]
fn cabin_passenger_takes_empty_wheel_in_place_never_an_occupied_one() {
    // Arrange
    let mut stand = Stand::new(2, false);
    stand.update(&[DRIVER, RIDER]);
    stand.frame(&[driver(1, PARKED)], 1.0);

    // Act, Assert: руль занят
    stand.choose(0);
    assert!(stand.orders.is_empty());
    stand.press(CabinKey::Seat(4));
    assert_eq!(stand.orders.last(), Some(&ask(1, 4, 0)));

    // руль пуст, машина стоит под номером прежнего водителя
    stand.update(&[ANCHOR, row(2, 1, 4, 0)]);
    stand.frame(&[driver(1, PARKED)], 50.0);
    assert!(stand.cabin.crew.bodies.len() == 2 && stand.cabin.crew.bodies.iter().all(|body| body.who.seat != 0));
    let peer = |id, mode| Peer {
        id,
        name: String::new(),
        place: Movement { mode, ..Movement::STILL },
        walking: play::net::gait::Walking::new(100, None),
    };
    assert!(stand.cabin.is_visible(&peer(1, Mode::Car)) && !stand.cabin.is_visible(&peer(2, Mode::Walk)));

    stand.choose(0);
    assert_eq!(stand.orders.last(), Some(&ask(1, 0, 0)));
    stand.update(&SWAPPED);
    assert!(stand.car.is_on && stand.player.mode == PlayerMode::Car && !stand.cabin.crew.is_riding());
    assert_eq!(stand.car.place, PARKED);
}

#[test]
fn cabin_passenger_follows_turns_cannot_exit_at_speed_and_drops_on_disconnect() {
    // Arrange
    let mut stand = Stand::new(5, false);
    (stand.player.x, stand.player.y) = (1.0, 0.0);
    let (owner, friend, me) = (row(1, 1, 0, 2), row(2, 1, 2, 2), row(5, 1, 1, 2));
    let start = CabinPose { x: 0.0, y: 0.0, height: 0.15, yaw: 0.0 };
    let turned = CabinPose { x: 30.0, y: 8.0, yaw: FRAC_PI_2, ..start };
    stand.update(&[owner, friend]);
    stand.frame(&[driver(1, start)], 100.0);

    // Act, Assert: свободны только пассажирские места
    stand.press(CabinKey::Toggle);
    let seats = stand.cabin.panel(true).unwrap().seats.unwrap();
    assert_eq!(seats.iter().map(|seat| (seat.seat, seat.is_taken)).collect::<Vec<_>>(), [(1, false), (2, true), (3, false), (4, false)]);
    stand.press(CabinKey::Seat(2));
    assert!(stand.orders.is_empty());
    stand.press(CabinKey::Seat(1));
    assert_eq!(stand.orders, [ask(1, 1, 2)]);

    // едет вместе с машиной и поворачивает вместе с ней
    stand.update(&[owner, friend, me]);
    stand.frame(&[driver(1, start)], 110.0);
    stand.frame(&[Driver { velocity: [10.0, 0.0], ..driver(1, turned) }], 140.0);
    let head = seat_occupant(me, turned).head;
    assert_eq!([stand.player.x, stand.player.y, stand.player.eye_height], [head.x, head.y, head.height]);
    assert!((stand.player.yaw - FRAC_PI_2).abs() < 1e-3);

    // на ходу не выйти
    assert!(stand.press(CabinKey::Leave));
    assert!(matches!(stand.orders[..], [_, CabinOrder::Say("Дождитесь остановки машины")]));
    stand.frame(&[driver(1, turned)], 150.0);
    stand.press(CabinKey::Leave);
    assert_eq!(stand.orders.last(), Some(&ask(1, OUT, 2)));

    // связь пропала
    stand.cabin.drop_out(&mut stand.player, &mut stand.car);
    assert_eq!((stand.player.x, stand.cabin.crew.is_riding(), stand.cabin.panel(true)), (32.0, false, None));
}

#[test]
fn cabin_new_driver_asks_for_wheel_and_asks_again_only_after_a_pause() {
    // Arrange
    let mut stand = Stand::new(1, true);
    stand.update(&[]);

    // Act
    let asked = [0.0, 300.0, 599.0, 600.0].map(|now| {
        stand.frame(&[], now);
        stand.orders.len()
    });

    // Assert
    assert_eq!((asked, stand.orders.last()), ([1, 1, 1, 2], Some(&ask(1, 0, 0))));
    assert_eq!(stand.cabin.crew.bodies.len(), 1);
}

#[test]
fn cabin_panel_driver_shows_places_and_keys() {
    // Arrange
    let mut stand = Stand::new(1, true);
    stand.update(&[DRIVER, RIDER]);
    stand.frame(&[], 1.0);

    // Act
    let closed = stand.cabin.panel(true).unwrap();
    stand.cabin.toggle();
    let open = stand.cabin.panel(false).unwrap();

    // Assert
    assert_eq!((closed.caption.as_str(), closed.has_exit, closed.seats), ("Сменить место · 2/5 · Shift+F", false, None));
    let seats = open.seats.unwrap();
    assert_eq!(open.caption, "Закрыть");
    assert!(seats[0].text.ends_with(" · занято") && seats[1].text.ends_with(" · свободно"));
    assert!(seats[4].is_own && seats[4].text.ends_with(" · вы"));
}

#[test]
fn offline_cabin_same_keys_seat_wheel_and_exit() {
    // Arrange
    let mut offline = OfflineCabin::default();
    let mut player = PlayerBody { mode: PlayerMode::Car, ..PlayerBody::default() };
    let mut car = Car::new(true);
    let mut now = 0.0;
    let mut press = |offline: &mut OfflineCabin, keys: &[CabinKey]| {
        let mut orders = Vec::new();
        for &key in keys {
            offline.cabin.press_key(key, false, &mut car, &mut orders);
        }
        offline.answer(orders, &mut player, &mut car);
        now += 10.0;
        offline.step(&mut player, &mut car, now);
        (offline.cabin.crew.own().map(|row| row.seat), car.is_on)
    };

    // Act
    let steps = [
        press(&mut offline, &[]),
        press(&mut offline, &[CabinKey::Toggle, CabinKey::Seat(4)]),
        press(&mut offline, &[CabinKey::Toggle, CabinKey::Seat(0)]),
        press(&mut offline, &[CabinKey::Toggle, CabinKey::Seat(1)]),
        press(&mut offline, &[CabinKey::Leave]),
    ];

    // Assert
    assert_eq!(steps, [(Some(0), true), (Some(4), true), (Some(0), true), (Some(1), true), (None, false)]);
}

fn moving(x: f64, y: f64, yaw: f64) -> Movement {
    Movement { mode: Mode::Car, x, y, yaw, height: 0.15, ..Movement::STILL }
}

/// Машина первого игрока с пассажиром на этом месте.
fn parked(me: i32, model: usize, seat: usize, place: &Movement) -> (Crew, StandingCars, GuestCars) {
    let mut crew = Crew { me, rows: vec![row(1, 1, 0, model), row(2, 1, seat, model)], ..Crew::default() };
    crew.project([(1, Driver::new(1, place).place)]);
    let (mut standing, mut cars) = (StandingCars::default(), GuestCars::default());
    cars.show(&mut standing, &[(CarOwner { target: 1, officer: 0 }, *place, player_look(1, &crew))]);
    (crew, standing, cars)
}

/// Кого первым из сидящих задевает луч: так же их ищет `TownPeople::trace`.
fn find_seated(occupants: &[Target], from: Vec3, dir: Vec3, limit: f64) -> Option<u32> {
    let touch = |one: &Target| {
        let Who::Player(guest) = one.who else { return None };
        let center = [one.body.x, one.body.bottom + one.body.radius, one.body.z];
        let distance = hit_capsule(from.to_array(), dir.to_array(), center, center, one.body.radius)?;
        (guest.is_seated && distance < limit).then_some((distance, guest.id))
    };
    occupants.iter().filter_map(touch).min_by(|one, two| one.0.total_cmp(&two.0)).map(|(_, id)| id)
}

#[test]
fn owner_at_every_model_and_turn_is_who_sits_there_and_shell_is_drivers() {
    for model in 0..vehicles().len() {
        for yaw in [0.0, 0.9, PI, -FRAC_PI_2] {
            // Arrange
            let (mut crew, standing, cars) = parked(9, model, 4, &moving(12.0, 15.0, yaw));
            let occupants = cars.occupants(&crew);

            // Act, Assert: каждого видно по его номеру
            assert_eq!(occupants.len(), 6);
            for body in &crew.bodies {
                for part in [body.head, body.chest, body.knees] {
                    let point = Vec3::new(part.x, part.height, -part.y);
                    assert_eq!(cars.owner_at(&standing, &crew, point), Some(body.who.id as u16));
                    let above = point + Vec3::new(0.0, 0.17, 0.0);
                    assert_eq!(find_seated(&occupants, above, Vec3::new(0.0, -1.0, 0.0), 0.2), Some(body.who.id as u32));
                }
            }

            // пустое место и кузов принадлежат водителю
            for offset in [-1.6, 0.0, 1.65] {
                let (x, z) = (12.0 + sin(yaw) * offset, -15.0 - cos(yaw) * offset);
                assert_eq!(cars.owner_at(&standing, &crew, Vec3::new(x, 1.13, z)), Some(1));
                assert!(find_seated(&occupants, Vec3::new(x, 2.0, z), Vec3::new(0.0, -1.0, 0.0), 2.1).is_none());
            }
            let gap = crew.bodies[0].head;
            let beside = Vec3::new(gap.x + cos(yaw) * 0.74, gap.height, -gap.y + sin(yaw) * 0.74);
            assert_eq!(cars.owner_at(&standing, &crew, beside), Some(1));
            crew.rows.push(row(3, 1, 1, model));
            crew.project([(1, CabinPose { x: 12.0, y: 15.0, height: 0.15, yaw })]);
            assert_eq!(cars.owner_at(&standing, &crew, beside), Some(3));
        }
    }
}

#[test]
fn occupants_shot_from_all_sides_touch_only_people_inside() {
    for model in 0..vehicles().len() {
        // Arrange
        let (crew, _, cars) = parked(9, model, 4, &moving(40.0, 25.0, 0.7));
        let occupants = cars.occupants(&crew);
        let shoot = |side: f64, height: f64| {
            let (s, c) = (sin(side), cos(side));
            let from = Vec3::new(40.0 + s * 12.0, height, -(25.0 + c * 12.0));
            find_seated(&occupants, from, Vec3::new(-s, 0.0, c), 100.0)
        };

        // Act
        let sides = (0..8).flat_map(|i| [0.5, 0.9, 1.2].map(|height| shoot(f64::from(i) * FRAC_PI_4, height)));
        let wounded: Vec<u32> = sides.flatten().collect();

        // Assert
        assert!(!wounded.is_empty() && wounded.iter().all(|id| [1, 2].contains(id)), "модель {model}: {wounded:?}");
    }
}

#[test]
fn owner_at_passenger_hits_own_car_spares_driver() {
    // Arrange
    let (crew, standing, cars) = parked(2, 0, 4, &moving(40.0, 25.0, 0.7));

    // Act
    let wounded = cars.owner_at(&standing, &crew, Vec3::new(40.0 + sin(0.7) * 2.0, 0.6, -(25.0 + cos(0.7) * 2.0)));

    // Assert
    assert_eq!(wounded, None);
}

#[test]
fn guest_cars_driver_comes_moves_and_leaves_one_car_in_city() {
    // Arrange
    let (mut standing, mut cars, crew) = (StandingCars::default(), GuestCars::default(), Crew::default());
    standing.add(StandingCar::default());
    let owner = CarOwner { target: 3, officer: 0 };
    let at = |x| Movement { x, height: 1.0, vx: 3.0, vy: 4.0, ..moving(0.0, 5.0, 0.0) };

    // Act
    for x in [3.0, 50.0] {
        cars.show(&mut standing, &[(owner, at(x), player_look(3, &crew))]);
    }
    let shown = standing.len();
    let (id, car) = standing.iter().find(|(_, car)| car.is_foreign).map(|(id, car)| (id, *car)).unwrap();
    let driver = cars.driver_of(id);
    cars.show(&mut standing, &[]);

    // Assert
    assert_eq!((shown, car.x, car.z, car.kind, driver), (2, 50.0, 0.85, Some(VehicleKind::Classic), Some(owner)));
    assert_eq!(standing.len(), 1);
}

#[test]
fn vehicle_at_point_in_shell_belongs_to_its_driver() {
    // Arrange
    let (mut standing, mut cars, crew) = (StandingCars::default(), GuestCars::default(), Crew::default());
    let owner = CarOwner { target: 3, officer: 0 };
    cars.show(&mut standing, &[(owner, moving(10.0, 20.0, FRAC_PI_2), player_look(3, &crew))]);

    // Act
    let found = [[12.3, -20.0], [10.0, -22.3]].map(|[x, z]| cars.owner_at(&standing, &crew, Vec3::new(x, 1.0, z)));

    // Assert
    assert_eq!(found, [Some(3), None]);
}
