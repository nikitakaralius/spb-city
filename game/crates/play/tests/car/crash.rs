//! Правила ударов из `client/tests/car/{crash,collision,foreign}.test.ts`.

use std::f64::consts::PI;

use play::car::{Crash, CrashEvent, CrashMoment, ParkedPlace, RoadGrip, Solid, TrafficCar, collide, rock, sway};
use play::net::track::Push;
use render::particles::Puff;
use serde_json::{Value, json};
use shared::driving::drive::DrivenCar;
use shared::js::hypot;
use shared::random::SeededRandom;
use world::physics::contacts::CarOwner;
use world::physics::driving::CarState;
use world::physics::standing::{CarId, ParkedSpot, StandingCar, StruckBody};
use world::traffic::models::VehicleKind;

use crate::golden::matches_golden;
use crate::street::{Crowd, Street, Wall, emitted, near};

const FRAME: f64 = 1000.0 / 60.0;
const RED: f64 = 0.4;
const OTHER_MASS: f64 = 0.8;

struct Scene {
    street: Street,
    crash: Crash,
    crowd: Option<Crowd>,
    random: SeededRandom,
    now: f64,
    road: RoadGrip,
    events: Vec<CrashEvent>,
}

/// Как игрок бьёт: скорость вперёд, вбок и насколько удар не по центру.
#[derive(Clone, Copy, Default)]
struct Blow {
    speed: f64,
    across: f64,
    side: f64,
}

fn standing() -> StandingCar {
    StandingCar { y: 4.4, z: -0.15, kind: Some(VehicleKind::Crossover), color_seed: RED, ..StandingCar::default() }
}

fn driving() -> TrafficCar {
    TrafficCar {
        x: 0.0,
        y: 4.4,
        z: -0.15,
        yaw: 0.0,
        speed: 8.0,
        kind: VehicleKind::Crossover,
        color_seed: RED,
        scale: None,
        is_bus: false,
        is_in_convoy: false,
    }
}

fn parked(index: usize) -> CarOwner {
    CarOwner::Parked(ParkedSpot { tile: 0, index })
}

fn blow(speed: f64) -> Blow {
    Blow { speed, ..Blow::default() }
}

impl Scene {
    fn new() -> Self {
        Self {
            street: Street::default(),
            crash: Crash::default(),
            crowd: Some(Crowd::default()),
            random: SeededRandom::new(1),
            now: 0.0,
            road: RoadGrip::default(),
            events: Vec::new(),
        }
    }

    fn with_wall(x: f64, y: f64, length: f64) -> Self {
        let mut scene = Self::new();
        scene.street.walls.push(Wall { x, y, length, width: 20.0 });
        scene
    }

    /// Удар носом игрока в машину впереди: нормаль смотрит от неё к игроку.
    fn ram_by(&mut self, player: &mut CarState, owner: CarOwner, blow: Blow) -> Option<([f64; 2], f64)> {
        let result = self.crash.strike(&mut self.street, player, owner, [blow.across, blow.speed], [0.0, -1.0], [blow.side, 2.2]);
        self.events.extend(self.crash.take_events());
        result
    }

    fn ram(&mut self, owner: CarOwner, blow: Blow) -> Option<([f64; 2], f64)> {
        self.ram_by(&mut CarState::default(), owner, blow)
    }

    fn put(&mut self, car: StandingCar) -> CarId {
        self.street.standing.add(car)
    }

    /// Превращает стоящую машину в тело и даёт ей скорость.
    fn shove(&mut self, id: CarId, vx: f64, vy: f64) {
        self.ram(CarOwner::Standing(id), blow(5.0));
        let car = self.street.standing.get_mut(id).expect("машина на улице");
        (car.vx, car.vy, car.spin) = (vx, vy, 0.0);
    }

    fn put_moving(&mut self, car: StandingCar, vx: f64, vy: f64) -> CarId {
        let id = self.put(car);
        self.shove(id, vx, vy);
        id
    }

    fn step(&mut self) {
        let moment = CrashMoment { now: self.now, player: [0.0, 0.0], road: self.road };
        let people = self.crowd.as_mut().map(|crowd| crowd as &mut dyn play::car::People);
        self.crash.step(&mut self.street, people, &moment, &mut self.random);
        self.events.extend(self.crash.take_events());
    }

    fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds * 60.0).round() as usize {
            self.now += FRAME;
            self.step();
        }
    }

    fn car(&self, id: CarId) -> StandingCar {
        *self.street.standing.get(id).expect("машина на улице")
    }

    fn body(&self, id: CarId) -> StruckBody {
        self.car(id).body.expect("тело машины")
    }

    fn puffs(&self) -> Vec<&Puff> {
        self.events.iter().filter_map(|event| if let CrashEvent::Puff(puff) = event { Some(puff) } else { None }).collect()
    }

    fn crunches(&self) -> Vec<f64> {
        let strength = |event: &CrashEvent| if let CrashEvent::Crunch { strength, .. } = event { Some(*strength) } else { None };
        self.events.iter().filter_map(strength).collect()
    }
}

