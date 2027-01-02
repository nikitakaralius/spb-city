use play::weapon::catalog::weapon;
use play::weapon::names::{GunStep, WeaponName};
use play::weapon::projection::Placing;
use play::weapon::recoil::Nudge;
use play::weapon::reload::{Fling, MagazinePlace, PUMP_TIME, Plan, Reload, ReloadKind, ReloadPose, ReloadStep};
use serde_json::{Map, Value, json};
use shared::math::Vec3;

use crate::golden::{golden, list, matches_golden};

const PLANS: [(WeaponName, &str, bool, u32); 7] = [
    (WeaponName::Pistol, "pistol-Tactical", false, 1),
    (WeaponName::Pistol, "pistol-Dry", true, 1),
    (WeaponName::Rifle, "rifle-Tactical", false, 1),
    (WeaponName::Rifle, "rifle-Dry", true, 1),
    (WeaponName::Shotgun, "shotgun-OneShell", false, 1),
    (WeaponName::Shotgun, "shotgun-ThreeShells", false, 3),
    (WeaponName::Shotgun, "shotgun-Dry", true, 7),
];

/// Записанная перезарядка винтовки сделана с этими точками, у винтовки в каталоге они свои.
const RECORDED_RIFLE: ReloadKind =
    ReloadKind::Swapped { grab: Vec3::new(-0.004, -0.07, 0.165), bolt: Some(Vec3::new(-0.038, 0.03, 0.17)), by_hand: false };

fn plan(name: WeaponName, dry: bool, count: u32) -> Plan {
    let reload = if name == WeaponName::Rifle { Reload::new(RECORDED_RIFLE, 1.0) } else { weapon(name).reload };
    reload.plan(dry, count)
}

fn sounds(plan: &Plan) -> Vec<GunStep> {
    plan.steps.iter().filter_map(|step| step.sound).collect()
}

fn placing(Placing { shift, turn }: Placing) -> Value {
    json!({ "shift": list(shift), "turn": list(turn) })
}

fn pose_record(ReloadPose { gun, hand, magazine, slide }: ReloadPose) -> Value {
    let magazine = match magazine {
        MagazinePlace::Fitted => "fitted",
        MagazinePlace::Held => "held",
        MagazinePlace::Gone => "none",
    };
    let mut record = json!({ "gun": placing(gun), "hand": placing(hand), "magazine": magazine });
    if let Some(slide) = slide {
        record["slide"] = slide.into();
    }
    record
}

/// Нулевые толчки в старой записи то пишут, то нет, поэтому их убираем с обеих сторон.
fn without_zeros(value: &Value) -> Value {
    match value {
        Value::Object(items) => {
            items.iter().filter(|(_, item)| item.as_f64() != Some(0.0)).map(|(key, item)| (key.clone(), without_zeros(item))).collect()
        }
        Value::Array(items) => items.iter().map(without_zeros).collect(),
        _ => value.clone(),
    }
}

fn nudge_record(Nudge { back, lift, side, pitch, yaw, roll, view }: Nudge) -> Value {
    let mut record = json!({ "back": back, "lift": lift, "side": side, "pitch": pitch, "yaw": yaw, "roll": roll });
    if view != Default::default() {
        record["view"] = json!({ "pitch": view.pitch, "yaw": view.yaw, "roll": view.roll, "zoom": view.zoom });
    }
    record
}

fn step_record(step: &ReloadStep) -> Value {
    let ReloadStep { at, sound, nudge, drop, load, unlock, pump } = *step;
    let mut record = Map::from_iter([("at".to_owned(), at.into())]);
    let mut put = |key: &str, value: Option<Value>| value.map(|value| record.insert(key.to_owned(), value));
    put("sound", sound.map(|sound| sound.key().into()));
    put("nudge", nudge.map(nudge_record));
    put("drop", drop.map(|Fling { velocity, spin }| json!({ "velocity": list(velocity), "spin": list(spin) })));
    for (key, happens) in [("load", load), ("unlock", unlock), ("pump", pump)] {
        put(key, happens.then_some(Value::Bool(true)));
    }
    record.into()
}

#[test]
fn pose_every_plan_animates_as_before() {
    for (name, kind, dry, count) in PLANS {
        // Arrange
        let plan = plan(name, dry, count);

        // Act
        let frames: Vec<Value> = (0..=(plan.duration * 20.0).ceil() as u32).map(|i| pose_record(plan.pose(f64::from(i) / 20.0))).collect();

        // Assert
        matches_golden(&format!("weapon/reload-{kind}-pose"), &frames.into());
    }
}

#[test]
fn steps_every_plan_are_as_before() {
    for (name, kind, dry, count) in PLANS {
        // Arrange
        let expected = without_zeros(&golden(&format!("weapon/reload-{kind}-steps")));

        // Act
        let steps: Value = plan(name, dry, count).steps.iter().map(step_record).collect();

        // Assert
        crate::golden::same(&without_zeros(&steps), &expected, kind);
    }
}

#[test]
fn pose_gun_starts_and_ends_at_rest() {
    for (name, _, dry, count) in PLANS {
        // Arrange
        let plan = plan(name, dry, count);

        // Act
        let ends = [-1.0, 0.0, plan.duration, plan.duration + 1.0].map(|time| plan.pose(time).gun);

        // Assert
        assert!(ends.iter().all(|gun| gun.shift.length() + gun.turn.length() < 1e-9));
    }
}

#[test]
fn reload_dry_and_tactical_sound_as_expected() {
    use GunStep::{Bolt, MagazineIn, MagazineOut, Pump, Shell};

    // Arrange
    let expected = [
        (WeaponName::Rifle, false, 1, vec![MagazineOut, MagazineIn]),
        (WeaponName::Rifle, true, 1, vec![MagazineOut, MagazineIn, Bolt]),
        (WeaponName::Pistol, true, 1, vec![MagazineOut, MagazineIn, Bolt]),
        (WeaponName::Shotgun, false, 3, vec![Shell, Shell, Shell]),
        (WeaponName::Shotgun, true, 2, vec![Shell, Shell, Pump]),
    ];

    for (name, dry, count, steps) in expected {
        // Act
        let actual = sounds(&plan(name, dry, count));

        // Assert
        assert_eq!(actual, steps, "{name:?}");
    }
}

#[test]
fn reload_dry_shotgun_lasts_longer_by_pump() {
    // Arrange
    let shells = plan(WeaponName::Shotgun, false, 1).duration;

    // Act
    let pumped = plan(WeaponName::Shotgun, true, 1).duration;

    // Assert
    assert!((pumped - shells - (PUMP_TIME + 0.2 - 0.25)).abs() < 1e-9);
}
