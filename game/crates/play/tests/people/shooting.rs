use std::f64::consts::PI;

use play::people::{Man, Target, Who};
use play::shots;
use render::particles::Puff;
use serde_json::{Value, json};
use shared::js::hypot;
use shared::people::Pose;
use world::people::clips::{Clip, HandSide};
use world::people::crowd::pedestrians::PedestrianKind;
use world::people::crowd::person::{Act, Following, Person, PersonId, Route, Stroll, WalkRoad};
use world::people::stage::Standing;

use crate::golden::matches_golden;
use crate::street::{EAST, NORTH, TestStreet, Wall, create_man, look, man_at};

const COP: Standing = Standing { x: 0.0, y: 10.0, yaw: PI, height: 0.0 };

#[track_caller]
fn near(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-6, "{actual} вместо {expected}");
}

/// Сбитый прохожий, который уже лежит.
fn lying_man() -> TestStreet {
    let mut street = TestStreet::new([create_man()]);
    street.shoot_down(0);
    street.advance(1.0);
    street
}

#[test]
fn trace_standing_man_returns_him_and_distance_to_body() {
    // Arrange
    let mut street = TestStreet::new([create_man()]);

    // Act
    let (target, distance) = street.trace([0.0, 1.5, 0.0], NORTH, 50.0).unwrap();

    // Assert
    assert_eq!((target.who, target.is_down), (street.who(0), false));
    near(distance, 9.73);
}

#[test]
fn trace_around_standing_man_hits_only_his_body() {
    for (name, from, hits) in [
        ("inside shoulder", [0.26, 1.5, 0.0], true),
        ("past shoulder", [0.28, 1.5, 0.0], false),
        ("top of head", [0.0, 1.96, 0.0], true),
        ("above head", [0.0, 1.98, 0.0], false),
        ("shin", [0.0, 0.18, 0.0], true),
        ("below feet", [0.0, 0.16, 0.0], false),
    ] {
        // Act
        let found = TestStreet::new([create_man()]).trace(from, NORTH, 50.0);

        // Assert
        assert_eq!(found.is_some(), hits, "{name}");
    }
}

#[test]
fn trace_past_man_misses() {
    let slope = hypot(&[1.0, 0.2]);
    for (name, y, from, dir, limit) in [
        ("beyond limit", 10.0, [0.0, 1.5, 0.0], NORTH, 9.7),
        ("behind shooter", -10.0, [0.0, 1.5, 0.0], NORTH, 50.0),
        ("straight down", 10.0, [0.0, 5.0, -10.0], [0.0, -1.0, 0.0], 50.0),
        ("falls short", 10.0, [0.0, 1.5, 0.0], [0.0, -0.2 / slope, -1.0 / slope], 50.0),
    ] {
        // Act
        let found = TestStreet::new([man_at(0.0, y)]).trace(from, dir, limit);

        // Assert
        assert_eq!(found, None, "{name}");
    }
}

#[test]
fn trace_from_inside_man_hits_at_zero_distance() {
    // Act
    let (_, distance) = TestStreet::new([create_man()]).trace([0.0, 1.5, -10.0], NORTH, 50.0).unwrap();

    // Assert
    assert_eq!(distance, 0.0);
}

#[test]
fn trace_two_men_in_line_returns_nearest() {
    // Arrange
    let mut street = TestStreet::new([man_at(0.0, 12.0), man_at(0.0, 6.0)]);

    // Act
    let (target, _) = street.trace([0.0, 1.5, 0.0], NORTH, 50.0).unwrap();

    // Assert
    assert_eq!(target.who, street.who(1));
}

#[test]
fn trace_by_height_follows_body_size() {
    let small = Person { look: Some(look(PedestrianKind::Guy, 0.8, Clip::Walk)), ..create_man() };
    for (name, man, heights) in [
        ("on step", Person { z: 2.0, ..create_man() }, [3.9, 2.1]),
        ("sitting", Person { is_sitting: true, ..create_man() }, [1.4, 1.5]),
        ("short adult", small, [1.6, 1.62]),
    ] {
        // Arrange
        let mut street = TestStreet::new([man]);

        // Act
        let found = heights.map(|height| street.trace([0.0, height, 0.0], NORTH, 50.0).is_some());

        // Assert
        assert_eq!(found, [true, false], "{name}");
    }
}