#[test]
fn collide_glancing_wall_loses_only_share_of_sideways_speed() {
    for across in [20.0, -20.0] {
        // Arrange
        let mut body = Solid { vx: across, vy: -2.0, mass: 1.0, ..Solid::WALL };

        // Act
        let closing = collide(&mut body, &mut { Solid::WALL }, [0.0, 1.0], [0.0, 0.0]);

        // Assert
        assert_eq!(closing, 2.0);
        assert!(near(across.abs() - body.vx.abs(), 2.0 * 1.3 * 0.35));
    }
}

#[test]
fn sway_huge_hits_keeps_body_within_limits() {
    // Arrange
    let mut body = [0.0; 6];
    let mut farthest: f64 = 0.0;

    // Act
    for _ in 0..30 {
        rock(&mut body, 0.0, [100.0, 100.0]);
        sway(&mut body, 0.02);
        farthest = farthest.max(body[0].abs()).max(body[2].abs()).max(body[4].abs());
    }

    // Assert
    assert_eq!(farthest, 0.11);
}

#[test]
fn strike_standing_car_pushes_it_and_slows_player() {
    // Arrange
    let mut scene = Scene::new();
    let id = scene.put(standing());

    // Act
    let ([vx, vy], hit) = scene.ram(CarOwner::Standing(id), blow(10.0)).expect("удар");

    // Assert
    assert_eq!(hit, 10.0);
    assert!(vx == 0.0 && vy > 0.0 && vy < 5.0 && scene.car(id).vy > vy);
}

#[test]
fn strike_any_hit_keeps_total_momentum() {
    let blows = [blow(12.0), Blow { side: 0.8, ..blow(12.0) }, Blow { side: -0.6, across: 5.0, speed: 12.0 }, blow(0.8)];
    for blow in blows {
        // Arrange
        let mut scene = Scene::new();
        let id = scene.put(standing());

        // Act
        let ([vx, vy], _) = scene.ram(CarOwner::Standing(id), blow).expect("удар");

        // Assert
        let car = scene.car(id);
        assert!(near(vx + car.vx * OTHER_MASS, blow.across) && near(vy + car.vy * OTHER_MASS, blow.speed));
    }
}

#[test]
fn strike_any_hit_does_not_add_energy() {
    // Arrange
    let mut scene = Scene::new();
    let id = scene.put(standing());
    let mut player = CarState::default();

    // Act
    let ([vx, vy], _) = scene.ram_by(&mut player, CarOwner::Standing(id), Blow { side: 0.8, across: 4.0, speed: 12.0 }).expect("удар");

    // Assert
    let car = scene.car(id);
    let turning = |mass: f64, spin: f64| 1.3 * mass * spin * spin;
    let others = OTHER_MASS * (car.vx * car.vx + car.vy * car.vy) + turning(OTHER_MASS, car.spin);
    assert!(vx * vx + vy * vy + turning(1.0, player.yaw_rate) + others < 12.0 * 12.0 + 4.0 * 4.0);
}

#[test]
fn strike_slow_and_fast_bounces_only_from_fast() {
    for (speed, bounce) in [(0.8, 0.0), (10.0, 3.0)] {
        // Arrange
        let mut scene = Scene::new();
        let id = scene.put(standing());

        // Act
        let ([_, vy], _) = scene.ram(CarOwner::Standing(id), blow(speed)).expect("удар");

        // Assert
        assert!(near(scene.car(id).vy - vy, bounce));
    }
}

#[test]
fn strike_glancing_hit_limits_friction() {
    // Arrange
    let mut scene = Scene::new();
    let id = scene.put(standing());

    // Act
    let ([vx, vy], _) = scene.ram(CarOwner::Standing(id), Blow { across: 30.0, ..blow(5.0) }).expect("удар");

    // Assert
    assert!(near((30.0 - vx) / (5.0 - vy), 0.35));
}

#[test]
fn strike_off_center_spins_both_cars() {
    // Arrange
    let mut scene = Scene::new();
    let id = scene.put(standing());
    let mut player = CarState::default();

    // Act
    scene.ram_by(&mut player, CarOwner::Standing(id), Blow { side: 0.8, ..blow(12.0) });

    // Assert
    assert!(player.yaw_rate > 0.0 && scene.car(id).spin < 0.0);
}

#[test]
fn strike_player_spinning_fast_limits_spin() {
    // Arrange
    let mut scene = Scene::new();
    let id = scene.put(standing());
    let mut player = CarState { drive: DrivenCar { yaw_rate: 30.0, ..DrivenCar::default() }, ..CarState::default() };

    // Act
    scene.ram_by(&mut player, CarOwner::Standing(id), Blow { side: 0.8, ..blow(12.0) });

    // Assert
    assert_eq!(player.yaw_rate, 5.0);
}

