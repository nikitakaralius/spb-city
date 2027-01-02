//! Записанное поведение старой игры. Числа там округлены до шестого знака, поэтому сверка до 1e-6.

use std::path::{Path, PathBuf};

use serde_json::Value;
use shared::math::Vec3;

const PRECISION: f64 = 1e-6;

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../client/tests/golden")
}

pub fn golden(name: &str) -> Value {
    let path = folder().join(format!("{name}.json"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{name}: {error}"))
}

/// Ищет первое расхождение.
fn difference(actual: &Value, expected: &Value, path: &str) -> Option<String> {
    match (actual, expected) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap_or(f64::NAN), b.as_f64().unwrap_or(f64::NAN));
            ((a - b).abs() > PRECISION || a.is_nan()).then(|| format!("{path}: вышло {a}, было {b}"))
        }
        (Value::Array(a), Value::Array(b)) => {
            let first = a.iter().zip(b).enumerate().find_map(|(i, (a, b))| difference(a, b, &format!("{path}[{i}]")));
            first.or_else(|| (a.len() != b.len()).then(|| format!("{path}: вышло {} штук, было {}", a.len(), b.len())))
        }
        (Value::Object(a), Value::Object(b)) => {
            let missing = b.keys().find(|key| !a.contains_key(*key)).map(|key| format!("{path}.{key} пропало"));
            let extra = || a.keys().find(|key| !b.contains_key(*key)).map(|key| format!("{path}.{key} лишнее"));
            missing.or_else(extra).or_else(|| b.iter().find_map(|(key, b)| difference(&a[key], b, &format!("{path}.{key}"))))
        }
        _ => (actual != expected).then(|| format!("{path}: вышло {actual}, было {expected}")),
    }
}

pub fn same(actual: &Value, expected: &Value, name: &str) {
    if let Some(difference) = difference(actual, expected, name) {
        panic!("{difference}");
    }
}

pub fn matches_golden(name: &str, actual: &Value) {
    same(actual, &golden(name), name);
}

pub fn list(value: Vec3) -> Value {
    value.to_array().to_vec().into()
}
