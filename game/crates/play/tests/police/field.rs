use play::police::field::{Field, is_standable};
use play::police::wanted::LastSeen;
use serde_json::json;
use shared::random::SeededRandom;

use crate::golden::matches_golden;
use crate::town::{Town, Wall, wall};

const GOAL: LastSeen = LastSeen { x: 0.75, y: 0.75, height: 0.0 };
const WALL: Wall = wall(6.0, 9.0, -15.0, 15.0);
const ROOM: [Wall; 4] = [wall(-9.0, 9.0, 6.0, 9.0), wall(-9.0, 9.0, -9.0, -6.0), wall(-9.0, -6.0, -9.0, 9.0), wall(6.0, 9.0, -9.0, 9.0)];

fn ready_field(town: &Town) -> Field {
    let mut field = Field::default();
    field.step(town, GOAL, 1.0);
    field
}

#[test]
fn standable_building_post_or_no_ground_is_false() {
    let taken = [
        Town { solid: Box::new(|_, _| true), ..Town::default() },
        Town { floor: Box::new(|_, _, _| None), ..Town::default() },
        Town::with_walls(&[wall(-9.0, 9.0, -9.0, 9.0)]),
    ];
    assert!(taken.iter().all(|town| !is_standable(town, 1.0, 2.0, 0.0)) && is_standable(&Town::default(), 1.0, 2.0, 0.0));
}

#[test]
fn distance_by_grid_is_length_of_walk() {
    // Arrange
    let (open, closed) = (Town::default(), Town::with_walls(&ROOM));

    // Act
    let (field, room) = (ready_field(&open), ready_field(&closed));

    // Assert
    assert_eq!(field.distance(0.75, 0.75), 0.0);
    assert!((field.distance(15.75, 0.75) - 15.0).abs() < 0.01 && (field.distance(15.75, 15.75) - 15.0 * 1.414).abs() < 0.01);
    assert_eq!([field.distance(65.0, 0.0), room.distance(20.0, 0.0), room.distance(7.5, 0.0)], [f64::INFINITY; 3]);
    assert_eq!(
        (field.toward(&open, 15.75, 0.75), field.toward(&open, 0.75, 0.75), room.toward(&closed, 20.0, 0.0)),
        (Some([8.25, 0.75]), None, None)
    );
}

#[test]
fn toward_followed_around_wall_matches_recording() {
    // Arrange
    let town = Town::with_walls(&[WALL]);
    let field = ready_field(&town);

    // Act
    let path: Vec<[f64; 2]> = std::iter::successors(Some([12.75, 0.75]), |&[x, y]| field.toward(&town, x, y)).collect();

    // Assert
    matches_golden("police/field-path", &json!(path));
}

#[test]
fn distance_town_with_several_houses_matches_recording() {
    // Arrange
    let field = ready_field(&Town::with_walls(&[WALL, wall(-30.0, -12.0, 9.0, 24.0), wall(-18.0, 6.0, -27.0, -21.0)]));
    let place = |index: i32| f64::from((index - 10) * 6) + 0.3;
    let shown = |length: f64| if length.is_finite() { json!(length) } else { json!("Infinity") };

    // Act
    let distances: Vec<Vec<_>> =
        (0..21).map(|row| (0..21).map(|column| shown(field.distance(place(column), place(row)))).collect()).collect();

    // Assert
    matches_golden("police/field-distances", &json!(distances));
}

#[test]
fn step_goal_moved_rebuilds_only_when_far_and_old() {
    // Arrange
    let town = Town::default();
    let mut field = ready_field(&town);

    // Act
    field.step(&town, LastSeen { x: 3.7, ..GOAL }, 0.6);
    let near = field.distance(0.75, 0.75);
    field.step(&town, LastSeen { x: 6.75, ..GOAL }, 0.05);
    let early = field.distance(0.75, 0.75);
    field.step(&town, LastSeen { x: 6.75, ..GOAL }, 0.2);

    // Assert
    assert_eq!([near, early, field.distance(0.75, 0.75)], [0.0, 0.0, 6.0]);
}

#[test]
fn step_slow_computer_spreads_work_over_frames() {
    // Arrange
    let town = Town { clock_step: 0.5, ..Town::default() };
    let mut field = Field::default();

    // Act
    let steps = (1..1000).find(|_| {
        field.step(&town, GOAL, 0.016);
        field.is_ready()
    });

    // Assert
    assert!(steps.is_some_and(|steps| steps > 10), "{steps:?}");
    assert!((field.distance(15.75, 0.75) - 15.0).abs() < 0.01);
}

#[test]
fn step_same_place_again_does_not_ask_town() {
    // Arrange
    let town = Town::default();
    let mut field = ready_field(&town);
    let first = town.asked.get();
    field.reset();

    // Act
    field.step(&town, GOAL, 0.01);

    // Assert
    assert!(first > 5000 && field.is_ready());
    assert_eq!(town.asked.get(), first);
}

#[test]
fn sample_near_and_far_returns_places_inside_range() {
    // Arrange
    let mut random = SeededRandom::new(1);
    let (field, room) = (ready_field(&Town::with_walls(&[WALL])), ready_field(&Town::with_walls(&ROOM)));

    // Act
    let lengths: Vec<f64> = (0..50).filter_map(|_| field.sample(26.0, 58.0, &mut random)).map(|[x, y]| field.distance(x, y)).collect();

    // Assert
    assert!(lengths.len() == 50 && lengths.iter().all(|length| (26.0..=58.0).contains(length)));
    assert_eq!(room.sample(26.0, 58.0, &mut random), None);
}
