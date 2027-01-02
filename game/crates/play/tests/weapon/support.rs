use std::sync::LazyLock;

use serde_json::Value;
use shared::digest::{Dice, Digest};
use shared::js::{cos, sin};
use shared::math::{Mat4, Vec3};
use shared::view::CameraMatrices;

static REFERENCE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("reference.json")).expect("эталон читается"));

/// Сверяет отпечатки группы и перечисляет все, что не сошлись.
pub fn matches_reference(group: &str, actual: impl IntoIterator<Item = (String, Digest)>) {
    let expected = REFERENCE[group].as_object().expect("такая группа записана");
    let actual: Vec<(String, String)> = actual.into_iter().map(|(name, digest)| (name, digest.hex())).collect();
    let wrong: Vec<&String> =
        actual.iter().filter(|(name, hex)| expected.get(name).and_then(Value::as_str) != Some(hex)).map(|(name, _)| name).collect();
    assert!(wrong.is_empty(), "{group}: не сошлись {} из {}: {wrong:?}", wrong.len(), actual.len());
    assert_eq!(actual.len(), expected.len(), "{group}: проверено не всё");
}

pub fn flag(value: bool) -> f64 {
    f64::from(u8::from(value))
}

pub fn vector(dice: &mut Dice, reach: f64) -> Vec3 {
    let mut next = || dice.between(-reach, reach);
    Vec3::new(next(), next(), next())
}

/// Случайная камера: та же, что в `game/tools/weapon-reference.ts`.
pub fn camera(dice: &mut Dice) -> CameraMatrices {
    let (yaw, pitch) = (dice.between(-3.0, 3.0), dice.between(-1.0, 1.0));
    let (cy, sy, cp, sp) = (cos(yaw), sin(yaw), cos(pitch), sin(pitch));
    let at = vector(dice, 50.0);
    let (width, height) = (dice.between(0.8, 2.0), dice.between(1.0, 3.0));
    let world = [cy, 0.0, -sy, 0.0, sy * sp, cp, cy * sp, 0.0, sy * cp, -sp, cy * cp, 0.0, at.x, at.y, at.z, 1.0];
    let projection = [width, 0.0, 0.0, 0.0, 0.0, height, 0.0, 0.0, 0.0, 0.0, -1.0, -1.0, 0.0, 0.0, -0.2, 0.0];
    CameraMatrices { world: Mat4 { elements: world }, projection: Mat4 { elements: projection } }
}
