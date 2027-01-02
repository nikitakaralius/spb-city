use std::collections::HashSet;
use std::f64::consts::PI;

use play::battle::round::{Outcome, Ring};
use play::battle::story::passage::{invite_link, is_battle, other_side};
use play::battle::story::{Screen, ScreenFacts, camp_place, choose_screen, describe_table, format_clock, look_at, plural, way_back};
use play::net::protocol::{Phase, Reason, Round, Zone};
use shared::js::hypot;
use shared::motion::PlayerMode;

use crate::support::{matches_reference, round_at};

const PLAYING: ScreenFacts = ScreenFacts {
    is_ready: true,
    phase: Some(Phase::Fight),
    result: None,
    has_jumped: true,
    mode: PlayerMode::Walk,
    is_falling: false,
    waited: 0.0,
    is_seeking: false,
    refused: None,
    is_watching: false,
};
const OUT: ScreenFacts = ScreenFacts { result: Some(Outcome { place: 7, kills: 1 }), ..PLAYING };
const LOST: ScreenFacts = ScreenFacts { is_ready: false, ..PLAYING };

#[test]
fn choose_screen_by_everything_known() {
    let in_phase = |phase| ScreenFacts { phase: Some(phase), ..PLAYING };
    let won = Some(Outcome { place: 1, kills: 3 });
    for (facts, screen) in [
        (ScreenFacts { is_seeking: true, waited: 100.0, ..LOST }, Screen::Seek),
        (ScreenFacts { waited: 100.0, ..LOST }, Screen::Lost),
        (ScreenFacts { waited: 20_000.0, ..LOST }, Screen::Lost),
        (ScreenFacts { is_seeking: true, waited: 9000.0, ..LOST }, Screen::Offline),
        (ScreenFacts { waited: 60_000.0, ..LOST }, Screen::Offline),
        (ScreenFacts { refused: Some(Reason::Full), ..LOST }, Screen::Full),
        (ScreenFacts { refused: Some(Reason::Version), ..LOST }, Screen::Outdated),
        (ScreenFacts { phase: None, ..PLAYING }, Screen::Seek),
        (in_phase(Phase::Gathering), Screen::Gathering),
        (ScreenFacts { has_jumped: false, ..in_phase(Phase::Flight) }, Screen::Plane),
        (ScreenFacts { mode: PlayerMode::Glide, ..in_phase(Phase::Flight) }, Screen::Air),
        (ScreenFacts { mode: PlayerMode::Glide, ..PLAYING }, Screen::Air),
        (PLAYING, Screen::Fight),
        (ScreenFacts { is_falling: true, ..OUT }, Screen::Fall),
        (OUT, Screen::Defeat),
        (ScreenFacts { is_watching: true, ..OUT }, Screen::Watch),
        (ScreenFacts { is_watching: true, phase: Some(Phase::Over), ..OUT }, Screen::Over),
        (in_phase(Phase::Over), Screen::Over),
        (ScreenFacts { result: won, is_falling: true, ..in_phase(Phase::Over) }, Screen::Victory),
    ] {
        // Act
        let chosen = choose_screen(&facts);

        // Assert
        assert_eq!(chosen, screen, "{facts:?}");
    }
}

#[test]
fn format_clock_parts_of_second_and_past_rounds_up_and_stops_at_zero() {
    // Act
    let clocks = [61_001.0, 9000.0, 1.0, -500.0].map(format_clock);

    // Assert
    assert_eq!(clocks, ["1:02", "0:09", "0:01", "0:00"]);
}

#[test]
fn plural_teens_and_tens_follow_russian_rules() {
    // Act
    let forms = [1, 3, 5, 11, 12, 21, 22, 0].map(|count| plural(count, ["one", "few", "many"]));

    // Assert
    assert_eq!(forms, ["one", "few", "many", "many", "many", "one", "few", "many"]);
}

