use play::battle::scooters::ride::{FASTEST, Ride};
use play::health::feet::Running;
use shared::js::hypot;

const STEP: f64 = 1.0 / 60.0;

fn roll(ride: &mut Ride, body: &mut Running, yaw: f64, seconds: f64) -> f64 {
    for _ in 0..(seconds / STEP).round() as usize {
        body.velocity = ride.go(body, yaw, STEP);
    }
    hypot(&body.velocity)
}

#[test]
fn go_forward_reaches_top_speed_then_rolls_to_stop() {
    // Arrange
    let (mut ride, mut body) = (Ride::new(0.0), Running { forward: 1.0, ..Running::default() });

    // Act
    let fast = roll(&mut ride, &mut body, 0.0, 2.0);
    body.forward = 0.0;
    let later = roll(&mut ride, &mut body, 0.0, 1.0);
    let stopped = roll(&mut ride, &mut body, 0.0, 4.0);

    // Assert
    assert_eq!((fast, stopped), (FASTEST, 0.0));
    assert!((later - (FASTEST - 3.5)).abs() < 1e-9);
}

#[test]
fn go_turned_look_leans_and_follows_by_arc() {
    // Arrange
    let (mut ride, mut body) = (Ride::new(0.0), Running { forward: 1.0, ..Running::default() });
    roll(&mut ride, &mut body, 0.0, 2.0);

    // Act
    roll(&mut ride, &mut body, 1.5, 0.2);
    let turning = ride;
    roll(&mut ride, &mut body, 1.5, 2.0);

    // Assert
    assert!(turning.heading > 0.5 && turning.heading < 1.4 && turning.lean > 0.05);
    assert!((ride.heading - 1.5).abs() < 1e-6 && ride.lean.abs() < 1e-3);
}

#[test]
fn go_back_brakes_first_and_in_air_keeps_speed() {
    // Arrange
    let (mut ride, mut body) = (Ride::new(0.0), Running { velocity: [0.0, 12.0], forward: -1.0, ..Running::default() });

    // Act
    let braking = roll(&mut ride, &mut body, 0.0, STEP);
    let back = roll(&mut ride, &mut body, 0.0, 3.0);
    body.is_in_air = true;
    let flying = roll(&mut ride, &mut body, 0.0, 1.0);

    // Assert
    assert!((braking - (12.0 - 18.0 * STEP)).abs() < 1e-9 && body.velocity[1] < 0.0);
    assert!((back - 3.0).abs() < 1e-9 && flying == back);
}
