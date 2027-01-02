//! Превращает каждый `client/src/**/*.wgsl` в константу: `engine/page/shaders/wall.vert.wgsl` станет
//! `shaders::engine::page::shaders::WALL_VERT`. Строки `#include "..."` подставляются здесь же.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Default)]
struct Folder {
    folders: BTreeMap<String, Folder>,
    files: BTreeMap<String, PathBuf>,
}

fn read_folder(path: &Path) -> Folder {
    let mut folder = Folder::default();
    for entry in fs::read_dir(path).expect("нет папки client/src") {
        let path = entry.expect("папка не читается").path();
        let name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default().to_owned();
        if path.is_dir() {
            let inner = read_folder(&path);
            if !inner.files.is_empty() || !inner.folders.is_empty() {
                folder.folders.insert(name.replace('-', "_"), inner);
            }
        } else if let Some(name) = name.strip_suffix(".wgsl") {
            folder.files.insert(name.replace(['-', '.'], "_").to_uppercase(), path);
        }
    }
    folder
}

fn expand(path: &Path) -> String {
    let source = fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    source
        .split_inclusive('\n')
        .map(|line| match line.strip_prefix("#include \"").and_then(|rest| rest.strip_suffix("\"\n")) {
            Some(file) => expand(&path.parent().expect("файл лежит в папке").join(file)),
            None => line.to_owned(),
        })
        .collect()
}

fn write_folder(folder: &Folder, code: &mut String) {
    for (name, path) in &folder.files {
        writeln!(code, "pub const {name}: &str = {:?};", expand(path)).expect("строка пишется всегда");
    }
    for (name, inner) in &folder.folders {
        writeln!(code, "pub mod {name} {{").expect("строка пишется всегда");
        write_folder(inner, code);
        code.push_str("}\n");
    }
}

fn main() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../client/src");
    println!("cargo::rerun-if-changed={}", src.display());
    let mut code = String::new();
    write_folder(&read_folder(&src), &mut code);
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("cargo задаёт OUT_DIR"));
    fs::write(out.join("shaders.rs"), code).expect("шейдеры не записались");
}
