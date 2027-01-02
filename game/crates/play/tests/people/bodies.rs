use std::f64::consts::PI;

use shared::people::Pose;
use world::people::crowd::person::{Following, Person};
use world::people::stage::Standing;

use crate::street::{NORTH, TestStreet, create_man, man_at};

const LONG_STEP: f64 = 0.5;
const COP: Standing = Standing { x: 0.0, y: 10.0, yaw: PI, height: 0.0 };

fn knock_down(man: Person) -> TestStreet {
    let mut street = TestStreet::new([man]);
    street.shoot_down(0);
    street
}

#[test]
fn step_body_stays_while_young_or_seen() {
    for (name, [x, y], seconds, stays) in [
        ("in view under ninety seconds", [0.0, 10.0], 89.0, true),
        ("in view over ninety seconds", [0.0, 10.0], 91.0, false),
        ("behind player under forty seconds", [0.0, -10.0], 39.0, true),
        ("behind player over forty seconds", [0.0, -10.0], 41.0, false),
        ("just inside view distance", [0.0, 44.0], 41.0, true),
        ("beyond view distance", [0.0, 46.0], 41.0, false),
        ("at edge of view", [20.0, 10.0], 41.0, true),
        ("outside edge of view", [26.0, 10.0], 41.0, false),
    ] {
        // Arrange
        let mut street = knock_down(man_at(x, y));

        // Act
        street.advance_with(seconds, LONG_STEP, |_| {});

        // Assert
        assert_eq!((street.is_fallen(0), street.man(0).is_hidden), (stays, !stays), "{name}");
    }
}

#[test]
fn step_player_turns_away_from_old_body_it_disappears() {
    // Arrange
    let mut street = knock_down(create_man());
    street.advance_with(41.0, LONG_STEP, |_| {});

    // Act
    street.viewer[2] = PI;
    street.advance(1.0);

    // Assert
    assert!(street.man(0).is_hidden);
}

#[test]
fn step_walker_disappears_never_returns_to_route() {
    // Arrange
    let mut street = knock_down(man_at(0.0, -10.0));

    // Act
    street.advance_with(41.0, LONG_STEP, |_| {});

    // Assert
    assert_eq!(street.man(0).following, Some(Following::NOBODY));
}

#[test]
fn step_body_disappeared_is_no_longer_hit() {
    // Arrange
    let mut street = knock_down(man_at(0.0, -10.0));
    street.advance_with(41.0, LONG_STEP, |_| {});

    // Act
    let found = street.trace([0.0, 0.3, 15.0], NORTH, 50.0);

    // Assert
    assert_eq!(found, None);
}

#[test]
fn step_many_bodies_keeps_last_twenty() {
    for count in [20, 21] {
        // Arrange
        let mut street = TestStreet::new((0..count).map(|i| man_at(f64::from(i) * 2.0, 40.0)));

        // Act
        (0..count as usize).for_each(|number| {
            street.shoot_down(number);
        });
        street.advance(1.0);

        // Assert
        assert_eq!(street.town.fallen_count(), 20);
        assert!((0..count as usize).all(|number| street.man(number).is_hidden == (count == 21 && number == 0)));
    }
}

#[test]
fn step_body_left_crowd_is_forgotten_but_not_hidden() {
    // Arrange
    let mut street = knock_down(create_man());
    street.advance(1.0);
    let id = street.crowd[0];

    // Act
    street.crowd.clear();
    street.advance(0.1);

    // Assert
    assert_eq!(street.town.fallen_count(), 0);
    assert!(!street.people.get(id).unwrap().is_hidden);
}

#[test]
fn step_old_cop_body_is_buried_and_not_hit() {
    // Arrange
    let mut street = TestStreet::new([]).with_cop(1.0, COP, &Pose::default());
    street.shoot([0.0, 1.5, 0.0], NORTH, 2.0);

    // Act
    street.advance_with(91.0, LONG_STEP, |_| {});

    // Assert
    assert_eq!(street.stage.people()[0].pose.dy, Some(-5.0));
    assert!(street.town.is_cop_buried(&street.stage, 0));
    assert_eq!([0.2, 1.5].map(|height| street.trace([0.0, height, 0.0], NORTH, 50.0)), [None, None]);
}

#[test]
fn step_stage_dismissed_forgets_its_body() {
    // Arrange
    let mut street = TestStreet::new([]).with_cop(1.0, COP, &Pose::default());
    street.shoot([0.0, 1.5, 0.0], NORTH, 2.0);
    street.advance(1.0);

    // Act
    street.stage.dismiss();
    street.advance(0.1);

    // Assert
    assert_eq!(street.town.fallen_count(), 0);
}

#[test]
fn revive_fallen_cop_stands_and_can_be_hit_again() {
    // Arrange
    let mut street = TestStreet::new([]).with_cop(1.0, COP, &Pose::default());
    street.shoot([0.0, 1.5, 0.0], NORTH, 2.0);
    street.advance(1.0);

    // Act
    let was_down = street.town.is_cop_down(&street.stage, 0);
    street.town.revive(&mut street.stage, 0);
    street.stage.show(0, COP, &Pose::default());

    // Assert
    assert!(was_down && !street.town.is_cop_down(&street.stage, 0));
    assert!(street.trace([0.0, 1.5, 0.0], NORTH, 50.0).is_some_and(|(target, _)| !target.is_down));
}
