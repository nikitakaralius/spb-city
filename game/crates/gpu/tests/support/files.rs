//! Читает шейдеры и список общих значений с диска.

use gpu::wgsl::{Field, Kind, Value, place_shared};
use serde_json::Value as Json;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub fn src() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../client/src")
}

pub fn expand(path: &Path) -> String {
    let source = fs::read_to_string(path).unwrap();
    let include =
        |line: &str| line.strip_prefix("#include \"")?.strip_suffix("\"\n").map(|file| expand(&path.parent().unwrap().join(file)));
    source.split_inclusive('\n').map(|line| include(line).unwrap_or_else(|| line.to_owned())).collect()
}

/// Все шейдеры с `.vert` или `.frag` в имени, по имени.
#[allow(dead_code)]
pub fn stages(folder: &Path, stage: &str, found: &mut BTreeMap<String, String>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            stages(&path, stage, found);
        } else if path.to_str().unwrap().ends_with(&format!(".{stage}.wgsl")) {
            let name = path.strip_prefix(src()).unwrap().to_str().unwrap().to_owned();
            found.insert(name, expand(&path));
        }
    }
}

pub fn common() -> [String; 2] {
    ["common-uniforms", "common-lib"].map(|name| expand(&src().join(format!("engine/page/shaders/common/{name}.wgsl"))))
}

pub fn golden() -> Json {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/wgsl.json");
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

pub fn shared_fields(golden: &Json) -> Vec<Field> {
    let read = |value: &Json| Value {
        name: value[0].as_str().unwrap().to_owned(),
        kind: Kind::of_type(value[1].as_str().unwrap()).unwrap(),
        count: value[2].as_u64().unwrap() as usize,
    };
    place_shared(golden["shared"].as_array().unwrap().iter().map(read))
}
