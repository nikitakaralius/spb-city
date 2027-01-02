//! Старые проверки отдельных правил: парапеты, корпуса судов, разгон, камера за спиной.

use city::tiles::Parapet;
use world::player::{
    Chase, ChaseView, Hull, OnParapet, Place, camera_behind, clear_share, drift, kept_after_landing, push_out_of_hulls,
    resolve_parapets, run,
};

const WALK: f64 = 4.2;
const BATTLE_RUN: f64 = 7.0;
const CITY_RUN: f64 = 11.0;
const PARAPET: Parapet = Parapet { from: [0.0, 0.0], to: [10.0, 0.0], thickness: 0.4, height: 1.0, normal: [0.0, 1.0] };

fn is_close([x, y]: [f64; 2], [other_x, other_y]: [f64; 2]) -> bool {
    (x - other_x).abs() < 1e-6 && (y - other_y).abs() < 1e-6
}

#[test]
fn resolve_parapets_from_either_side_pushes_back() {
    for (y, expected) in [(0.1, 0.32), (-0.3, -0.72)] {
        // Act
        let OnParapet { top, at } = resolve_parapets(&[PARAPET], [5.0, y], 0.32, 0.0);

        // Assert
        assert!(top.is_none() && is_close(at, [5.0, expected]), "{top:?} {at:?}");
    }
}

#[test]
fn resolve_parapets_feet_on_top_stands_on_it() {
    // Act
    let OnParapet { top, at } = resolve_parapets(&[PARAPET], [5.0, -0.2], 0.32, 0.9);

    // Assert
    assert_eq!((top, at), (Some(1.0), [5.0, -0.2]));
}

#[test]
fn push_out_of_hulls_inside_moves_to_nearest_side() {
    // Arrange
    let ship = Hull { x: 0.0, y: 0.0, heading: std::f64::consts::FRAC_PI_2, half_length: 6.0, half_width: 2.0 };

    // Act
    let [inside, beside] = [[1.0, 1.5], [9.0, 0.0]].map(|at| push_out_of_hulls(&[ship], at, 0.4));

    // Assert
    assert!(is_close(inside, [1.0, 2.4]), "{inside:?}");
    assert_eq!(beside, [9.0, 0.0]);
}

struct Reached {
    time: f64,
    way: f64,
    slowest: f64,
}

/// Держит одно и то же желание, пока не выйдет на него.
fn reach(mut velocity: [f64; 2], wanted: [f64; 2], dt: f64) -> Reached {
    let mut reached = Reached { time: 0.0, way: 0.0, slowest: f64::INFINITY };
    while (velocity[0] - wanted[0]).hypot(velocity[1] - wanted[1]) > 0.05 && reached.time < 5.0 {
        velocity = run(velocity, wanted, dt);
        let speed = velocity[0].hypot(velocity[1]);
        reached = Reached { time: reached.time + dt, way: reached.way + speed * dt, slowest: reached.slowest.min(speed) };
    }
    reached
}

#[test]
fn run_from_standing_walk_is_quick_and_run_takes_time() {
    for (speed, limits) in [(WALK, 0.1..=0.25), (BATTLE_RUN, 0.35..=0.5), (CITY_RUN, 0.7..=1.0)] {
        // Act
        let Reached { time, .. } = reach([0.0, 0.0], [0.0, speed], 1.0 / 60.0);

        // Assert
        assert!(limits.contains(&time), "{speed}: {time}");
    }
}

#[test]
fn run_keys_released_stops_later_the_faster_he_ran() {
    for (speed, limits) in [(WALK, 0.2..=0.5), (BATTLE_RUN, 0.9..=1.3), (CITY_RUN, 2.2..=3.0)] {
        // Act
        let Reached { way, .. } = reach([0.0, speed], [0.0, 0.0], 1.0 / 60.0);

        // Assert
        assert!(limits.contains(&way), "{speed}: {way}");
    }
}

