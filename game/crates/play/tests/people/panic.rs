use std::f64::consts::PI;

use world::people::clips::Clip;
use world::people::crowd::pedestrians::PedestrianKind;
use world::people::crowd::person::{Following, Person, PersonId, Stroll};

use crate::street::{TestStreet, create_man, look, man_at};

const SHOT: [f64; 3] = [0.0; 3];

#[test]
fn panic_near_and_far_scares_only_near() {
    for (y, runs) in [(29.9, true), (30.1, false)] {
        // Arrange
        let mut street = TestStreet::new([man_at(0.0, y)]);

        // Act
        street.panic(SHOT);

        // Assert
        let man = street.man(0);
        assert_eq!(street.walk_clip(0), if runs { Clip::Run } else { Clip::Walk });
        assert_eq!((3.36..=5.04).contains(&man.walk_speed), runs);
        assert_eq!(man.act.map(|act| act.clip), runs.then_some(Clip::Fear));
    }
}

#[test]
fn hit_man_scares_neighbours() {
    // Arrange
    let mut street = TestStreet::new([create_man(), man_at(5.0, 10.0)]);

    // Act
    street.shoot_down(0);

    // Assert
    assert_eq!([street.walk_clip(1), street.walk_clip(0)], [Clip::Run, Clip::Walk]);
}

#[test]
fn panic_man_walking_toward_danger_turns_back() {
    for (yaw, direction) in [(PI, -1.0), (0.0, 1.0)] {
        // Arrange
        let mut street = TestStreet::new([Person { yaw: Some(yaw), ..create_man() }]);

        // Act
        street.panic(SHOT);

        // Assert
        assert_eq!(street.man(0).route.as_ref().unwrap().direction, direction);
    }
}

#[test]
fn panic_stroller_gets_target_away_from_danger() {
    // Arrange
    let stroll = Stroll { target: Some([0.0; 2]), blocked_time: 5.0 };
    let mut street = TestStreet::new([Person { route: None, stroll, ..man_at(6.0, 8.0) }]);

    // Act
    street.panic(SHOT);

    // Assert
    assert_eq!(street.man(0).stroll, Stroll { target: Some([21.0, 28.0]), blocked_time: 0.0 });
}

#[test]
fn panic_sitting_standing_or_companion_stays_calm() {
    let companion = Following { leader: PersonId::NOBODY, ..Following::NOBODY };
    for man in [
        Person { is_sitting: true, ..create_man() },
        Person { route: None, ..create_man() },
        Person { following: Some(companion), ..create_man() },
    ] {
        // Arrange
        let mut street = TestStreet::new([man]);

        // Act
        street.panic(SHOT);

        // Assert
        assert_eq!((street.man(0).walk_speed, street.walk_clip(0)), (1.2, Clip::Walk));
    }
}

#[test]
fn panic_child_runs_too() {
    // Arrange
    let mut street = TestStreet::new([Person { is_kid: true, ..create_man() }]);

    // Act
    street.panic(SHOT);

    // Assert
    assert_eq!(street.walk_clip(0), Clip::Run);
}

#[test]
fn panic_man_with_busy_hands_runs_with_own_gait() {
    // Arrange
    let busy = look(PedestrianKind::OfficeWorker, 1.0, Clip::BriskWalk);
    let mut street = TestStreet::new([Person { look: Some(busy), ..create_man() }]);

    // Act
    street.panic(SHOT);

    // Assert
    assert_eq!(street.walk_clip(0), Clip::BriskWalk);
    assert!(street.man(0).walk_speed > 3.0);
}

#[test]
fn panic_lying_man_does_not_run() {
    // Arrange
    let mut street = TestStreet::new([create_man()]);
    street.shoot_down(0);

    // Act
    street.panic(SHOT);

    // Assert
    assert_eq!((street.man(0).walk_speed, street.man(0).act.unwrap().ends_at), (1.2, f64::INFINITY));
}

#[test]
fn step_after_panic_returns_own_gait_in_time() {
    for (seconds, clip) in [(8.3, Clip::Run), (15.7, Clip::Walk)] {
        // Arrange
        let mut street = TestStreet::new([create_man()]);
        street.panic(SHOT);

        // Act
        street.advance_with(seconds, 0.1, |_| {});

        // Assert
        assert_eq!(street.walk_clip(0), clip);
        assert_eq!(street.man(0).walk_speed == 1.2, clip == Clip::Walk);
    }
}

#[test]
fn panic_twice_restores_original_pace() {
    // Arrange
    let mut street = TestStreet::new([create_man()]);
    street.panic(SHOT);
    street.advance(5.0);

    // Act
    street.panic(SHOT);
    street.advance(8.3);
    let during = street.walk_clip(0);
    street.advance(7.5);

    // Assert
    assert_eq!(during, Clip::Run);
    assert_eq!((street.man(0).walk_speed, street.walk_clip(0)), (1.2, Clip::Walk));
}

#[test]
fn step_game_clock_rewound_ends_panic() {
    // Arrange
    let mut street = TestStreet::new([create_man()]);
    street.panic(SHOT);

    // Act
    street.now = 0.0;
    street.step();

    // Assert
    assert_eq!(street.walk_clip(0), Clip::Walk);
}

#[test]
fn panic_man_waiting_stops_waiting() {
    // Arrange
    let mut street = TestStreet::new([Person { wait_time: 7.0, ..create_man() }]);

    // Act
    street.panic(SHOT);

    // Assert
    assert_eq!(street.man(0).wait_time, 0.0);
}

#[test]
fn hit_running_man_gets_own_pace_back() {
    // Arrange
    let mut street = TestStreet::new([create_man()]);
    street.panic(SHOT);

    // Act
    street.shoot_down(0);

    // Assert
    assert_eq!((street.man(0).walk_speed, street.walk_clip(0)), (1.2, Clip::Walk));
}