#[test]
fn trace_child_or_absent_man_passes_through() {
    let small = look(PedestrianKind::Guy, 0.79, Clip::Walk);
    for (name, man) in [
        ("kid", Person { is_kid: true, ..create_man() }),
        ("short", Person { height_scale: 0.79, ..create_man() }),
        ("short figure", Person { look: Some(small), ..create_man() }),
        ("hidden", Person { is_hidden: true, ..create_man() }),
        ("not placed yet", Person { x: f64::NAN, ..create_man() }),
    ] {
        // Act
        let found = TestStreet::new([man]).trace([0.0, 0.6, 0.0], NORTH, 50.0);

        // Assert
        assert_eq!(found, None, "{name}");
    }
}

#[test]
fn trace_cop_returns_him_and_distance() {
    // Arrange
    let mut street = TestStreet::new([]).with_cop(1.0, Standing { x: 31.0, y: 18.0, ..COP }, &Pose::default());

    // Act
    let (target, distance) = street.trace([31.0, 1.5, 0.0], NORTH, 50.0).unwrap();

    // Assert
    assert_eq!(target.who, Who::Man(Man::Cop(street.stage.person_id(0))));
    near(distance, 17.73);
}

#[test]
fn trace_absent_or_lying_cop_misses() {
    let lying = Pose { tilt: Some(-45.0), ..Pose::default() };
    let mut dismissed = TestStreet::new([]).with_cop(1.0, COP, &Pose::default());
    dismissed.stage.dismiss();
    for (name, mut street) in [
        ("dismissed", dismissed),
        ("small", TestStreet::new([]).with_cop(0.79, COP, &Pose::default())),
        ("lying", TestStreet::new([]).with_cop(1.0, COP, &lying)),
    ] {
        // Act
        let found = street.trace([0.0, 1.0, 0.0], NORTH, 50.0);

        // Assert
        assert_eq!(found, None, "{name}");
    }
}

#[test]
fn trace_far_stage_is_ignored() {
    for (y, hits) in [(199.0, true), (201.0, false)] {
        // Arrange
        let mut street = TestStreet::new([]).with_cop(1.0, Standing { y, ..COP }, &Pose::default());

        // Act
        let found = street.trace([0.0, 1.5, 0.0], NORTH, 300.0);

        // Assert
        assert_eq!(found.is_some(), hits);
    }
}

#[test]
fn trace_crouched_cop_is_lower() {
    // Arrange
    let crouched = Pose { dy: Some(-0.5), ..Pose::default() };
    let mut street = TestStreet::new([]).with_cop(1.0, COP, &crouched);

    // Act
    let found = [1.3, 1.4].map(|height| street.trace([0.0, height, 0.0], NORTH, 50.0).is_some());

    // Assert
    assert_eq!(found, [true, false]);
}

#[test]
fn trace_cop_on_high_ground_lifts_him() {
    // Arrange
    let mut street = TestStreet::new([]);
    street.ground.height = |_, _| Some(3.0);
    let mut street = street.with_cop(1.0, Standing { height: 3.0, ..COP }, &Pose::default());

    // Act
    let found = [2.9, 4.7].map(|height| street.trace([0.0, height, 0.0], NORTH, 50.0).is_some());

    // Assert
    assert_eq!(found, [false, true]);
}

#[test]
fn hit_standing_man_knocks_him_down() {
    // Act
    let street = lying_man();

    // Assert
    assert!(street.is_fallen(0));
    assert_eq!(street.man(0).fall, 90.0);
    assert_eq!(street.ground.moans, [0.5]);
}

#[test]
fn hit_from_sides_chooses_fall_direction() {
    let with_gait = |clip| Person { look: Some(look(PedestrianKind::Guy, 1.0, clip)), ..create_man() };
    for (name, man, fall) in [
        ("in back", create_man(), 90.0),
        ("in face", Person { yaw: Some(PI), ..create_man() }, -90.0),
        ("in back with pram", with_gait(Clip::PramWalk), -90.0),
        ("in face with cart", Person { yaw: Some(PI), ..with_gait(Clip::CartWalk) }, 90.0),
    ] {
        // Arrange
        let mut street = TestStreet::new([man]);

        // Act
        street.shoot_down(0);
        street.advance(1.0);

        // Assert
        assert_eq!(street.man(0).fall, fall, "{name}");
    }
}

