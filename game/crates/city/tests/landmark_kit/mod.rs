//! Отпечатки памятников, вторая половина `game/tools/lib/landmark-prints.ts`.
#![allow(dead_code)]

use shared::digest::Digest;
use shared::geometry::{Mesh, MeshBuilder, MeshSettings};

pub fn digest_mesh(digest: &mut Digest, mesh: &Mesh) {
    digest.numbers(&mesh.positions).numbers(&mesh.normals).numbers(&mesh.colors).numbers(&mesh.uvs).numbers(&mesh.indices);
    if let Some(far) = &mesh.far_indices {
        digest.numbers(far);
    }
}

/// Целиком, с дальней сеткой, с грубой дальней и только вокруг точки: x, y, радиус.
pub fn print_landmark(build: impl Fn(&mut MeshBuilder), near: [f64; 3]) -> String {
    let plain = MeshSettings::default();
    let mut digest = Digest::new();
    for settings in
        [plain, MeshSettings { far_detail: Some(1.0), ..plain }, MeshSettings { near: Some(near), far_detail: Some(3.0), ..plain }]
    {
        let mut builder = MeshBuilder::with_settings(settings);
        build(&mut builder);
        let built = builder.finish();
        digest_mesh(&mut digest, &built.parts[0]);
        for solid in &built.solids {
            digest.numbers(solid);
        }
    }
    digest.hex()
}

/// Сверяет отпечаток с записанным в `{ "имя": "отпечаток" }`.
pub fn assert_print(prints: &str, name: &str, actual: &str) {
    let prints: serde_json::Value = serde_json::from_str(prints).expect("эталон это JSON");
    let expected = prints[name].as_str().unwrap_or_else(|| panic!("нет эталона {name}"));
    assert_eq!(actual, expected, "{name} не совпал со старой игрой");
}
