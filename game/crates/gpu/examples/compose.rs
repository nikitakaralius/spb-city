//! Сверяет сборку шейдеров, которые игра составляет кодом. Запускает её `game/tools/wgsl-pairs.ts`.

#[path = "../tests/support/files.rs"]
mod files;
#[path = "../tests/support/pairs.rs"]
mod pairs;

fn main() {
    let path = std::env::args().nth(1).expect("нужен файл, который пишет wgsl-pairs.ts");
    let list: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let fields = files::shared_fields(&files::golden());
    let [uniforms, lib] = files::common();
    let list = list.as_array().unwrap();
    let is_same = |pair: &&serde_json::Value| {
        let [vertex, fragment, hash] = ["vertex", "fragment", "hash"].map(|name| pair[name].as_str().unwrap());
        pairs::hash_pairs(vertex, &[fragment.to_owned()], [&uniforms, &lib], &fields) == hash
    };
    let same = list.iter().filter(is_same).count();
    println!("собранные кодом: совпало {same} из {}", list.len());
    std::process::exit(i32::from(same != list.len()));
}