#[test]
fn strike_from_side_rocks_players_body() {
    // Arrange
    let mut scene = Scene::new();
    let id = scene.put(StandingCar { x: 3.0, y: 0.0, ..standing() });
    let mut player = CarState::default();

    // Act
    scene.crash.strike(&mut scene.street, &mut player, CarOwner::Standing(id), [30.0, 0.0], [-1.0, 0.0], [1.0, 0.0]);

    // Assert
    assert_eq!(player.roll_speed, -0.6);
}

#[test]
fn strike_moving_away_changes_nothing() {
    // Arrange
    let mut scene = Scene::new();
    let id = scene.put(standing());

    // Act
    let result = scene.ram(CarOwner::Standing(id), blow(-5.0));

    // Assert
    assert_eq!(result, Some(([0.0, -5.0], 0.0)));
    assert_eq!((scene.car(id).vx, scene.car(id).vy, scene.events.len()), (0.0, 0.0, 0));
}

#[test]
fn strike_standing_car_twice_keeps_one_damaged_body() {
    // Arrange
    let mut scene = Scene::new();
    let id = scene.put(standing());

    // Act
    scene.ram(CarOwner::Standing(id), blow(10.0));
    let first = scene.body(id);
    scene.ram(CarOwner::Standing(id), blow(20.0));

    // Assert
    assert_eq!((scene.crash.bodies(), scene.street.standing.len()), (&[id][..], 1));
    assert!(first.damage == 10.0 && first.sway[1] < 0.0 && first.sway[5] > 0.0 && first.is_awake);
}

#[test]
fn strike_throws_more_wreckage_from_stronger_hit() {
    for (speed, bursts) in [(1.9, 0), (3.0, 2), (14.0, 3)] {
        // Arrange
        let mut scene = Scene::new();
        let id = scene.put(standing());

        // Act
        scene.ram(CarOwner::Standing(id), blow(speed));

        // Assert
        assert_eq!(scene.puffs().len(), bursts);
    }
}

#[test]
fn strike_strong_wreckage_matches_golden() {
    // Arrange
    let mut scene = Scene::new();
    let id = scene.put(standing());

    // Act
    scene.ram(CarOwner::Standing(id), Blow { speed: 11.0, side: 0.4, across: 3.0 });

    // Assert
    matches_golden("car/crash-wreckage", &scene.puffs().into_iter().map(emitted).collect());
}

#[test]
fn strike_driving_car_takes_it_from_traffic_with_its_speed() {
    // Arrange
    let mut scene = Scene::new();
    scene.street.traffic.insert(7, driving());

    // Act
    let (velocity, hit) = scene.ram(CarOwner::Traffic(7), blow(18.0)).expect("удар");

    // Assert
    let &[id] = scene.crash.bodies() else { panic!("одно тело") };
    let car = scene.car(id);
    assert_eq!((hit, scene.street.traffic.len()), (10.0, 0));
    assert!(scene.body(id).has_driver && car.vy > 8.0 && velocity[1] < 18.0);
    assert_eq!((car.color_seed, car.kind, car.x, car.y), (RED, Some(VehicleKind::Crossover), 0.0, 4.4));
}

#[test]
fn strike_driving_car_again_hits_same_body() {
    // Arrange
    let mut scene = Scene::new();
    scene.street.traffic.insert(7, driving());
    scene.ram(CarOwner::Traffic(7), blow(18.0));

    // Act
    let (_, hit) = scene.ram(CarOwner::Traffic(7), blow(30.0)).expect("удар");

    // Assert
    assert!(hit > 10.0 && scene.crash.bodies().len() == 1);
}

#[test]
fn strike_bus_convoy_or_weak_touch_leaves_traffic_alone() {
    let cases = [
        (TrafficCar { is_bus: true, ..driving() }, 20.0, true),
        (TrafficCar { is_in_convoy: true, ..driving() }, 20.0, true),
        (driving(), 9.1, true),
        (driving(), 9.3, false),
    ];
    for (car, speed, stays) in cases {
        // Arrange
        let mut scene = Scene::new();
        scene.street.traffic.insert(7, car);

        // Act
        let result = scene.ram(CarOwner::Traffic(7), blow(speed));

        // Assert
        assert_eq!((result.is_none(), scene.street.traffic.len() == 1, scene.crash.bodies().is_empty()), (stays, stays, stays));
    }
}

#[test]
fn strike_car_no_longer_on_street_is_ignored() {
    // Arrange
    let mut scene = Scene::new();

    // Act
    let results = [CarOwner::Traffic(7), CarOwner::Standing(CarId(3)), parked(0)].map(|owner| scene.ram(owner, blow(20.0)));

    // Assert
    assert_eq!((results, scene.crash.bodies().len(), scene.events.len()), ([None; 3], 0, 0));
}