#[test]
fn hit_pram_owner_running_in_panic_still_falls_backward() {
    // Arrange
    let pram = look(PedestrianKind::Guy, 1.0, Clip::PramWalk);
    let mut street = TestStreet::new([Person { look: Some(pram), ..create_man() }]);
    street.panic([0.0; 3]);

    // Act
    street.shoot_down(0);
    street.advance(1.0);

    // Assert
    assert_eq!(street.man(0).fall, -90.0);
}

#[test]
fn step_while_falling_tilts_as_before() {
    // Arrange
    let mut street = TestStreet::new([create_man()]);
    street.shoot_down_from(0, NORTH, 5.0);
    let mut path = Vec::new();

    // Act
    street.advance_with(0.6, 0.05, |street| {
        let man = street.man(0);
        path.push(json!([man.fall, man.hop_height, man.shove.speed[0], man.shove.speed[1]]));
    });

    // Assert
    matches_golden("people/falling", &Value::Array(path));
}

#[test]
fn trace_lying_man_hits_lying_body_only() {
    // Arrange
    let mut street = lying_man();

    // Act
    let (target, distance) = street.trace([-5.0, 0.3, -11.0], EAST, 50.0).unwrap();
    let (_, from_above) = street.trace([0.0, 3.0, -11.0], [0.0, -1.0, 0.0], 50.0).unwrap();

    // Assert
    assert_eq!((target.who, target.is_down), (street.who(0), true));
    near(distance, 4.73);
    near(from_above, 2.43);
    for (name, from, limit) in [
        ("where he stood", [-5.0, 1.5, -10.0], 50.0),
        ("behind feet", [-5.0, 0.3, -9.7], 50.0),
        ("past head", [-5.0, 0.3, -12.1], 50.0),
        ("over body", [-5.0, 0.6, -11.0], 50.0),
        ("behind shooter", [5.0, 0.3, -11.0], 50.0),
        ("beyond limit", [-5.0, 0.3, -11.0], 4.7),
    ] {
        assert_eq!(street.trace(from, EAST, limit), None, "{name}");
    }
}

#[test]
fn trace_while_man_is_falling_follows_his_body_as_before() {
    // Arrange
    let mut street = TestStreet::new([create_man()]);
    street.shoot_down(0);
    let mut seen = Vec::new();

    // Act
    street.advance_with(0.5, 0.05, |street| {
        let distances = [0.4, 0.9, 1.4, 1.8].map(|height| street.trace([0.0, height, 0.0], NORTH, 50.0).map(|(_, distance)| distance));
        seen.push(json!(distances));
    });

    // Assert
    matches_golden("people/falling-body", &Value::Array(seen));
}

#[test]
fn hit_first_shot_splatters_blood_as_before() {
    // Arrange
    let mut street = TestStreet::new([create_man()]);

    // Act
    street.shoot_down(0);

    // Assert
    let spots = street.ground.spots.iter();
    let spots =
        spots.map(|spot| json!({ "x": spot.x, "y": spot.y, "z": spot.z, "size": spot.size, "delay": spot.delay, "grow": spot.grow }));
    matches_golden("people/blood", &spots.collect());
}

#[test]
fn step_after_fall_spreads_one_pool_under_chest() {
    // Arrange
    let mut street = TestStreet::new([create_man()]);
    street.shoot_down(0);
    let before = street.ground.spots.len();

    // Act
    street.advance(3.0);

    // Assert
    assert_eq!(street.ground.spots.len(), before + 1);
    let pool = street.ground.spots.last().unwrap();
    near(pool.x, 0.0);
    near(pool.y, 0.17);
    near(pool.z, -10.0 - 0.62 * 1.8);
    assert!((0.95..1.3).contains(&pool.size));
    assert_eq!(pool.grow, 5.0);
}

fn emitted(puff: &Puff) -> Value {
    let Puff { count, place, velocity, spread, size, life, gravity, color: [r, g, b], alpha } = *puff;
    let [x, y, z] = place.to_array();
    let [vx, vy, vz] = velocity.to_array();
    json!(["DB.emit", count, x, y, z, vx, vy, vz, spread, size, life, gravity, r, g, b, alpha])
}

