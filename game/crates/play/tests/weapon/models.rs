use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use indexmap::IndexSet;
use play::weapon::crates::{CrateKind, found};
use play::weapon::models::{GunModels, Mesh, build_bag};
use play::weapon::names::{Find, WeaponName};
use serde_json::{Map, Value, json};
use sha2::{Digest as _, Sha256};
use shared::digest::Digest;
use shared::js;

use crate::golden::matches_golden;
use crate::support::{flag, matches_reference};

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../client/models")
}

pub static MODELS: LazyLock<GunModels> = LazyLock::new(|| GunModels::load(&folder()).expect("модели собираются"));

fn summary(mesh: &Mesh) -> Value {
    let column = |i: usize| mesh.iter().map(move |vertex| vertex[i]);
    let colors: IndexSet<String> = mesh.iter().map(|vertex| [6, 7, 8].map(|i| js::to_text(vertex[i])).join(" ")).collect();
    let shape: Vec<String> = mesh.iter().flatten().map(|value| js::to_text(js::round(value * 1e4) + 0.0)).collect();
    let hash: String = Sha256::digest(shape.join(",")).iter().map(|byte| format!("{byte:02x}")).collect();
    let low = [0, 1, 2].map(|i| column(i).fold(f64::INFINITY, js::min));
    let high = [0, 1, 2].map(|i| column(i).fold(f64::NEG_INFINITY, js::max));
    let normals = [3, 4, 5].map(|i| column(i).map(f64::abs).sum::<f64>());
    json!({
        "vertices": mesh.len(),
        "low": low,
        "high": high,
        "normals": normals,
        "colors": colors.into_iter().collect::<Vec<_>>(),
        "shape": hash,
    })
}

#[test]
fn build_every_gun_mesh_as_before() {
    for &name in WeaponName::ALL {
        // Arrange
        let models = &*MODELS;

        // Act
        let built = models.parts(name);

        // Assert
        let parts: Map<String, Value> = built.iter().map(|(part, mesh)| (part.key().to_owned(), summary(mesh))).collect();
        matches_golden(&format!("weapon/models-{}", name.key()), &parts.into());
    }
}

#[test]
fn build_crate_with_every_gun_mesh_as_before() {
    for name in found() {
        // Arrange
        let models = &*MODELS;

        // Act
        let mesh = models.crate_mesh(CrateKind::Weapon(name));

        // Assert
        matches_golden(&format!("weapon/models-crate-{}", name.key()), &summary(&mesh));
    }
}

#[test]
fn build_all_meshes_match_old_game_exactly() {
    // Arrange
    let digest = |mesh: &Mesh| {
        let mut digest = Digest::new();
        digest.numbers(mesh.as_flattened());
        digest
    };
    let crates = [
        ("pistol", CrateKind::Weapon(WeaponName::Pistol)),
        ("rifle", CrateKind::Weapon(WeaponName::Rifle)),
        ("medkit", CrateKind::Medkit),
        ("module", CrateKind::Module),
    ];

    // Act
    let crates = crates.map(|(name, kind)| (format!("crate-{name}"), digest(&MODELS.crate_mesh(kind))));
    let bags = [false, true].map(|open| (format!("bag-{open}"), digest(&build_bag(open))));
    let pictures = Find::ALL.iter().map(|&find| {
        let picture = MODELS.picture(find).expect("модуль куда-то встаёт");
        let mut all = digest(&picture.mesh);
        all.number(flag(picture.behind));
        (format!("picture-{}", find.key()), all)
    });
    let guns = WeaponName::ALL.iter().map(|&name| {
        let mut parts = MODELS.parts(name);
        parts.sort_by(|a, _, b, _| a.key().cmp(b.key()));
        let mut all = Digest::new();
        for (part, mesh) in &parts {
            all.text(part.key()).numbers(mesh.as_flattened());
        }
        (format!("gun-{}", name.key()), all)
    });

    // Assert
    matches_reference("models", crates.into_iter().chain(bags).chain(pictures).chain(guns));
}