#[test]
fn strike_parked_car_moves_it_from_parking_to_street() {
    // Arrange
    let mut scene = Scene::new();
    scene.street.parked = vec![Some([50.0, -60.0, PI, 1.25]), Some([0.0, -4.4, PI, RED])];

    // Act
    let (_, hit) = scene.ram(parked(1), blow(10.0)).expect("удар");

    // Assert
    let &[id] = scene.crash.bodies() else { panic!("одно тело") };
    let car = scene.car(id);
    assert_eq!((hit, car.x, car.y, car.yaw, car.color_seed, car.lit), (10.0, 0.0, 4.4, 0.0, RED, 0.0));
    assert!(car.vy > 0.0 && !scene.body(id).has_driver);
    assert_eq!((scene.street.parked[0].is_some(), scene.street.parked[1], scene.crash.version()), (true, None, 1));
}

#[test]
fn strike_parked_on_sidewalk_stands_higher() {
    // Arrange
    let mut scene = Scene::new();
    scene.street.parked = vec![Some([0.0, -4.4, 0.0, 0.5]), Some([9.0, -4.4, 0.0, 1.5])];

    // Act
    scene.ram(parked(0), blow(10.0));
    scene.ram(parked(1), blow(10.0));

    // Assert
    let &[road, sidewalk] = scene.crash.bodies() else { panic!("два тела") };
    assert!(near(scene.car(sidewalk).z - scene.car(road).z, 0.14) && scene.car(sidewalk).color_seed == 0.5);
}

#[test]
fn strike_same_parked_place_twice_keeps_one_body() {
    // Arrange
    let mut scene = Scene::new();
    scene.street.parked = vec![Some([0.0, -4.4, PI, RED])];

    // Act
    scene.ram(parked(0), blow(10.0));
    scene.ram(parked(0), blow(20.0));

    // Assert
    assert_eq!((scene.crash.bodies().len(), scene.crash.version()), (1, 1));
}

#[test]
fn step_parking_loaded_again_hides_moved_car_again() {
    // Arrange
    let mut scene = Scene::new();
    scene.street.parked = vec![Some([0.0, -4.4, PI, RED])];
    scene.ram(parked(0), blow(5.0));
    scene.street.parked = vec![Some([0.0, -4.4, PI, RED])];

    // Act
    scene.run(0.1);

    // Assert
    assert_eq!((scene.street.parked[0], scene.crash.version(), scene.crash.bodies().len()), (None, 2, 1));
}

#[test]
fn step_parking_unloaded_keeps_version() {
    // Arrange
    let mut scene = Scene::new();
    scene.street.parked = vec![Some([0.0, -4.4, PI, RED])];
    scene.ram(parked(0), blow(5.0));
    scene.street.parked.clear();

    // Act
    scene.run(0.1);

    // Assert
    assert_eq!(scene.crash.version(), 1);
}

#[test]
fn step_after_hit_slides_and_stops() {
    // Arrange
    let mut scene = Scene::new();
    let id = scene.put(standing());
    scene.ram(CarOwner::Standing(id), blow(12.0));

    // Act
    scene.run(8.0);

    // Assert
    let car = scene.car(id);
    assert!(car.y > 6.0);
    assert_eq!((scene.body(id).is_awake, car.vx, car.vy, car.spin), (false, 0.0, 0.0, 0.0));
}

#[test]
fn step_after_off_center_hit_matches_golden() {
    // Arrange
    let mut scene = Scene::new();
    scene.street.traffic.insert(7, TrafficCar { yaw: 0.5, ..driving() });
    scene.ram(CarOwner::Traffic(7), Blow { speed: 22.0, side: 0.7, across: 4.0 });
    let &[id] = scene.crash.bodies() else { panic!("одно тело") };
    let mut path = Vec::new();

    // Act
    for _ in 0..40 {
        scene.run(0.1);
        let (car, body) = (scene.car(id), scene.body(id));
        let motion = [car.x, car.y, car.z, car.yaw, car.vx, car.vy, car.spin, car.lit, f64::from(u8::from(body.is_awake))];
        path.push(json!([&motion[..], &body.sway[..]].concat()));
    }

    // Assert
    matches_golden("car/crash-slide", &Value::Array(path));
}

#[test]
fn step_wet_and_winter_road_slides_farther() {
    // Arrange
    let slide = |road: RoadGrip| {
        let mut scene = Scene { road, ..Scene::new() };
        let id = scene.put(standing());
        scene.ram(CarOwner::Standing(id), blow(12.0));
        scene.run(10.0);
        scene.car(id).y
    };

    // Act
    let (dry, wet) = (slide(RoadGrip::default()), slide(RoadGrip { wet: 1.0, winter: 0.0 }));
    let winter = slide(RoadGrip { wet: 0.0, winter: 1.0 });

    // Assert
    assert!(wet > dry + 0.5 && winter > dry + 0.5);
}