#[test]
fn step_after_hit_spurts_blood_for_short_time() {
    // Arrange
    let mut street = TestStreet::new([create_man()]);
    street.shoot_down(0);

    // Act
    street.advance_with(4.0, 0.1, |_| {});

    // Assert
    matches_golden("people/spurts", &street.ground.puffs.iter().map(emitted).collect());
}

#[test]
fn step_fallen_passenger_does_not_bleed() {
    // Arrange
    let mut street = TestStreet::new([Person { is_passenger: true, ..create_man() }]);
    street.shoot_down(0);
    let before = street.ground.spots.len();

    // Act
    street.advance(3.0);

    // Assert
    assert_eq!((street.ground.spots.len(), street.ground.puffs.len()), (before, 0));
}

#[test]
fn step_street_moves_lying_man_returns_him_to_place() {
    // Arrange
    let mut street = lying_man();

    // Act
    let man = street.man_mut(0);
    (man.x, man.y, man.yaw, man.act) = (3.0, 14.0, Some(1.0), None);
    street.advance(0.1);

    // Assert
    let man = street.man(0);
    assert_eq!((man.x, man.y, man.yaw, man.act), (0.0, 10.0, Some(0.0), Some(Act::new(Clip::Fear, f64::INFINITY))));
}

#[test]
fn hit_lying_man_pushes_him_along_shot_unless_wall() {
    let walls: [(Wall, f64); 2] = [(|_, _| false, 0.1), (|x, _| x > 0.05, 0.0)];
    for (wall, expected) in walls {
        // Arrange
        let mut street = TestStreet::new([create_man()]);
        street.ground.wall = wall;
        street.shoot_down(0);
        street.advance(1.0);
        let before = street.ground.spots.len();

        // Act
        street.shoot([-5.0, 0.3, -11.0], EAST, 5.0);
        street.advance(0.1);

        // Assert
        near(street.man(0).x, expected);
        near(street.man(0).y, 10.0);
        assert_eq!(street.ground.spots.len(), before + 3);
    }
}

#[test]
fn hit_second_pellet_of_same_shot_adds_force_without_blood() {
    // Arrange
    let mut street = TestStreet::new([create_man()]);
    street.shoot_down(0);
    let before = street.ground.spots.len();

    // Act
    let second = street.shoot_down(0);

    // Assert
    assert!(second.is_down);
    assert_eq!(street.man(0).shove.speed, [0.0, 4.0]);
    assert_eq!((street.ground.spots.len(), street.ground.moans.len()), (before, 1));
}

#[test]
fn hit_falling_man_later_adds_blood_after_pause() {
    for (pause, blood) in [(0.04, 0), (0.06, 3)] {
        // Arrange
        let mut street = TestStreet::new([create_man()]);
        street.shoot_down(0);
        let before = street.ground.spots.len();
        street.advance_with(pause, pause, |_| {});

        // Act
        street.shoot_down(0);

        // Assert
        assert_eq!(street.ground.spots.len(), before + blood);
    }
}

#[test]
fn hit_leader_of_group_frees_companions() {
    // Arrange
    let route = Route { segment: 3, along: 7.0, direction: -1.0, ..Route::new(WalkRoad::Street(0), false, 0, 0.0) };
    let leader = Person { route: Some(route), ..create_man() };
    let stranger = Person { hand: Some(HandSide::Left), ..man_at(4.0, 10.0) };
    let mut street = TestStreet::new([leader, Person { route: None, walk_speed: 0.0, ..man_at(2.0, 10.0) }, stranger]);
    let leader = street.crowd[0];
    let companion = street.man_mut(1);
    companion.following = Some(Following { leader, ..Following::NOBODY });
    (companion.mate, companion.hand) = (Some(leader), Some(HandSide::Left));

    // Act
    street.shoot_down(0);

    // Assert
    let companion = street.man(1);
    let route = companion.route.as_ref().unwrap();
    assert_eq!((&route.road, route.segment, route.along, route.side), (&WalkRoad::Street(0), 3, 7.0, 1.0));
    assert_eq!((companion.following, companion.mate, companion.hand), (None, None, None));
    assert!(companion.walk_speed > 3.0);
    assert_eq!(street.man(2).hand, Some(HandSide::Left));
}

