//! Сверка сеток машин, автобусов, трамваев и судов со старой игрой бит в бит.
//! Отпечатки снимает `game/tools/traffic-models-reference.ts`.

use serde_json::{Value, json};
use shared::digest::Digest;
use shared::geometry::PropMesh;
use world::traffic::models::{Detail, VehicleKind, build_far_car, build_gull, build_tram_door_leaf, build_tram_salon};

fn reference() -> serde_json::Map<String, Value> {
    serde_json::from_str(include_str!("traffic_models.json")).unwrap()
}

fn digest_of<const N: usize>(rows: &[[f64; N]]) -> String {
    let numbers: Vec<f64> = rows.iter().flatten().map(|&number| f64::from(number as f32)).collect();
    Digest::new().numbers(&numbers).hex()
}

fn print_of(mesh: &PropMesh) -> Value {
    json!([
        mesh.positions.len(),
        mesh.indices.len(),
        digest_of(&mesh.positions),
        digest_of(&mesh.normals),
        digest_of(&mesh.colors),
        Digest::new().numbers(&mesh.indices).hex(),
    ])
}

fn mismatches(meshes: impl Iterator<Item = (String, PropMesh)>) -> Vec<String> {
    let reference = reference();
    meshes
        .filter_map(|(name, mesh)| {
            let (expected, actual) = (&reference[&name], print_of(&mesh));
            (*expected != actual).then(|| format!("{name}: было {expected}, стало {actual}"))
        })
        .collect()
}

#[test]
fn build_vehicle_in_every_detail_matches_old_game() {
    // Arrange
    let reference = reference();
    let wanted = [(Detail::Full, "full"), (Detail::Medium, "medium"), (Detail::Low, "low")];
    let meshes = VehicleKind::ALL
        .iter()
        .flat_map(|kind| wanted.iter().map(move |(detail, suffix)| (format!("{} {suffix}", kind.index()), *kind, *detail)));

    // Act
    let wrong = mismatches(meshes.filter(|(name, ..)| reference.contains_key(name)).map(|(name, kind, detail)| (name, kind.build(detail))));

    // Assert
    assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn build_tram_parts_and_far_car_matches_old_game() {
    // Arrange
    let meshes = [("farCar", build_far_car()), ("door", build_tram_door_leaf()), ("salon", build_tram_salon()), ("gull", build_gull())];

    // Act
    let wrong = mismatches(meshes.into_iter().map(|(name, mesh)| (name.to_owned(), mesh)));

    // Assert
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
