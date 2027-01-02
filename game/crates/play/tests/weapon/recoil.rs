use play::weapon::names::WeaponName;
use play::weapon::recoil::{LookNudge, Nudge, PumpStage, Recoil, Shake};
use serde_json::{Value, json};
use shared::math::Vec3;
use shared::random::SeededRandom;

use crate::golden::{list, matches_golden};

fn track(recoil: &mut Recoil, steps: usize) -> Vec<Value> {
    let step = |_| {
        recoil.step(1.0 / 60.0);
        let Shake { turn, zoom } = recoil.view();
        json!([list(recoil.shift()), list(recoil.turn()), { "turn": list(turn), "zoom": zoom }])
    };
    (0..steps).map(step).collect()
}

#[test]
fn shot_every_weapon_moves_gun_as_before() {
    for &name in WeaponName::ALL {
        // Arrange
        let mut recoil = Recoil::new(name);

        // Act
        recoil.shot(1.0, &mut SeededRandom::new(1));
        let path = track(&mut recoil, 60);

        // Assert
        matches_golden(&format!("weapon/recoil-{}", name.key()), &path.into());
    }
}

#[test]
fn shot_series_moves_gun_as_before() {
    // Arrange
    let mut random = SeededRandom::new(1);
    let mut recoil = Recoil::new(WeaponName::Rifle);
    let mut path = Vec::new();

    // Act
    for _ in 0..8 {
        recoil.shot(1.0, &mut random);
        path.extend(track(&mut recoil, 5));
    }
    path.extend(track(&mut recoil, 20));
    recoil.shot(1.0, &mut random);
    path.extend(track(&mut recoil, 10));

    // Assert
    matches_golden("weapon/recoil-series", &path.into());
}

#[derive(Default)]
struct Peaks {
    shift: Vec3,
    turn: Vec3,
    view: Vec3,
    zoom: f64,
}

fn peaks(recoil: &mut Recoil, seconds: f64) -> Peaks {
    let stronger = |a: f64, b: f64| if b.abs() > a.abs() { b } else { a };
    let each = |a: Vec3, b: Vec3| Vec3::new(stronger(a.x, b.x), stronger(a.y, b.y), stronger(a.z, b.z));
    let mut high = Peaks::default();
    for _ in 0..(seconds * 240.0) as usize {
        recoil.step(1.0 / 240.0);
        let Shake { turn, zoom } = recoil.view();
        high = Peaks {
            shift: each(high.shift, recoil.shift()),
            turn: each(high.turn, recoil.turn()),
            view: each(high.view, turn),
            zoom: stronger(high.zoom, zoom),
        };
    }
    high
}

/// Пружина с шагом 1/240 не дотягивает до заказанного размаха на 10-20 %.
fn reaches(actual: f64, expected: f64) {
    assert!(actual / expected > 0.75 && actual / expected <= 1.0, "{actual} вместо {expected}");
}

#[test]
fn step_after_shot_returns_to_rest() {
    // Arrange
    let mut recoil = Recoil::new(WeaponName::Rifle);
    recoil.shot(1.0, &mut SeededRandom::new(1));

    // Act
    track(&mut recoil, 300);

    // Assert
    assert!(recoil.shift().length() + recoil.turn().length() < 1e-4);
}

#[test]
fn nudge_gun_and_view_reaches_requested_peaks() {
    // Arrange
    let mut recoil = Recoil::new(WeaponName::Rifle);
    let view = LookNudge { roll: 0.004, ..LookNudge::default() };

    // Act
    recoil.nudge(Nudge { back: 0.02, pitch: -0.05, view, ..Nudge::NONE });
    let high = peaks(&mut recoil, 0.5);

    // Assert
    reaches(high.shift.z, 0.02);
    reaches(high.turn.x, -0.05);
    reaches(high.view.z, 0.004);
    assert_eq!([high.shift.x, high.shift.y, high.view.x, high.zoom], [0.0; 4]);
}

#[test]
fn pump_both_stages_jerk_gun() {
    for (stage, back, pitch, roll) in [(PumpStage::Pull, 0.02, 0.05, -0.1), (PumpStage::Push, -0.022, -0.035, 0.05)] {
        // Arrange
        let mut recoil = Recoil::new(WeaponName::Shotgun);

        // Act
        recoil.pump(stage);
        let high = peaks(&mut recoil, 0.5);

        // Assert
        reaches(high.shift.z, back);
        reaches(high.turn.x, pitch);
        reaches(high.turn.z, roll);
    }
}

#[test]
fn shot_second_in_burst_and_after_pause_has_expected_strength() {
    for (name, ratio) in [(WeaponName::Pistol, 0.85), (WeaponName::Rifle, 0.8 / 1.35), (WeaponName::Shotgun, 1.0)] {
        for (pause, expected) in [(0.27, ratio), (0.29, 1.0)] {
            // Arrange
            let steady = &mut || 0.5;
            let [mut fresh, mut repeated, mut silent] = [Recoil::new(name), Recoil::new(name), Recoil::new(name)];
            repeated.shot(1.0, steady);
            silent.shot(1.0, steady);
            peaks(&mut repeated, pause);
            peaks(&mut silent, pause);

            // Act
            repeated.shot(1.0, steady);
            fresh.shot(1.0, steady);
            [&mut repeated, &mut silent, &mut fresh].into_iter().for_each(|recoil| recoil.step(1.0 / 60.0));

            // Assert
            let strength = (repeated.shift().z - silent.shift().z) / fresh.shift().z;
            assert!((strength - expected).abs() < expected * 0.1, "{name:?} через {pause}: {strength} вместо {expected}");
        }
    }
}
