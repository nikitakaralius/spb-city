use std::f64::consts::PI;

use play::people::DangerousCar;
use serde_json::{Value, json};
use world::people::clips::Clip;
use world::people::crowd::pedestrians::PedestrianKind;
use world::people::crowd::person::{Following, Person};

use crate::golden::matches_golden;
use crate::street::{STEP, TestStreet, Wall, child_at, look, man_at};

const CAR: DangerousCar = DangerousCar { x: 0.0, y: 0.0, yaw: 0.0, speed: 10.0, side_speed: 0.0 };

fn on_road(men: impl IntoIterator<Item = Person>, car: DangerousCar) -> TestStreet {
    TestStreet { car: Some(car), ..TestStreet::new(men) }
}

fn is_scared(street: &TestStreet, number: usize) -> bool {
    street.man(number).act.is_some_and(|act| act.clip == Clip::Fear)
}

#[test]
fn drive_at_man_he_leaves_car_path() {
    // Arrange
    let mut street = on_road([man_at(0.3, 25.0)], CAR);
    let mut closest = f64::INFINITY;

    // Act
    street.drive_with(4.0, |street| {
        let (man, car) = (street.man(0), street.car.unwrap());
        if (man.y - car.y).abs() < 2.45 {
            closest = closest.min((man.x - car.x).abs());
        }
    });

    // Assert
    assert!(closest > 1.2 && closest < 4.0, "прошла в {closest} м");
}

#[test]
fn drive_at_man_off_course_he_runs_to_his_side() {
    for x in [0.3, -0.3] {
        // Arrange
        let mut street = on_road([man_at(x, 15.0)], CAR);

        // Act
        street.drive(2.0);

        // Assert
        assert!(street.man(0).x * x > 0.0 && street.man(0).x.abs() > 1.2);
    }
}

#[test]
fn drive_near_wall_or_water_man_runs_where_he_can() {
    // Arrange
    let mut by_wall = on_road([man_at(0.3, 15.0)], CAR);
    by_wall.ground.wall = |x, _| x > 1.0;
    let mut by_water = on_road([man_at(0.3, 15.0)], CAR);
    by_water.ground.height = |x, _| (x <= 1.0).then_some(0.0);
    let mut between = on_road([man_at(0.3, 15.0)], CAR);
    between.ground.wall = |x, _| x.abs() > 0.5;

    // Act
    [&mut by_wall, &mut by_water, &mut between].into_iter().for_each(|street| street.drive(2.0));

    // Assert
    assert!(by_wall.man(0).x < -1.2);
    assert!(by_water.man(0).x < -1.2);
    assert!(between.man(0).x.abs() <= 0.5);
}

#[test]
fn drive_at_men_moves_them_as_before() {
    // Arrange
    let men = [(0.3, 25.0, 0.0), (-1.0, 32.0, 2.0), (1.2, 40.0, -1.0)];
    let men = men.map(|(x, y, yaw)| Person { yaw: Some(yaw), ..man_at(x, y) });
    let mut street = on_road(men, DangerousCar { yaw: 0.02, ..CAR });
    let mut path = Vec::new();

    // Act
    street.drive_with(5.0, |street| {
        let gait = |clip| match clip {
            Clip::Walk => "walk",
            Clip::Run => "run",
            _ => "другая",
        };
        path.push(json!([0, 1, 2].map(|i| (street.man(i).x, street.man(i).y, street.man(i).yaw, gait(street.walk_clip(i))))));
    });

    // Assert
    matches_golden("people/dodging", &path.into_iter().step_by(5).collect::<Value>());
}

#[test]
fn drive_diagonally_man_runs_across_course() {
    // Arrange
    let mut street = on_road([man_at(10.3, 9.7)], DangerousCar { yaw: PI / 4.0, ..CAR });

    // Act
    street.drive(2.0);

    // Assert
    assert!(street.man(0).x > 11.2 && street.man(0).y < 8.8);
}

