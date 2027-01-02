//! Посадка на настоящей улице: своя машина города и общие машины боя.

use std::sync::Arc;

use canvas::Studio;
use city::tiles::CityGenerator;
use play::battle::garage::{Fleet, SharedCar};
use play::battle::orders::Spot;
use play::car::{BattleFleet, Boarding, BoardingNews, CarSpot, Crash, DriverLook, Pedestrian, PlayerCar, PlayerPlace, get_out};
use shared::city::tile_index_at;
use shared::math::length2;
use shared::motion::PlayerMode;
use world::physics::driving::Crew;
use world::traffic::fleet::CityFleet;

use crate::plan_kit;
use crate::rides::Town;

const DT: f64 = 0.05;
const ROAD: CarSpot = CarSpot { x: 201.375, y: -311.5, heading: -1.7738, ground: 0.15 };

struct Stand {
    town: Town,
    car: PlayerCar,
    look: DriverLook,
    boarding: Boarding,
    person: Pedestrian,
    fleet: CityFleet,
    crash: Crash,
    news: Vec<BoardingNews>,
}

impl Stand {
    fn new() -> Self {
        let mut generator = CityGenerator::new(Arc::new(plan_kit::open_plan()), Studio::fingerprint());
        let mut town = Town::new(&mut generator, &[tile_index_at(ROAD.x, ROAD.y).unwrap()], false);
        town.look_around(ROAD.x, ROAD.y);
        let place = PlayerPlace { mode: PlayerMode::Walk, x: ROAD.x, y: ROAD.y };
        Self {
            town,
            car: PlayerCar::default(),
            look: DriverLook::default(),
            boarding: Boarding::default(),
            person: Pedestrian { place, ground: ROAD.ground, yaw: ROAD.heading, is_busy: false },
            fleet: CityFleet::default(),
            crash: Crash::default(),
            news: Vec::new(),
        }
    }

    fn park(&mut self) -> [f64; 2] {
        assert!(self.car.park_near(&mut self.town.street(), ROAD));
        let car = self.town.standing.get(self.car.parked().unwrap()).unwrap();
        [car.x, car.y]
    }

    fn stand_at(&mut self, [x, y]: [f64; 2]) {
        (self.person.place.x, self.person.place.y) = (x, y);
    }

    fn want(&mut self, is_battle: bool) -> Option<BoardingNews> {
        self.boarding.want(&mut self.car, &mut self.town.standing, &self.person, &mut self.look, is_battle)
    }

    fn step(&mut self) -> Option<BoardingNews> {
        self.boarding.step(DT, &mut self.car, &mut self.town.street(), &self.person, &mut self.look, false)
    }

    fn in_battle<T>(&mut self, act: impl FnOnce(&mut BattleFleet<'_, '_>) -> T) -> T {
        act(&mut BattleFleet {
            fleet: &mut self.fleet,
            car: &mut self.car,
            street: &mut self.town.street(),
            crash: &mut self.crash,
            crew: &Crew::default(),
            person: self.person,
            look: &mut self.look,
            news: &mut self.news,
        })
    }
}

fn shared_car(number: u8, [x, y]: [f64; 2], driver: Option<u16>) -> SharedCar {
    SharedCar { number, place: Spot { x, y, height: 0.15, yaw: ROAD.heading }, driver }
}

#[test]
fn просьба_далеко_от_машины_говорит_сколько_идти() {
    // Arrange
    let mut stand = Stand::new();
    let [x, y] = stand.park();
    let meters = length2(x - ROAD.x, y - ROAD.y).round();

    // Act
    let news = stand.want(false);

    // Assert
    assert_eq!(news, Some(BoardingNews::Say(format!("Машина в {meters} м, подойди к ней"))));
    assert!(stand.boarding.is_car_marked() && !stand.car.own.is_driving);
}

#[test]
fn просьба_без_машины_объясняет_почему_её_нет() {
    // Arrange
    let mut stand = Stand::new();

    // Act
    let answers = [false, true].map(|is_battle| stand.want(is_battle));

    // Assert
    let expected = ["Рядом нет дороги", "Свободных машин нет"].map(|text| Some(BoardingNews::Say(text.into())));
    assert_eq!(answers, expected);
}

#[test]
fn просьба_рядом_с_машиной_пока_салон_не_готов_сажает_позже() {
    // Arrange
    let mut stand = Stand::new();
    let place = stand.park();
    stand.stand_at(place);

    // Act
    let asked = stand.want(false);
    let waiting: Vec<_> = (0..20).filter_map(|_| stand.step()).collect();
    stand.car.is_ready = true;
    let ready = stand.step();

    // Assert
    assert_eq!(asked, None);
    assert_eq!(waiting, [BoardingNews::Say("Завожу".into())]);
    assert_eq!(ready, Some(BoardingNews::TookSeat));
    assert!(stand.car.own.is_driving && stand.town.standing.is_empty());
}

#[test]
fn выход_из_машины_ставит_игрока_рядом_а_машину_оставляет() {
    // Arrange
    let mut stand = Stand::new();
    let place = stand.park();
    stand.stand_at(place);
    stand.car.is_ready = true;
    stand.want(false);

    // Act
    let news = get_out(&mut stand.car, &mut stand.town.street(), &Crew::default());

    // Assert
    let BoardingNews::Stood([x, y, _]) = news else { panic!("{news:?}") };
    let distance = length2(x - place[0], y - place[1]);
    assert!((1.5..5.5).contains(&distance), "{distance}");
    assert!(!stand.car.own.is_driving && stand.car.parked().is_some());
}

#[test]
fn общая_машина_боя_сажает_и_после_выхода_остаётся_под_своим_номером() {
    // Arrange
    let mut stand = Stand::new();
    stand.car.is_ready = true;
    let near = [ROAD.x, ROAD.y];
    stand.stand_at(near);
    let cars = [shared_car(1, near, None), shared_car(2, [ROAD.x + 30.0, ROAD.y], None), shared_car(3, near, Some(9))];

    // Act
    let (is_beside, is_far, is_seated) = stand.in_battle(|fleet| {
        fleet.set(&cars);
        (fleet.is_beside(1), !fleet.is_beside(2), fleet.board(1))
    });
    let driven = stand.in_battle(|fleet| fleet.driven());
    stand.in_battle(|fleet| fleet.get_out());
    let left = stand.in_battle(|fleet| fleet.place_of(1));

    // Assert
    assert!(is_beside && is_far && is_seated);
    assert_eq!(driven, Some(1));
    assert!(matches!(stand.news[..], [BoardingNews::TookSeat, BoardingNews::Stood(_)]));
    let left = left.unwrap();
    assert!(length2(left.x - ROAD.x, left.y - ROAD.y) < 1e-9);
    assert_eq!(stand.town.standing.len(), 2);
}

#[test]
fn общая_машина_боя_салон_не_готов_сажает_как_только_соберётся() {
    // Arrange
    let mut stand = Stand::new();
    let cars = [shared_car(4, [ROAD.x, ROAD.y], None)];

    // Act
    stand.in_battle(|fleet| {
        fleet.set(&cars);
        fleet.board(4);
        fleet.step(DT);
    });
    let was_driving = stand.car.own.is_driving;
    stand.car.is_ready = true;
    stand.in_battle(|fleet| fleet.step(DT));

    // Assert
    assert!(!was_driving && stand.car.own.is_driving);
    assert_eq!(stand.news, [BoardingNews::TookSeat]);
}
