use std::sync::LazyLock;

use serde_json::Value;
use shared::digest::Digest;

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
