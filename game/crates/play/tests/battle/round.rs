use play::battle::is_allowed;
use play::battle::round::{BattleRound, Outcome, Ring};
use play::net::protocol::{Flight, Phase, Round, ServerMessage, Zone};
use shared::motion::PlayerMode;

use crate::support::{placed, ring, round_at, welcome};

fn round(phase: Phase) -> BattleRound {
    let data = Round {
        flight: Flight { x: -900.0, y: 0.0, height: 300.0, vx: 50.0, vy: 0.0, since: 1000.0, until: 11_000.0 },
        zone: Zone { stage: 1, from: ring(0.0, 0.0, 600.0), to: ring(100.0, 0.0, 200.0), since: 2000.0, until: 4000.0, harm: 2 },
        ..round_at(phase)
    };
    let mut round = BattleRound::default();
    round.receive(&welcome(5, false));
    round.receive(&ServerMessage::Round(data));
    round
}

#[test]
fn circle_before_during_and_after_shrinking_goes_from_one_to_another() {
    // Arrange
    let round = round(Phase::Fight);

    // Act
    let seen = [0.0, 3000.0, 9000.0].map(|now| round.circle(now).expect("бой идёт"));

    // Assert
    let ring = |x, radius| Ring { x, y: 0.0, radius };
    assert_eq!(seen, [ring(0.0, 600.0), ring(50.0, 400.0), ring(100.0, 200.0)]);
}

#[test]
fn outside_only_during_fight_compares_with_current_circle() {
    // Arrange
    let (fight, flight) = (round(Phase::Fight), round(Phase::Flight));
    let spot = [500.0, 0.0];

    // Act
    let answers = [fight.is_outside(spot, 0.0), fight.is_outside(spot, 4000.0), flight.is_outside(spot, 4000.0)];

    // Assert
    assert_eq!(answers, [false, true, false]);
}

#[test]
fn plane_during_flight_moves_along_its_line_and_waits_at_the_ends() {
    // Arrange
    let flight = round(Phase::Flight);

    // Act
    let line = [0.0, 3000.0, 99_000.0].map(|now| flight.plane(now).expect("самолёт летит").x);

    // Assert
    assert_eq!(line, [-900.0, -800.0, -400.0]);
    assert_eq!(round(Phase::Fight).plane(3000.0), None);
}

#[test]
fn welcome_after_finished_round_forgets_results() {
    // Arrange
    let mut round = round(Phase::Fight);
    round.receive(&placed(5, 3, 2));
    round.receive(&placed(8, 1, 4));
    let before = (round.result(), round.winner());

    // Act
    round.receive(&welcome(6, false));

    // Assert
    assert_eq!(before, (Some(Outcome { place: 3, kills: 2 }), Some(8)));
    assert_eq!((round.result(), round.winner(), round.phase()), (None, None, None));
}

#[test]
fn welcome_back_to_same_battle_keeps_round_and_results() {
    // Arrange
    let mut round = round(Phase::Fight);
    round.receive(&placed(8, 7, 1));

    // Act
    round.receive(&welcome(5, true));

    // Assert
    assert_eq!((round.phase(), round.is_out(8), round.own()), (Some(Phase::Fight), true, 5));
}

#[test]
fn allowed_city_actions_are_forbidden() {
    for action in ["metro", "colonnade", "jump", "search", "return", "finds", "events", "vehicle", "toString"] {
        // Act
        let allowed = is_allowed(action, None);

        // Assert
        assert!(!allowed, "{action}");
    }
}

#[test]
fn allowed_battle_actions_depend_on_mode() {
    // Act
    let allowed = [("car", PlayerMode::Walk), ("car", PlayerMode::Car), ("grapple", PlayerMode::Roof), ("walk", PlayerMode::Car)]
        .map(|(action, mode)| is_allowed(action, Some(mode)));
    let forbidden = [("car", PlayerMode::Plane), ("grapple", PlayerMode::Glide), ("walk", PlayerMode::Glide)]
        .map(|(action, mode)| is_allowed(action, Some(mode)));

    // Assert
    assert_eq!((allowed, forbidden), ([true; 4], [false; 3]));
}