#[test]
fn hit_companion_of_stroller_leaves_leader_without_pair() {
    // Arrange
    let stroll = Stroll { target: Some([5.0, 6.0]), blocked_time: 0.0 };
    let leader = Person { route: None, stroll, ..man_at(2.0, 10.0) };
    let mut street = TestStreet::new([leader, Person { route: None, ..create_man() }]);
    let [leader, companion] = [street.crowd[0], street.crowd[1]];
    street.man_mut(1).following = Some(Following { leader, ..Following::NOBODY });
    street.man_mut(0).mate = Some(companion);

    // Act
    street.shoot_down(1);

    // Assert
    assert_eq!(street.man(1).stroll.target, Some([5.0, 6.0]));
    assert_eq!(street.man(0).mate, None);
}

#[test]
fn break_group_gives_companion_walking_pace() {
    for (pace, expected) in [(1.4, 1.4), (0.0, 1.0)] {
        // Arrange
        let mut street = TestStreet::new([Person { walk_speed: pace, ..create_man() }, Person { walk_speed: 0.0, ..create_man() }]);
        let leader = street.crowd[0];
        street.man_mut(1).following = Some(Following { leader, ..Following::NOBODY });

        // Act
        play::people::break_group(&mut street.people, leader, &street.crowd);

        // Assert
        assert_eq!((street.man(1).walk_speed, street.man(1).following), (expected, None));
    }
}

#[test]
fn hit_cop_lays_him_down_and_keeps_lying() {
    // Arrange
    let place = Standing { height: 0.4, ..COP };
    let mut street = TestStreet::new([]).with_cop(1.0, place, &Pose::default());

    // Act
    street.shoot([0.0, 1.5, 0.0], NORTH, 2.0);
    street.advance(1.0);
    street.stage.show(0, place, &Pose { dy: Some(0.3), ..Pose::default() });

    // Assert
    let cop = &street.stage.people()[0];
    near(cop.pose.tilt.unwrap(), -90.0);
    near(cop.pose.dy.unwrap(), 0.13);
    let [x, y] = street.stage.world(cop.figure.x, cop.figure.z);
    near(x, 0.0);
    near(y, 10.4);
    near(cop.figure.y, 0.4);
}

#[test]
fn step_cop_falling_poses_as_before() {
    // Arrange
    let pose = Pose { tilt: Some(10.0), dy: Some(0.2), ..Pose::default() };
    let mut street = TestStreet::new([]).with_cop(1.0, COP, &pose);
    street.shoot([0.0, 1.5, 0.0], NORTH, 4.0);
    let mut path = Vec::new();

    // Act
    street.advance_with(0.6, 0.1, |street| {
        let cop = &street.stage.people()[0];
        let [x, y] = street.stage.world(cop.figure.x, cop.figure.z);
        let drawn = if path.is_empty() { vec![] } else { vec![x, cop.figure.y, 10.0 - y] };
        path.push(json!([cop.pose.tilt, cop.pose.dy, drawn]));
    });

    // Assert
    matches_golden("people/scene-falling", &Value::Array(path));
}

#[test]
fn trace_lying_cop_hits_body() {
    // Arrange
    let mut street = TestStreet::new([]).with_cop(1.0, COP, &Pose::default());
    street.shoot([0.0, 1.5, 0.0], NORTH, 2.0);
    street.advance(1.0);

    // Act
    let (target, _) = street.trace([-5.0, 0.13, -11.0], EAST, 50.0).unwrap();

    // Assert
    assert!(target.is_down);
}

#[test]
fn number_of_any_person_returns_same_person() {
    // Arrange
    let street = TestStreet::new([create_man()]).with_cop(1.0, COP, &Pose::default());
    let officer = play::people::Guest { id: 70_000, officer: 7, is_metal: true, is_seated: false };

    for who in [street.who(0), Who::Man(Man::Cop(street.stage.person_id(0))), Who::Player(officer), Who::Man(Man::Walker(PersonId::NOBODY))]
    {
        // Act
        let back = Who::from(shots::PersonId::from(who));

        // Assert
        assert_eq!(back, who);
    }
}

#[test]
fn target_for_shot_and_back_keeps_body() {
    // Arrange
    let mut street = TestStreet::new([create_man()]);
    let (target, _) = street.trace([0.0, 1.5, 0.0], NORTH, 50.0).unwrap();

    // Act
    let back = Target::from(&shots::Target::from(&target));

    // Assert
    assert_eq!(back, target);
}