#[test]
fn drive_at_child_reacts_only_to_real_threat() {
    let reach = 3.45 + 10.0 * 1.7;
    for (name, child, car, reacts) in [
        ("inside notice distance", child_at(0.3, reach - 0.6), CAR, true),
        ("outside notice distance", child_at(0.3, reach + 0.1), CAR, false),
        ("just aside", child_at(1.5, 10.0), CAR, true),
        ("further aside", child_at(1.7, 10.0), CAR, false),
        ("very fast at 59", child_at(0.0, 59.0), DangerousCar { speed: 50.0, ..CAR }, true),
        ("very fast at 61", child_at(0.0, 61.0), DangerousCar { speed: 50.0, ..CAR }, false),
        ("reversing", child_at(0.0, -10.0), DangerousCar { speed: -10.0, ..CAR }, true),
        ("sliding sideways", child_at(0.0, 10.0), DangerousCar { yaw: -PI / 2.0, speed: 0.0, side_speed: 10.0, ..CAR }, true),
        ("driving away", child_at(0.0, -10.0), CAR, false),
    ] {
        // Arrange
        let mut street = on_road([child], car);

        // Act
        street.advance(STEP);

        // Assert
        assert_eq!(is_scared(&street, 0), reacts, "{name}");
    }
}

#[test]
fn drive_leader_of_group_aside_reacts_earlier() {
    // Arrange
    let mut street = on_road([child_at(2.2, 10.0), child_at(0.0, 10.0)], CAR);
    let leader = street.crowd[0];
    street.man_mut(1).following = Some(Following { leader, ..Following::NOBODY });

    // Act
    street.advance(STEP);

    // Assert
    assert_eq!([is_scared(&street, 0), is_scared(&street, 1)], [true, false]);
}

#[test]
fn drive_adult_reacts_with_delay() {
    // Arrange
    let mut street = on_road([man_at(0.3, 10.0)], CAR);

    // Act
    street.advance_with(0.06, 0.02, |_| {});
    let early = is_scared(&street, 0);
    street.advance_with(0.46, 0.02, |_| {});

    // Assert
    assert_eq!([early, is_scared(&street, 0)], [false, true]);
}

#[test]
fn drive_at_sitting_hidden_or_lying_man_leaves_him_in_place() {
    // Arrange
    let man = || man_at(0.3, 10.0);
    let sitting = on_road([Person { is_sitting: true, ..man() }], CAR);
    let hidden = on_road([Person { is_hidden: true, ..man() }], CAR);
    let mut lying = on_road([man()], CAR);
    lying.shoot_down(0);

    for mut street in [sitting, hidden, lying] {
        // Act
        street.drive(2.0);

        // Assert
        assert_eq!([street.man(0).x, street.man(0).y], [0.3, 10.0]);
    }
}

#[test]
fn drive_car_passed_man_returns_to_own_gait() {
    // Arrange
    let mut street = on_road([man_at(0.3, 20.0)], CAR);
    let mut has_run = false;

    // Act
    street.drive_with(5.0, |street| has_run |= street.walk_clip(0) == Clip::Run);

    // Assert
    assert!(has_run);
    assert_eq!(street.walk_clip(0), Clip::Walk);
}

#[test]
fn drive_man_dodged_aside_stands_scared_while_car_passes() {
    // Arrange
    let mut street = on_road([child_at(1.5, 25.0)], CAR);

    // Act
    street.drive(1.9);
    let x = street.man(0).x;
    street.advance(STEP);

    // Assert
    assert!((street.man(0).x - x).abs() < 0.01);
    assert!(street.man(0).act.unwrap().ends_at > street.now);
}

#[test]
fn step_player_leaves_car_man_stops_dodging() {
    // Arrange
    let mut street = on_road([child_at(0.3, 20.0)], CAR);
    street.drive(0.7);
    let during = street.walk_clip(0);

    // Act
    street.car = None;
    street.advance(0.1);
    let x = street.man(0).x;
    street.advance(1.0);

    // Assert
    assert_eq!([during, street.walk_clip(0)], [Clip::Run, Clip::Walk]);
    assert_eq!(street.man(0).x, x);
}

#[test]
fn panic_during_dodge_restores_original_gait_later() {
    // Arrange
    let mut street = on_road([child_at(0.3, 20.0)], CAR);
    street.drive(0.7);

    // Act
    street.panic([0.0, 0.0, -10.0]);
    street.car = None;
    street.advance(1.0);
    let during = street.walk_clip(0);
    street.advance(16.0);

    // Assert
    assert_eq!([during, street.walk_clip(0)], [Clip::Run, Clip::Walk]);
}