#[test]
fn step_sideways_slide_brakes_harder_than_rolling() {
    // Arrange
    let mut scene = Scene::new();
    let along = scene.put_moving(standing(), 0.0, 6.0);
    let across = scene.put_moving(StandingCar { x: 40.0, ..standing() }, 6.0, 0.0);

    // Act
    scene.run(0.5);

    // Assert
    assert!(scene.car(across).vx < scene.car(along).vy - 0.3);
}

#[test]
fn step_into_wall_stops_before_it_and_crunches() {
    // Arrange
    let mut scene = Scene::with_wall(0.0, 12.0, 1.0);
    let id = scene.put_moving(standing(), 0.0, 15.0);

    // Act
    scene.run(3.0);

    // Assert
    let car = scene.car(id);
    assert!(car.y + 2.2 < 11.2 && car.y > 4.4 && scene.puffs().len() > 3);
    assert!(scene.crunches()[0] > 8.0);
}

#[test]
fn step_soft_touch_of_wall_is_silent() {
    for (speed, crunches) in [(2.0, 1), (1.2, 0)] {
        // Arrange
        let mut scene = Scene::with_wall(0.0, 7.7, 1.0);
        scene.put_moving(standing(), 0.0, speed);

        // Act
        scene.run(0.2);

        // Assert
        assert_eq!(scene.crunches().len(), crunches);
    }
}

#[test]
fn step_wall_after_another_car_does_not_push_that_car_again() {
    // Arrange
    let mut scene = Scene::with_wall(60.0, 9.0, 1.0);
    let first = scene.put(standing());
    let touched = scene.put(StandingCar { y: 8.7, ..standing() });
    let last = scene.put(StandingCar { x: 60.0, ..standing() });
    scene.shove(first, 0.0, 6.0);
    scene.run(4.0);
    let place = (scene.car(touched).x, scene.car(touched).y);
    scene.shove(last, 0.0, 14.0);

    // Act
    scene.run(2.0);

    // Assert
    assert!(scene.car(touched).body.is_some() && scene.car(last).y < 6.0);
    assert_eq!((scene.car(touched).x, scene.car(touched).y), place);
}

#[test]
fn strike_stopped_car_moves_it_again() {
    // Arrange
    let mut scene = Scene::new();
    let id = scene.put_moving(standing(), 0.0, 0.0);
    scene.run(0.1);
    let (is_awake, y) = (scene.body(id).is_awake, scene.car(id).y);

    // Act
    scene.ram(CarOwner::Standing(id), blow(10.0));
    scene.run(0.5);

    // Assert
    assert!(!is_awake && scene.car(id).y > y + 0.5);
}

#[test]
fn step_deep_inside_wall_is_pushed_out_gradually() {
    // Arrange
    let mut scene = Scene::with_wall(0.0, 6.0, 3.0);
    let id = scene.put_moving(standing(), 0.0, 0.1);

    // Act
    scene.run(1.0 / 60.0);

    // Assert
    let y = scene.car(id).y;
    assert!((4.4 - 4.0 * 0.4..4.3).contains(&y));
}

#[test]
fn step_into_another_standing_car_pushes_it() {
    // Arrange
    let mut scene = Scene::new();
    let first = scene.put(standing());
    let second = scene.put(StandingCar { y: 10.0, ..standing() });
    scene.shove(first, 0.0, 14.0);

    // Act
    scene.run(3.0);

    // Assert
    let y = scene.car(second).y;
    assert!(y > 10.5 && scene.car(second).body.is_some() && y - scene.car(first).y > 3.5);
}

#[test]
fn step_into_driving_car_takes_it_and_into_bus_stops() {
    for (is_bus, left, bodies) in [(false, 0, 2), (true, 1, 1)] {
        // Arrange
        let mut scene = Scene::new();
        scene.street.traffic.insert(7, TrafficCar { y: 10.0, speed: 0.0, is_bus, ..driving() });
        let first = scene.put_moving(standing(), 0.0, 14.0);

        // Act
        scene.run(2.0);

        // Assert
        assert_eq!((scene.street.traffic.len(), scene.crash.bodies().len()), (left, bodies));
        assert!(!is_bus || scene.car(first).y < 6.0);
    }
}

#[test]
fn step_into_parked_car_moves_it_from_parking() {
    // Arrange
    let mut scene = Scene::new();
    scene.street.parked = vec![Some([0.0, -10.0, PI, RED])];
    scene.put_moving(standing(), 0.0, 14.0);

    // Act
    scene.run(2.0);

    // Assert
    assert_eq!((scene.street.parked[0], scene.crash.bodies().len()), (None, 2));
}

#[test]
fn step_while_body_moves_names_it_to_street() {
    // Arrange
    let mut scene = Scene::new();
    let id = scene.put_moving(standing(), 0.0, 5.0);

    // Act
    scene.run(0.1);

    // Assert
    assert!(!scene.street.moved.borrow().is_empty() && scene.street.moved.borrow().iter().all(|&moving| moving == Some(id)));
}

