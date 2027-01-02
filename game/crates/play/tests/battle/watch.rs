use std::collections::HashSet;

use play::battle::story::{Crowd, RideSpot, Watch};
use play::net::peers::Mark;
use play::net::protocol::{Mode, PlayerId};

use crate::support::mark;

const HERE: [f64; 2] = [0.0, 0.0];

struct Stand {
    watch: Watch,
    marks: Vec<Mark>,
    out: HashSet<PlayerId>,
}

impl Stand {
    fn new() -> Self {
        let near = |id, x, yaw, height| Mark { yaw: Some(yaw), height: Some(height), ..mark(id, x, Mode::Walk) };
        let marks = vec![near(2, 10.0, 1.0, 5.0), near(3, 50.0, 2.0, 6.0), mark(4, 900.0, Mode::Car)];
        Self { watch: Watch::default(), marks, out: HashSet::new() }
    }

    fn with(&mut self, act: impl FnOnce(&mut Watch, &Crowd)) -> Option<PlayerId> {
        act(&mut self.watch, &Crowd { marks: &self.marks, is_out: &|id| self.out.contains(&id) });
        self.watch.target()
    }

    fn begin(&mut self, killer: Option<PlayerId>, from: [f64; 2]) -> Option<PlayerId> {
        self.with(|watch, crowd| watch.begin(killer, from, crowd))
    }

    fn step(&mut self, now: f64) -> Option<PlayerId> {
        self.with(|watch, crowd| watch.step(now, crowd))
    }

    fn place(&self) -> RideSpot {
        self.watch.place(&|_, _| Some(3.0)).expect("есть за кем смотреть")
    }
}

#[test]
fn begin_watches_killer_or_nearest() {
    // Act
    let targets = [Some(3), None].map(|killer| Stand::new().begin(killer, HERE));

    // Assert
    assert_eq!(targets, [Some(3), Some(2)]);
}

#[test]
fn turn_both_ways_goes_around_the_alive() {
    // Arrange
    let mut stand = Stand::new();
    stand.begin(Some(2), HERE);

    // Act
    let seen = [1, 1, 1, -1].map(|side| stand.with(|watch, crowd| watch.turn(side, crowd)));

    // Assert
    assert_eq!(seen, [Some(3), Some(4), Some(2), Some(4)]);
}

#[test]
fn step_target_is_killed_moves_to_its_killer_after_pause() {
    // Arrange
    let mut stand = Stand::new();
    stand.begin(Some(2), HERE);
    stand.out.insert(2);
    stand.watch.note(2, Some(4));

    // Act
    let seen = [100.0, 1000.0, 2000.0].map(|now| stand.step(now));

    // Assert
    assert_eq!(seen, [Some(2), Some(2), Some(4)]);
}

#[test]
fn step_target_dies_without_killer_moves_to_nearest_to_it() {
    // Arrange
    let mut stand = Stand::new();
    stand.begin(Some(3), HERE);
    stand.out.insert(3);

    // Act
    stand.step(100.0);

    // Assert
    assert_eq!(stand.step(2000.0), Some(2));
}

#[test]
fn place_target_becomes_far_dot_keeps_height_and_turn() {
    // Arrange
    let mut stand = Stand::new();
    stand.begin(Some(3), HERE);
    stand.marks[1] = mark(3, 60.0, Mode::Walk);

    // Act
    stand.step(100.0);

    // Assert
    let RideSpot { x, height, yaw, can_jump, .. } = stand.place();
    assert_eq!((x, height, yaw, can_jump), (60.0, 6.0, 2.0, Some(false)));
}

#[test]
fn place_far_target_never_seen_near_stands_on_ground() {
    // Arrange
    let mut stand = Stand::new();

    // Act
    stand.begin(Some(4), HERE);

    // Assert
    assert_eq!((stand.place().height, stand.place().yaw), (3.0, 0.0));
}

#[test]
fn place_nobody_alive_stays_where_watching_began() {
    // Arrange
    let mut stand = Stand::new();
    stand.out.extend([2, 3, 4]);

    // Act
    stand.begin(Some(2), [70.0, 8.0]);

    // Assert
    let RideSpot { x, y, height, .. } = stand.place();
    assert_eq!((x, y, height), (70.0, 8.0, 3.0));
}
