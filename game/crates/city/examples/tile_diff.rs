//! Ищет, в каком поле и с какого числа плитки расходятся со старой игрой.
//! Сначала `node tools/tiles-reference.ts`, потом `cargo run --release -p city --example tile_diff [плитка ...]`.

#[path = "../tests/plan_kit/mod.rs"]
mod plan_kit;
#[path = "../tests/tile_kit/mod.rs"]
mod tile_kit;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use canvas::Studio;
use city::tiles::CityGenerator;
use tile_kit::{ISLAND_TILE, Value, building_answer, golden_tiles, street_answer};

fn read(folder: &Path, name: &str) -> Value {
    let tree: serde_json::Value = serde_json::from_slice(&std::fs::read(folder.join(format!("{name}.json"))).unwrap()).unwrap();
    let bytes = std::fs::read(folder.join(format!("{name}.bin"))).unwrap();
    parse(&tree, &bytes)
}

fn parse(tree: &serde_json::Value, data: &[u8]) -> Value {
    if let Some(list) = tree["fields"].as_array() {
        let entry = |pair: &serde_json::Value| (pair[0].as_str().unwrap().to_string(), parse(&pair[1], data));
        return Value::Fields(list.iter().map(entry).collect());
    }
    let Some(kind) = tree["array"].as_str() else { return Value::Text(tree["text"].as_str().unwrap().into()) };
    let kinds = ["Int8Array", "Uint8Array", "Int16Array", "Uint16Array", "Uint32Array", "Float32Array"];
    let number = |name: &str| tree[name].as_u64().unwrap() as usize;
    let bytes = data[number("at")..number("at") + number("size")].to_vec();
    Value::Array { kind: kinds.into_iter().find(|known| *known == kind).unwrap(), length: number("length"), bytes }
}

fn item(kind: &str, bytes: &[u8], index: usize) -> f64 {
    let at = |size: usize| &bytes[index * size..(index + 1) * size];
    match kind {
        "Int8Array" => f64::from(bytes[index] as i8),
        "Uint8Array" => f64::from(bytes[index]),
        "Int16Array" => f64::from(i16::from_le_bytes(at(2).try_into().unwrap())),
        "Uint16Array" => f64::from(u16::from_le_bytes(at(2).try_into().unwrap())),
        "Uint32Array" => f64::from(u32::from_le_bytes(at(4).try_into().unwrap())),
        _ => f64::from(f32::from_le_bytes(at(4).try_into().unwrap())),
    }
}

/// Печатает первое расхождение каждого поля, возвращает их число.
fn compare(path: &str, ours: &Value, theirs: &Value) -> usize {
    match (ours, theirs) {
        _ if ours == theirs => 0,
        (Value::Fields(ours), Value::Fields(theirs)) => {
            let keys: BTreeMap<&String, ()> = ours.keys().chain(theirs.keys()).map(|key| (key, ())).collect();
            keys.into_keys()
                .map(|key| match (ours.get(key), theirs.get(key)) {
                    (Some(a), Some(b)) => compare(&format!("{path}.{key}"), a, b),
                    (a, _) => {
                        println!("{path}.{key}: {}", if a.is_some() { "лишнее" } else { "нет" });
                        1
                    }
                })
                .sum()
        }
        (Value::Array { kind, length, bytes }, Value::Array { kind: old_kind, length: old_length, bytes: old_bytes }) => {
            let count = *length.min(old_length);
            let first = (0..count).find(|&i| item(kind, bytes, i).to_bits() != item(old_kind, old_bytes, i).to_bits());
            let total = (0..count).filter(|&i| item(kind, bytes, i).to_bits() != item(old_kind, old_bytes, i).to_bits()).count();
            println!("{path}: {kind} {length}, было {old_kind} {old_length}, разных {total}, первое {first:?}");
            if let Some(first) = first {
                let start = first / 4 * 4;
                let show = |kind: &str, bytes: &[u8]| (start..count.min(start + 12)).map(|i| item(kind, bytes, i)).collect::<Vec<_>>();
                println!("  стало {:?}\n  было  {:?}", show(kind, bytes), show(old_kind, old_bytes));
            }
            1
        }
        _ => {
            let brief = |value: &Value| if let Value::Text(text) = value { text.clone() } else { "составное".into() };
            println!("{path}: {}, было {}", brief(ours), brief(theirs));
            1
        }
    }
}

fn main() {
    let folder = PathBuf::from(format!("{}/../../reference/tiles", env!("CARGO_MANIFEST_DIR")));
    let wanted: Vec<usize> = std::env::args().skip(1).filter_map(|argument| argument.parse().ok()).collect();
    let plan = Arc::new(plan_kit::open_plan());
    let mut total = 0;
    for (task, tiles) in [("golden", golden_tiles()), ("island", vec![ISLAND_TILE])] {
        let mut generator = CityGenerator::new(plan.clone(), Studio::fingerprint());
        for tile in tiles {
            let answers = [building_answer(&generator.building_tile(tile)), street_answer(&generator.street_tile(tile))];
            if !wanted.is_empty() && !wanted.contains(&tile) {
                continue;
            }
            for (kind, answer) in answers.iter().enumerate() {
                total += compare(&format!("{tile}/{kind}"), answer, &read(&folder, &format!("{task}-{tile}-{kind}")));
            }
        }
    }
    println!("расхождений: {total}");
}