#[test]
fn way_back_circle_on_the_right_gives_distance_to_edge_and_turn_from_view() {
    // Act
    let way = way_back([0.0, 0.0], 0.0, &Ring { x: 100.0, y: 0.0, radius: 40.0 });

    // Assert
    assert_eq!((way.meters, way.turn), (60.0, PI / 2.0));
}

#[test]
fn camp_and_way_back_as_before() {
    matches_reference("camps", &["camps"], |_, digest, dice| {
        for id in 1..300 {
            let camp = Ring { x: dice.between(-500.0, 500.0), y: dice.between(-500.0, 500.0), radius: dice.between(10.0, 40.0) };
            let (wall, width) = (dice.between(-20.0, 20.0), dice.between(1.0, 12.0));
            let place = camp_place(&camp, id, |[x, _]| (x - camp.x - wall).abs() < width);
            let way = way_back(place, dice.between(-3.0, 3.0), &Ring { x: camp.x + 90.0, ..camp });
            digest.numbers(&[place[0], place[1], way.meters, way.turn]);
        }
    });
}

#[test]
fn camp_place_twenty_fighters_stand_apart_inside_the_camp() {
    // Arrange
    let camp = Ring { x: 50.0, y: -20.0, radius: 18.0 };

    // Act
    let places: Vec<[f64; 2]> = (1..=20).map(|id| camp_place(&camp, id, |_| false)).collect();

    // Assert
    assert!(places.iter().all(|&place| camp.away(place) <= camp.radius));
    let is_apart = |(index, a): (usize, &[f64; 2])| places[index + 1..].iter().all(|b| hypot(&[a[0] - b[0], a[1] - b[1]]) > 1.0);
    assert!(places.iter().enumerate().all(is_apart));
}

#[test]
fn camp_place_houses_along_the_street_keep_everyone_on_the_street() {
    // Arrange
    let camp = Ring { x: 100.0, y: 50.0, radius: 25.0 };
    let is_blocked = |[_, y]: [f64; 2]| (y - 50.0).abs() > 8.0;

    // Act
    let places: Vec<[f64; 2]> = (1..=20).map(|id| camp_place(&camp, id, is_blocked)).collect();

    // Assert
    assert!(places.iter().all(|&place| !is_blocked(place)));
    let different: HashSet<[i64; 2]> = places.iter().map(|place| place.map(|value| (value * 10.0).round() as i64)).collect();
    assert!(different.len() > 15);
}

#[test]
fn look_at_place_to_the_east_is_ninety_degrees() {
    // Act
    let yaw = look_at([0.0, 0.0], [5.0, 0.0]);

    // Assert
    assert_eq!(yaw, 90.0);
}

#[test]
fn describe_table_before_and_during_shrinking_counts_to_next_change() {
    // Arrange
    let calm = round_at(Phase::Fight);
    let data = Round { left: 9, zone: Zone { since: 5000.0, until: 20_000.0, ..calm.zone.clone() }, ..calm };

    // Act
    let values = [0.0, 10_000.0].map(|now| {
        let table = describe_table(Screen::Fight, &data, now, 2).expect("таблица видна");
        table.cells.into_iter().map(|cell| cell.value).collect::<Vec<_>>()
    });

    // Assert
    assert_eq!(values, [["9", "0:05", "2"], ["9", "0:10", "2"]]);
}

#[test]
fn other_side_there_and_back_keeps_other_parameters() {
    // Arrange
    let city = "https://game.test/?server=ws://a/play&x=1";

    // Act
    let battle = other_side(city);

    // Assert
    assert!(is_battle(&battle) && battle.contains("server=ws://a/play") && !is_battle(city));
    assert_eq!(other_side(&battle), city);
}

#[test]
fn invite_link_of_page_with_own_place_drops_only_place() {
    // Act
    let link = invite_link("https://game.test/?battle&at=1,2,3&x=1#top");

    // Assert
    assert_eq!(link, "https://game.test/?battle&x=1");
}
