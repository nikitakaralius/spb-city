//! Сборщик шейдеров даёт тот же текст, что и TypeScript: эталон снимает `game/tools/wgsl-pairs.ts`.

#[path = "support/files.rs"]
mod files;
#[path = "support/pairs.rs"]
mod pairs;

use std::collections::BTreeMap;

#[test]
fn compose_every_pair_of_game_shaders_matches_typescript() {
    // Arrange
    let golden = files::golden();
    let fields = files::shared_fields(&golden);
    let [uniforms, lib] = files::common();
    let (mut vertices, mut fragments) = (BTreeMap::new(), BTreeMap::new());
    files::stages(&files::src(), "vert", &mut vertices);
    files::stages(&files::src(), "frag", &mut fragments);
    let fragments: Vec<String> = fragments.into_values().collect();

    // Act
    let hashes: BTreeMap<&String, String> = std::thread::scope(|scope| {
        let jobs: Vec<_> = vertices
            .iter()
            .map(|(name, vertex)| (name, scope.spawn(|| pairs::hash_pairs(vertex, &fragments, [&uniforms, &lib], &fields))))
            .collect();
        jobs.into_iter().map(|(name, job)| (name, job.join().unwrap())).collect()
    });

    // Assert
    let wanted = golden["pairs"].as_object().unwrap();
    let different: Vec<&&String> = hashes
        .iter()
        .filter(|(name, hash)| wanted.get(**name).and_then(|hash| hash.as_str()) != Some(hash))
        .map(|(name, _)| name)
        .collect();
    assert_eq!(hashes.len(), wanted.len());
    assert!(different.is_empty(), "разошлись: {different:?}");
}
