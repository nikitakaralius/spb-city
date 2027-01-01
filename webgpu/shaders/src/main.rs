//! shaders <шейдеры.json> <материалы.json>: переводит пары шейдеров игры в WGSL.

use serde_json::{Map, Value, json};
use shaders::{Stage, to_wgsl};
use std::{env, fs, process::ExitCode};

fn main() -> ExitCode {
    let paths: Vec<String> = env::args().skip(1).collect();
    let [source, target] = &paths[..] else {
        eprintln!("shaders <шейдеры.json> <материалы.json>");
        return ExitCode::FAILURE;
    };
    let pairs: Map<String, Value> =
        serde_json::from_str(&fs::read_to_string(source).expect("нет файла с шейдерами")).expect("файл испорчен");
    let mut materials = Map::new();
    for (name, pair) in &pairs {
        let translate = |key: &str, stage| {
            to_wgsl(pair[key].as_str().expect("нет текста шейдера"), stage)
                .inspect_err(|error| eprintln!("{name}.{key}: {}", error.lines().take(8).collect::<Vec<_>>().join("\n")))
        };
        if let (Ok(vertex), Ok(fragment)) = (translate("v", Stage::Vertex), translate("f", Stage::Fragment)) {
            materials.insert(name.clone(), json!({ "vertex": vertex, "fragment": fragment }));
        }
    }
    fs::write(target, serde_json::to_string(&materials).expect("материалы не записать")).expect("файл не записать");
    println!("переведено материалов: {} из {}", materials.len(), pairs.len());
    if materials.len() == pairs.len() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
