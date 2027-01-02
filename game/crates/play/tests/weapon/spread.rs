use play::weapon::accuracy::{Accuracy, Sway};
use play::weapon::aim::{self, Aim, AimView, WALK, eye_place, reticle_at};
use play::weapon::hipfire::{Hipfire, scatter};
use play::weapon::names::WeaponName;
use play::weapon::unsteady::Movement;
use serde_json::{Map, Value, json};
use shared::digest::{Dice, Digest};
use shared::math::Vec3;
use shared::random::SeededRandom;

use crate::golden::{golden, list, matches_golden, same};
use crate::support::matches_reference;

const EYES: [f64; 2] = [0.01, 0.02];

fn near(actual: Vec3, expected: [f64; 3]) {
    assert!((actual - Vec3::from(expected)).length() < 1e-9, "{actual:?} вместо {expected:?}");
}

#[test]
fn scatter_seeded_random_gives_same_points_as_before() {
    // Arrange
    let random = &mut SeededRandom::new(1);

    // Act
    let points: Vec<[f64; 2]> = (0..8).map(|_| scatter(0.05, random)).collect();

    // Assert
    matches_golden("weapon/hipfire-scatter", &json!(points));
}

#[test]
fn cones_random_motion_are_as_before() {
    // Arrange
    let mut dice = Dice::new(79);
    let mut digest = Digest::new();

    // Act
    for name in [
        "rifle", "pistol", "shotgun", "beretta", "mp9", "apc9", "scar", "aa12", "mrad", "barrett", "ak12", "akm", "vityaz", "pp2000",
        "saiga", "svch",
    ] {
        let name = WeaponName::from_key(name).expect("такое оружие есть");
        let (mut hipfire, mut accuracy, mut sway) = (Hipfire::default(), Accuracy::default(), Sway::default());
        for i in 0..400 {
            let motion = Movement { speed: dice.between(0.0, 9.0), air: dice.below(5) == 0 };
            let dt = dice.between(0.001, 0.03);
            let (crouched, moving) = (dice.unit(), dice.unit());
            if dice.below(8) == 0 {
                hipfire.shot(name);
                accuracy.shot(name);
            }
            if dice.below(60) == 0 {
                hipfire.reset();
                accuracy.reset();
            }
            hipfire.step(name, dt, motion);
            accuracy.step(name, dt, motion);
            sway.step(dt, i % 200 > 60);
            let [pitch, yaw] = sway.turn(name, crouched, moving);
            digest.numbers(&[hipfire.cone(name), accuracy.cone(name, crouched), accuracy.moving(), pitch, yaw]);
        }
    }

    // Assert
    matches_reference("spread", [("cones".to_owned(), digest)]);
}

fn view_record(AimView { sight, window, distance, time, zoom, kick, reticle, lens }: AimView, has_kick: bool) -> Value {
    let mut record = json!({ "sight": list(sight), "window": window, "distance": distance, "time": time, "zoom": zoom });
    if has_kick {
        record["kick"] = kick.into();
    }
    if let Some(reticle) = reticle {
        record["reticle"] = json!({ "size": reticle.size, "dot": reticle.dot, "ring": reticle.ring });
    }
    if let Some(lens) = lens {
        record["lens"] = json!({ "radius": lens.radius, "etched": lens.etched });
    }
    record
}

#[test]
fn views_all_weapons_keep_tuning() {
    // Arrange
    let expected = golden("weapon/aim-views");

    // Act
    let views: Map<String, Value> = WeaponName::ALL
        .iter()
        .map(|name| (name.key().to_owned(), view_record(aim::view(*name), expected["VIEWS"][name.key()].get("kick").is_some())))
        .collect();

    // Assert
    same(&json!({ "VIEWS": views, "WALK": WALK }), &expected, "aim-views");
}

#[test]
fn step_aim_wanted_raises_smoothly_over_view_time() {
    // Arrange
    let mut aim = Aim::default();

    // Act
    let values: Vec<f64> = (0..5)
        .map(|_| {
            aim.step(0.2, true, 0.05);
            aim.value()
        })
        .collect();

    // Assert
    assert!(values.iter().zip([0.15625, 0.5, 0.84375, 1.0, 1.0]).all(|(a, b)| (a - b).abs() < 1e-9), "{values:?}");
}

#[test]
fn eye_place_puts_sight_in_front_of_eye() {
    // Arrange
    let view = AimView { sight: Vec3::new(0.01, 0.08, 0.02), distance: 0.15, ..aim::view(WeaponName::Rifle) };

    // Act
    let place = eye_place(&view);

    // Assert
    near(place, [-0.01, -0.08, -0.17]);
}

#[test]
fn reticle_at_follows_target_inside_window() {
    // Arrange
    let forward = Vec3::new(0.0, 0.0, -1.0);
    let cases = [
        ([0.02, 0.03, -0.15], forward, 0.0, [0.02, 0.03, -0.15]),
        ([0.004, -0.006, -0.2], forward, 0.5, [0.002, -0.003, -0.2]),
        ([0.5, -0.5, -0.2], forward, 1.0, [0.49, -0.48, -0.2]),
        ([0.0, 0.0, -0.15], Vec3::new(0.86, 0.0, -0.5), 1.0, [0.01, 0.0, -0.15]),
    ];

    for (center, forward, aim, expected) in cases {
        // Act
        let at = reticle_at(EYES, Vec3::from(center), forward, aim);

        // Assert
        near(at.expect("прицел виден"), expected);
    }
    assert_eq!(reticle_at(EYES, Vec3::new(0.0, 0.0, -0.15), Vec3::new(0.9, 0.0, -0.49), 1.0), None);
}