#[test]
fn step_many_touching_cars_stays_calm() {
    // Arrange
    let mut scene = Scene::new();
    let row: Vec<CarId> = (0..5).map(|i| scene.put(StandingCar { y: f64::from(i) * 4.3, ..standing() })).collect();
    scene.shove(row[0], 0.0, 10.0);

    // Act
    scene.run(10.0);

    // Assert
    let is_calm = |&id: &CarId| !scene.body(id).is_awake && hypot(&[scene.car(id).x, scene.car(id).y]) < 40.0;
    assert!(scene.crash.bodies().iter().all(is_calm));
}

#[test]
fn step_cliff_and_high_step_turn_car_back() {
    let grounds: [fn(f64, f64) -> Option<f64>; 2] = [|_, y| (y <= 6.0).then_some(0.0), |_, y| Some(if y > 6.0 { 2.0 } else { 0.0 })];
    for ground in grounds {
        // Arrange
        let mut scene = Scene::new();
        scene.street.ground = ground;
        let id = scene.put_moving(standing(), 0.0, 10.0);

        // Act
        scene.run(2.0);

        // Assert
        assert!(scene.car(id).y <= 6.0 && scene.car(id).z < 0.1);
    }
}

#[test]
fn step_low_curb_lifts_car() {
    // Arrange
    let mut scene = Scene::new();
    scene.street.ground = |_, y| Some(if y > 6.0 { 0.15 } else { 0.0 });
    let id = scene.put_moving(standing(), 0.0, 10.0);

    // Act
    scene.run(2.0);

    // Assert
    assert!(scene.car(id).y > 6.0 && scene.car(id).z.abs() < 0.01);
}

#[test]
fn step_people_in_front_are_thrown() {
    // Arrange
    let mut scene = Scene { crowd: Some(Crowd::of(&[false])), ..Scene::new() };
    scene.street.ground = |_, _| Some(1.0);
    scene.put_moving(StandingCar { z: 1.0 - 0.15, ..standing() }, 0.0, 10.0);

    // Act
    scene.run(1.0 / 60.0);

    // Assert
    let crowd = scene.crowd.expect("прохожие");
    let asked = crowd.asked.borrow();
    let (_, direction, force) = crowd.hits[0];
    assert_eq!((crowd.hits.len(), direction.to_array(), force), (3, [0.0, 0.25, -1.0], 2.0));
    assert_eq!(asked.iter().map(|(from, ..)| from.x).collect::<Vec<_>>(), [-0.9, 0.0, 0.9]);
    assert!(near(asked[0].0.y, 1.7) && near(asked[0].2, 2.1 + 10.0 / 60.0));
}

#[test]
fn step_slow_car_or_lying_person_hits_nobody() {
    let cases = [(vec![false], 2.9), (vec![true], 10.0), (vec![], 10.0)];
    for (people, speed) in cases {
        // Arrange
        let mut scene = Scene { crowd: Some(Crowd::of(&people)), ..Scene::new() };
        scene.put_moving(standing(), 0.0, speed);

        // Act
        scene.run(1.0 / 60.0);

        // Assert
        assert!(scene.crowd.expect("прохожие").hits.is_empty());
    }
}

#[test]
fn step_person_hit_force_stays_within_limits() {
    for (speed, force) in [(3.5, 1.2), (30.0, 4.0)] {
        // Arrange
        let mut scene = Scene { crowd: Some(Crowd::of(&[false])), ..Scene::new() };
        scene.put_moving(standing(), 0.0, speed);

        // Act
        scene.run(1.0 / 60.0);

        // Assert
        assert_eq!(scene.crowd.expect("прохожие").hits[0].2, force);
    }
}

#[test]
fn step_without_people_keeps_moving() {
    // Arrange
    let mut scene = Scene { crowd: None, ..Scene::new() };
    let id = scene.put_moving(standing(), 0.0, 10.0);

    // Act
    scene.run(1.0);

    // Assert
    assert!(scene.car(id).y > 8.0);
}

#[test]
fn step_heavy_damage_smokes_from_hood() {
    // Arrange
    let mut scene = Scene::new();
    let broken = scene.put(standing());
    let scratched = scene.put(StandingCar { x: 50.0, ..standing() });
    scene.ram(CarOwner::Standing(broken), blow(9.0));
    let mut player = CarState { x: 50.0, ..CarState::default() };
    scene.ram_by(&mut player, CarOwner::Standing(scratched), Blow { side: 50.0, ..blow(8.9) });
    scene.events.clear();

    // Act
    scene.run(2.0);

    // Assert
    let puffs = scene.puffs();
    assert!((17..=18).contains(&puffs.len()) && puffs.iter().all(|puff| puff.place.x.abs() < 5.0));
}