#[test]
fn run_turned_keeps_or_loses_speed_by_sharpness() {
    for (wanted, slowest, time) in
        [([0.0, -BATTLE_RUN], 0.0..=0.6, 0.65..=0.95), ([BATTLE_RUN, 0.0], 3.0..=6.0, 0.25..=0.55)]
    {
        // Act
        let reached = reach([0.0, BATTLE_RUN], wanted, 1.0 / 60.0);

        // Assert
        assert!(slowest.contains(&reached.slowest) && time.contains(&reached.time), "{} {}", reached.slowest, reached.time);
    }
}

#[test]
fn run_rare_frames_moves_the_same_way() {
    // Act
    let [smooth, rare] = [144.0, 30.0].map(|rate| reach([0.0, 0.0], [0.0, CITY_RUN], 1.0 / rate).time);

    // Assert
    assert!((smooth - rare).abs() <= 0.08, "{smooth} {rare}");
}

#[test]
fn drift_keys_only_bend_flight() {
    // Act
    let free = drift([3.0, 7.0], [0.0, 0.0], 0.5);
    let [_, ahead] = drift([0.0, 7.0], [0.0, -7.0], 0.4);

    // Assert
    assert_eq!(free, [3.0, 7.0]);
    assert!((3.0..=5.0).contains(&ahead), "{ahead}");
}

#[test]
fn kept_after_landing_harder_fall_loses_more_but_never_all() {
    // Act
    let [step, jump, fall, roof] = [2.0, 6.6, 12.0, 40.0].map(kept_after_landing);

    // Assert
    assert!(step == 1.0 && (0.8..=0.9).contains(&jump) && fall < jump && roof == 0.5, "{step} {jump} {fall} {roof}");
}

const HEAD: Place = Place { x: 0.0, y: 0.0, height: 1.5 };
const BEHIND: Place = Place { x: 0.0, y: -10.0, height: 1.5 };

#[test]
fn chase_wall_behind_then_open_sky_comes_close_at_once_and_draws_back_slowly() {
    // Arrange
    let mut chase = Chase::default();
    let mut step = |has_wall: bool| {
        let view = ChaseView { yaw: 0.0, pitch: 0.0, distance: 12.0, up: 3.0 };
        chase.step(0.1, Place { x: 0.0, y: 0.0, height: 50.0 }, view, |_, y, _| has_wall && y < -3.0).1
    };

    // Act
    let close = step(true);
    let next = step(false);
    let far = (0..40).map(|_| step(false)).last().unwrap();

    // Assert
    assert!(close < 4.0 && next > close && next < 8.0 && far > 11.9, "{close} {next} {far}");
}

#[test]
fn camera_behind_looking_north_stands_south_and_above() {
    // Act
    let level = camera_behind(
        Place { x: 5.0, y: 5.0, height: 100.0 },
        ChaseView { yaw: 0.0, pitch: 0.0, distance: 30.0, up: 4.0 },
    );
    let down =
        camera_behind(Place { x: 0.0, y: 0.0, height: 0.0 }, ChaseView { yaw: 0.0, pitch: -0.5, distance: 10.0, up: 2.0 });

    // Assert
    assert_eq!(level, Place { x: 5.0, y: -25.0, height: 104.0 });
    assert!(down.height > 6.0);
}

#[test]
fn clear_share_wall_behind_stops_before_it() {
    // Act
    let open = clear_share(HEAD, BEHIND, |_, _, _| false);
    let wall = clear_share(HEAD, BEHIND, |_, y, _| y < -4.0) * 10.0;
    let arch = clear_share(HEAD, BEHIND, |_, y, _| y > -2.0);
    let inside = clear_share(HEAD, BEHIND, |_, _, _| true);

    // Assert
    assert_eq!((open, arch), (1.0, 1.0));
    assert!(wall > 2.5 && wall < 4.0 && inside <= 0.1, "{wall} {inside}");
}
