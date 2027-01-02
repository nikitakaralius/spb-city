use play::battle::air::gliders::{Flyer, Gliders, Wing, bank_of};
use play::battle::air::loudness::{Listener, hear_plane, hear_wind};
use play::battle::air::sway;
use play::battle::round::PlanePlace;
use play::net::pilot::Glider;
use shared::motion::PlayerMode;

use crate::support::matches_reference;

const ALOFT: Flyer = Flyer {
    id: 2,
    mode: PlayerMode::Glide,
    is_dead: false,
    x: 0.0,
    y: 0.0,
    height: 100.0,
    yaw: 0.0,
    velocity: [0.0, 10.0],
    bank: None,
    spin: 0.0,
    canopy: None,
};
const MODES: [PlayerMode; 4] = [PlayerMode::Glide, PlayerMode::Fall, PlayerMode::Plane, PlayerMode::Walk];

fn settle(gliders: &mut Gliders, flyer: Flyer, seconds: f64) -> Vec<Wing> {
    let steps = (seconds / 0.05) as u32;
    (0..=steps).fold(Vec::new(), |_, _| gliders.step(&[flyer], 0.05))
}

#[test]
fn step_gliders_as_before() {
    matches_reference("gliders", &["gliders"], |_, digest, dice| {
        // Arrange
        let mut sky = Gliders::default();
        let mut flyers =
            [1, 2, 3, 4].map(|id| Flyer { id, mode: PlayerMode::Plane, x: id as f64 * 10.0, height: 300.0, velocity: [0.0; 2], ..ALOFT });
        for _ in 0..600 {
            let dt = dice.between(0.0, 0.06);
            for flyer in &mut flyers {
                if dice.below(40) == 0 {
                    flyer.mode = MODES[dice.below(4) as usize];
                }
                if dice.below(200) == 0 {
                    flyer.is_dead = !flyer.is_dead;
                }
                if dice.below(20) == 0 {
                    flyer.velocity = [dice.between(-20.0, 20.0), dice.between(-20.0, 20.0)];
                    flyer.spin = dice.between(-2.0, 2.0);
                }
                flyer.canopy = (flyer.id == 4).then(|| dice.unit());
                flyer.yaw = dice.between(-3.0, 3.0);
                flyer.x += flyer.velocity[0] * dt;
                flyer.y += flyer.velocity[1] * dt;
                flyer.height -= dt;
            }

            // Act
            for Wing { id, x, y, shoulders, heading, bank, open, is_flying } in sky.step(&flyers, dt) {
                digest.numbers(&[id as f64, x, y, shoulders, heading, bank, open, f64::from(u8::from(is_flying))]);
            }
        }
    });
}

#[test]
fn hear_sky_as_before() {
    matches_reference("heard", &["plane", "wind", "sway"], |name, digest, dice| {
        for _ in 0..300 {
            let [x, y] = [dice.between(-900.0, 900.0), dice.between(-900.0, 900.0)];
            let plane = PlanePlace { x, y, height: dice.between(0.0, 400.0), yaw: dice.between(-3.0, 3.0) };
            match name {
                "plane" => {
                    let mix = hear_plane(&plane, &Listener { x: 5.0, y: 7.0, height: 40.0, yaw: plane.yaw });
                    digest.numbers(&[mix.level, mix.tone, mix.pan]);
                }
                "wind" => {
                    let [speed, sink, canopy] = [dice.between(0.0, 30.0), dice.between(0.0, 60.0), dice.between(-0.2, 1.2)];
                    let mix = hear_wind(&Glider { is_open: true, canopy, bank: 0.0, sink, speed });
                    digest.numbers(&[mix.level, mix.tone, mix.flap]);
                }
                _ => {
                    let swaying = sway(plane, dice.between(0.0, 1e6));
                    digest.numbers(&[swaying.place.height, swaying.bank, swaying.pitch]);
                }
            }
        }
    });
}

#[test]
fn step_jumped_from_plane_opens_canopy_in_about_second() {
    // Arrange
    let mut gliders = Gliders::default();
    settle(&mut gliders, Flyer { mode: PlayerMode::Plane, ..ALOFT }, 0.1);

    // Act
    let (early, late) = (settle(&mut gliders, ALOFT, 0.2), settle(&mut gliders, ALOFT, 1.5));

    // Assert
    assert!(early[0].open < 0.4);
    assert_eq!(late[0].open, 1.0);
}

#[test]
fn step_first_seen_in_the_air_is_already_open() {
    // Act
    let wings = Gliders::default().step(&[ALOFT], 0.05);

    // Assert
    assert_eq!(wings[0].open, 1.0);
}

#[test]
fn step_after_landing_folds_behind_and_disappears() {
    // Arrange
    let mut gliders = Gliders::default();
    settle(&mut gliders, ALOFT, 0.5);
    let landed = Flyer { mode: PlayerMode::Walk, ..ALOFT };

    // Act
    let (folding, gone) = (settle(&mut gliders, landed, 0.5), settle(&mut gliders, landed, 2.0));

    // Assert
    assert!(folding[0].open < 1.0 && folding[0].y < 0.0 && !folding[0].is_flying);
    assert!(gone.is_empty());
}

#[test]
fn step_folded_in_flight_disappears_and_opens_again() {
    // Arrange
    let mut gliders = Gliders::default();
    settle(&mut gliders, ALOFT, 0.5);

    // Act
    let folded = settle(&mut gliders, Flyer { mode: PlayerMode::Fall, ..ALOFT }, 1.0);
    let opened = settle(&mut gliders, ALOFT, 2.0);

    // Assert
    assert!(folded.is_empty());
    assert_eq!(opened[0].open, 1.0);
}

#[test]
fn step_looks_aside_keeps_direction_of_flight() {
    // Act
    let wings = settle(&mut Gliders::default(), Flyer { yaw: 2.0, ..ALOFT }, 1.0);

    // Assert
    assert!(wings[0].heading.abs() < 1e-9);
}

#[test]
fn bank_right_and_left_leans_into_turn_within_limit() {
    // Act
    let [right, left, wild] = [0.5, -0.5, 50.0].map(bank_of);

    // Assert
    assert!(right > 0.0 && left == -right && wild < 1.0);
}