#[test]
fn step_driven_car_flashes_hazards_and_parked_stays_dark() {
    // Arrange
    let mut scene = Scene::new();
    scene.street.traffic.insert(7, driving());
    scene.street.parked = vec![Some([100.0, -4.4, PI, RED])];
    scene.ram(CarOwner::Traffic(7), blow(18.0));
    scene.ram(parked(0), blow(10.0));
    let &[driven, parked] = scene.crash.bodies() else { panic!("два тела") };
    let mut lights = Vec::new();

    // Act
    for _ in 0..60 {
        scene.run(1.0 / 60.0);
        lights.push(scene.car(driven).lit);
    }

    // Assert
    assert!(lights.contains(&1.0) && lights.contains(&7.0) && lights.iter().all(|light| [1.0, 7.0].contains(light)));
    assert_eq!(scene.car(parked).lit, 0.0);
}

#[test]
fn step_after_hit_sway_fades_within_limits() {
    // Arrange
    let mut scene = Scene::new();
    let id = scene.put(standing());
    scene.ram(CarOwner::Standing(id), Blow { speed: 25.0, side: 0.8, across: 10.0 });
    let farthest = |scene: &Scene| [0, 2, 4].map(|at: usize| scene.body(id).sway[at].abs()).into_iter().fold(0.0, f64::max);
    let mut most: f64 = 0.0;

    // Act
    for _ in 0..300 {
        scene.run(1.0 / 60.0);
        most = most.max(farthest(&scene));
    }

    // Assert
    assert!(most <= 0.11 && most > 0.02 && farthest(&scene) < 1e-3);
}

#[test]
fn step_far_car_is_forgotten() {
    // Arrange
    let mut scene = Scene::new();
    let near = scene.put_moving(StandingCar { y: 219.0, ..standing() }, 0.0, 0.0);
    let far = scene.put_moving(StandingCar { y: 221.0, ..standing() }, 0.0, 0.0);

    // Act
    scene.run(1.0 / 60.0);

    // Assert
    assert_eq!((scene.crash.bodies(), scene.street.standing.get(far)), (&[near][..], None));
}

#[test]
fn step_far_own_car_stays_on_street_without_body() {
    // Arrange
    let mut scene = Scene::new();
    let own = scene.put_moving(StandingCar { y: 300.0, ..standing() }, 0.0, 0.0);
    scene.street.own = Some(own);

    // Act
    scene.run(1.0 / 60.0);

    // Assert
    assert_eq!((scene.crash.bodies().len(), scene.car(own).body), (0, None));
}

#[test]
fn strike_forgotten_own_car_becomes_body_again() {
    // Arrange
    let mut scene = Scene::new();
    let own = scene.put_moving(StandingCar { y: 300.0, ..standing() }, 0.0, 0.0);
    scene.street.own = Some(own);
    scene.run(1.0 / 60.0);

    // Act
    scene.ram(CarOwner::Standing(own), blow(10.0));

    // Assert
    assert_eq!(scene.crash.bodies(), [own]);
}

#[test]
fn step_car_taken_from_street_is_forgotten_even_nearby() {
    // Arrange
    let mut scene = Scene::new();
    let id = scene.put_moving(standing(), 0.0, 0.0);
    scene.street.standing.remove(id);

    // Act
    scene.run(1.0 / 60.0);

    // Assert
    assert!(scene.crash.bodies().is_empty());
}

#[test]
fn step_more_than_forty_moved_cars_keeps_nearest() {
    for count in [40, 41] {
        // Arrange
        let mut scene = Scene::new();
        let place = |i: u32| StandingCar { x: f64::from(i % 7) * 10.0, y: 10.0 + f64::from(i) * 3.0, ..standing() };
        let cars: Vec<CarId> = (0..count).map(|i| scene.put(place(i))).collect();
        for &id in &cars {
            scene.shove(id, 0.0, 0.0);
        }

        // Act
        scene.run(1.0 / 60.0);

        // Assert
        assert_eq!(scene.crash.bodies(), &cars[..40]);
    }
}

#[test]
fn step_too_soon_waits_and_long_pause_moves_no_more_than_short_step() {
    // Arrange
    let mut scene = Scene::new();
    let id = scene.put_moving(standing(), 0.0, 10.0);
    scene.run(1.0 / 60.0);
    let before = scene.car(id).y;

    // Act
    scene.now += 3.0;
    scene.step();
    let soon = scene.car(id).y;
    scene.shove(id, 0.0, 10.0);
    scene.now += 5000.0;
    scene.step();

    // Assert
    assert_eq!(soon, before);
    assert!((scene.car(id).y - before - 0.5).abs() < 1e-6);
}