#[test]
fn drive_dodging_man_leaves_crowd_gets_own_gait_back() {
    // Arrange
    let mut street = on_road([child_at(0.3, 20.0)], CAR);
    street.drive(0.7);
    let id = street.crowd.remove(0);

    // Act
    street.advance(STEP);

    // Assert
    assert_eq!(street.people.get(id).unwrap().look.unwrap().walk_clip, Clip::Walk);
}

#[test]
fn park_on_man_pushes_him_out_of_car() {
    // Arrange
    let mut street = on_road([man_at(0.5, 1.0)], DangerousCar { speed: 0.0, ..CAR });

    // Act
    street.advance(3.0);

    // Assert
    let man = street.man(0);
    assert!(man.x > 1.19 && man.x < 1.3 && man.y > 1.0, "{} {}", man.x, man.y);
}

#[test]
fn park_near_man_does_not_move_him() {
    for [x, y] in [[1.3, 0.0], [0.0, 2.5]] {
        // Arrange
        let mut street = on_road([man_at(x, y)], DangerousCar { speed: 0.4, ..CAR });

        // Act
        street.advance(1.0);

        // Assert
        assert_eq!([street.man(0).x, street.man(0).y], [x, y]);
    }
}

#[test]
fn step_game_paused_does_not_move_man() {
    // Arrange
    let mut street = on_road([man_at(0.5, 1.0)], DangerousCar { speed: 0.0, ..CAR });
    street.step();
    let before = [street.man(0).x, street.man(0).y];

    // Act
    street.step();

    // Assert
    assert_eq!([street.man(0).x, street.man(0).y], before);
}

#[test]
fn step_long_freeze_moves_man_by_short_step_only() {
    // Arrange
    let mut street = on_road([man_at(0.5, 1.0)], DangerousCar { speed: 0.0, ..CAR });

    // Act
    street.advance_with(5.0, 5.0, |_| {});

    // Assert
    assert!((street.man(0).x - 0.63).abs() < 1e-6);
}

#[test]
fn drive_wall_across_escape_man_slides_along_it() {
    let walls: [(Wall, bool); 2] = [(|x, y| y < 9.5 || x < 9.5, true), (|x, y| x > 10.5 || y > 10.5, false)];
    for (wall, is_along_x) in walls {
        // Arrange
        let mut street = on_road([man_at(10.3, 9.7)], DangerousCar { yaw: PI / 4.0, ..CAR });
        street.ground.wall = wall;

        // Act
        street.drive(1.5);

        // Assert
        let man = street.man(0);
        let passed = if is_along_x { man.x - 10.3 } else { man.y - 9.7 };
        assert!(passed.abs() > 1.0, "{} {}", man.x, man.y);
        assert!(!wall(man.x, man.y));
    }
}

#[test]
fn drive_slow_car_at_man_he_steps_aside_without_rush() {
    // Arrange
    let mut street = on_road([child_at(0.3, 4.0)], DangerousCar { speed: 1.0, ..CAR });
    let (mut fastest, mut x) = (0f64, 0.3);

    // Act
    street.drive_with(2.0, |street| {
        fastest = fastest.max((street.man(0).x - x) * 30.0);
        x = street.man(0).x;
    });

    // Assert
    assert!(fastest > 1.9 && fastest < 2.2, "{fastest}");
}

#[test]
fn drive_at_man_with_busy_hands_keeps_his_gait() {
    // Arrange
    let busy = look(PedestrianKind::OfficeWorker, 1.0, Clip::BriskWalk);
    let mut street = on_road([Person { look: Some(busy), ..child_at(0.3, 20.0) }], CAR);

    // Act
    street.drive(0.7);

    // Assert
    assert!(street.man(0).x > 1.0);
    assert_eq!(street.walk_clip(0), Clip::BriskWalk);
}

#[test]
fn drive_at_man_keeps_him_looking_at_player() {
    // Arrange
    let mut street = on_road([child_at(0.3, 20.0)], CAR);

    // Act
    street.drive(0.5);

    // Assert
    assert!(street.man(0).gaze.is_at_player_until > street.now + 1.4);
}

#[test]
fn hit_dodging_man_gets_own_gait_back() {
    // Arrange
    let mut street = on_road([man_at(0.3, 20.0)], CAR);
    street.drive(1.2);
    let during = street.walk_clip(0);

    // Act
    street.shoot_down(0);

    // Assert
    assert_eq!([during, street.walk_clip(0)], [Clip::Run, Clip::Walk]);
}
