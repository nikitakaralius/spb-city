use std::f64::consts::PI;

use play::battle::round::{BattleRound, Ring};
use play::battle::zone::{ZoneView, flight_ends, is_cold, mini_place, nearest_inside, next_circle, wall_circle, way_inside};
use play::net::protocol::{Flight, Phase, Round, ServerMessage, Zone};

use crate::support::{OWN, placed, ring, round_at, welcome};

const CIRCLE: Ring = Ring { x: 100.0, y: 0.0, radius: 50.0 };

fn round(phase: Phase, radius: f32) -> BattleRound {
    let zone = Zone { stage: 1, from: ring(100.0, 0.0, 50.0), to: ring(100.0, 0.0, radius), since: 1e4, until: 2e4, harm: 1 };
    let mut round = BattleRound::default();
    round.receive(&welcome(OWN, false));
    round.receive(&ServerMessage::Round(Round { zone, ..round_at(phase) }));
    round
}

#[test]
fn nearest_inside_goes_to_the_edge_or_stays() {
    // Act
    let places = [[0.0, 0.0], [90.0, 5.0]].map(|player| nearest_inside(player, &CIRCLE));

    // Assert
    assert_eq!(places, [[50.0, 0.0], [90.0, 5.0]]);
}

#[test]
fn way_inside_leads_to_the_edge_or_nowhere() {
    // Act
    let ways = [[0.0, 0.0], [90.0, 5.0]].map(|player| way_inside(player, &CIRCLE));

    // Assert
    assert_eq!(ways, [Some([50.0, 0.0]), None]);
}

#[test]
fn next_circle_already_reached_is_none() {
    // Act
    let answers = [round(Phase::Fight, 20.0), round(Phase::Fight, 50.0), BattleRound::default()].map(|round| next_circle(&round, 0.0));

    // Assert
    assert_eq!(answers, [Some(Ring { radius: 20.0, ..CIRCLE }), None, None]);
}

#[test]
fn mini_place_looking_east_puts_east_up_and_does_not_pull_far_points() {
    // Act
    let place = mini_place([10.0, 0.0], PI / 2.0, 2.0, [1010.0, 0.0]).map(f64::round);

    // Assert
    assert_eq!(place, [0.0, -2000.0]);
}

#[test]
fn flight_ends_by_time_and_speed_give_start_and_finish() {
    // Arrange
    let flight = Flight { x: -900.0, y: 10.0, height: 0.0, vx: 50.0, vy: -1.0, since: 1000.0, until: 11_000.0 };

    // Act
    let ends = flight_ends(&flight);

    // Assert
    assert_eq!(ends, [[-900.0, 10.0], [-400.0, 0.0]]);
}

#[test]
fn view_of_fighter_outside_next_circle_shows_way_and_of_defeated_does_not() {
    // Arrange
    let mut round = round(Phase::Fight, 20.0);
    let view = |round: &BattleRound| ZoneView::new(round, [60.0, 0.0], 0.0, 0.0).expect("бой идёт").way;

    // Act
    let before = view(&round);
    round.receive(&placed(OWN, 4, 0));

    // Assert
    assert_eq!((before, view(&round)), (Some([80.0, 0.0]), None));
}

#[test]
fn gathering_has_no_wall_and_fight_is_cold_outside() {
    // Arrange
    let (gathering, fight) = (round(Phase::Gathering, 20.0), round(Phase::Fight, 20.0));

    // Act
    let walls = [wall_circle(&gathering, 0.0), wall_circle(&fight, 0.0)];
    let cold = [is_cold(&gathering, [0.0; 2], 0.0), is_cold(&fight, [0.0; 2], 0.0), is_cold(&fight, [100.0, 0.0], 0.0)];

    // Assert
    assert_eq!((walls, cold), ([None, Some(CIRCLE)], [false, true, false]));
}