#[test]
fn block_inside_moved_car_pushes_to_nearest_side() {
    let cases = [
        (0.0, [0.5, 4.4], Some([1.25, 4.4])),
        (0.0, [-0.5, 4.4], Some([-1.25, 4.4])),
        (0.0, [0.0, 6.8], Some([0.0, 6.9])),
        (0.0, [0.0, 2.0], Some([0.0, 1.9])),
        (0.0, [0.0, 4.4], Some([1.25, 4.4])),
        (PI / 2.0, [1.0, 4.6], Some([1.0, 5.65])),
        (0.0, [1.3, 4.4], None),
        (0.0, [0.0, 1.8], None),
        (0.0, [30.0, 30.0], None),
    ];
    for (yaw, at, expected) in cases {
        // Arrange
        let mut scene = Scene::new();
        scene.put_moving(StandingCar { yaw, ..standing() }, 0.0, 0.0);

        // Act
        let place = scene.crash.block(&scene.street.standing, at);

        // Assert
        match (place, expected) {
            (Some(place), Some(expected)) => assert!(near(place[0], expected[0]) && near(place[1], expected[1]), "{place:?}"),
            (place, expected) => assert_eq!(place, expected),
        }
    }
}

#[test]
fn strike_anchored_car_stays_on_place() {
    // Arrange
    let mut scene = Scene::new();
    let id = scene.put(StandingCar { is_anchored: true, ..standing() });

    // Act
    let result = scene.ram(CarOwner::Standing(id), blow(12.0));

    // Assert
    assert_eq!((result, scene.car(id).y, scene.crash.bodies().len()), (None, 4.4, 0));
}

#[test]
fn clear_parked_car_stands_inside_parked_hides_only_that_one() {
    // Arrange
    let mut scene = Scene::new();
    scene.street.parked = vec![Some([10.0, -10.0, PI, RED]), Some([13.0, -10.0, PI, RED])];

    // Act
    scene.crash.clear_parked(&mut scene.street, &[StandingCar { x: 10.4, y: 11.0, is_anchored: true, ..standing() }]);

    // Assert
    assert_eq!(scene.street.parked.iter().map(Option::is_some).collect::<Vec<_>>(), [false, true]);
    assert_eq!(scene.crash.version(), 1);
}

#[test]
fn parked_place_in_tile_turns_into_city_axes() {
    // Act
    let place = ParkedPlace::in_tile([100.0, 200.0], [5.0, 7.0, PI, RED]);

    // Assert
    assert_eq!(place, ParkedPlace { x: 105.0, y: 193.0, yaw: 0.0, look: RED });
}

fn stranger() -> StandingCar {
    StandingCar { y: 4.4, z: -0.15, mass: 1.0, is_foreign: true, ..StandingCar::default() }
}

#[test]
fn strike_car_of_other_player_shares_speed_and_tells_owner() {
    // Arrange
    let mut scene = Scene::new();
    let id = scene.put(stranger());

    // Act
    let ([_, vy], hit) = scene.ram(CarOwner::Standing(id), blow(10.0)).expect("удар");

    // Assert
    let &[(own, foreign, push)] = &scene.street.told[..] else { panic!("один рассказ") };
    assert!(hit == 10.0 && near(vy, 3.5) && near(push.y, 6.5));
    assert_eq!((own, foreign, scene.crash.bodies().len()), (None, id, 0));
}

#[test]
fn strike_car_of_other_player_leaves_both_alone_when_told_or_driving_away() {
    for (vy, is_told) in [(12.0, false), (0.0, true)] {
        // Arrange
        let mut scene = Scene::new();
        scene.street.is_blow_told = is_told;
        let id = scene.put(StandingCar { vy, ..stranger() });

        // Act
        let result = scene.ram(CarOwner::Standing(id), blow(10.0));

        // Assert
        assert_eq!((result, scene.street.told.len()), (Some(([0.0, 10.0], 0.0)), 0));
    }
}

#[test]
fn step_own_body_hits_car_of_other_player_bounces_and_tells_owner() {
    // Arrange
    let mut scene = Scene::new();
    let foreign = scene.put(StandingCar { y: 6.0, ..stranger() });
    let body = StruckBody { is_awake: true, ..StruckBody::default() };
    let own = scene.put(StandingCar { z: -0.15, vy: 14.0, mass: 1.15, body: Some(body), ..StandingCar::default() });
    scene.crash.enlist(own);

    // Act
    scene.run(0.5);

    // Assert
    let (teller, told, push) = scene.street.told[0];
    assert!(scene.car(own).vy < 10.0 && scene.body(own).damage > 10.0 && push.y > 5.0);
    assert_eq!((teller, told, scene.car(foreign).y), (Some(own), foreign, 6.0));
}

#[test]
fn shove_standing_body_starts_moving() {
    // Arrange
    let mut scene = Scene::new();
    let id = scene.put(StandingCar { body: Some(StruckBody::default()), ..StandingCar::default() });

    // Act
    scene.crash.shove(&mut scene.street, id, Push { x: 0.0, y: 6.5, spin: 1.0 });

    // Assert
    let (car, body) = (scene.car(id), scene.body(id));
    assert!(body.is_awake && car.vy == 6.5 && car.spin == 1.0 && near(body.damage, 10.0));
}
