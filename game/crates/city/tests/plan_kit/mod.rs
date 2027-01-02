//! Общее для сверок генератора: настоящий город, разложенный по плиткам, и отпечатки старой игры.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::sync::LazyLock;

use city::tiles::{CityPlan, Surroundings, TileMesh, ViewCorridor};
use shared::digest::Digest;
use shared::landmarks::Clearing;

fn client_file(name: &str) -> Vec<u8> {
    std::fs::read(format!("{}/../../../client/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// Та же просьба, с которой сняты эталоны: `client/tests/engine/requests/city.json`.
pub static PLAN: LazyLock<CityPlan> = LazyLock::new(open_plan);

pub fn open_plan() -> CityPlan {
    let request: serde_json::Value = serde_json::from_slice(&client_file("tests/engine/requests/city.json")).unwrap();
    let corridor = |spot: &Vec<f64>| ViewCorridor { place: [spot[0], spot[1]], viewer: [spot[2], spot[3]] };
    let corridors: Vec<Vec<f64>> = serde_json::from_value(request["viewCorridors"].clone()).unwrap();
    let clearing = |spot: &Vec<f64>| Clearing {
        wire_radius: spot.get(3).copied().filter(|&radius| radius > 0.0),
        ..Clearing::new(spot[0], spot[1], spot[2])
    };
    let clear_spots: Vec<Vec<f64>> = serde_json::from_value(request["clearSpots"].clone()).unwrap();
    let around = Surroundings {
        clear_spots: clear_spots.iter().map(clearing).collect(),
        view_corridors: corridors.iter().map(corridor).collect(),
        skips_diameter_lamps: request["skipDiameterLamps"].as_bool().unwrap(),
        draws_roof_caps: request["cap"].as_bool().unwrap(),
    };
    CityPlan::open(&client_file("data/city.bin"), &client_file("data/roads/routes.json"), around).unwrap()
}

pub fn assert_print(reference: &str, name: &str, run: impl FnOnce(&mut Digest)) {
    let prints: BTreeMap<String, String> = serde_json::from_str(reference).unwrap();
    let mut digest = Digest::new();
    run(&mut digest);
    assert_eq!(digest.hex(), prints[name], "{name}");
}

/// Списки чисел подряд, у каждого своя длина.
pub fn print_lists<List: AsRef<[T]>, T: Copy + Into<f64>>(digest: &mut Digest, lists: impl IntoIterator<Item = List>) {
    for list in lists {
        digest.numbers(list.as_ref());
    }
}

pub fn flag(value: bool) -> f64 {
    f64::from(u8::from(value))
}

pub fn print_mesh(digest: &mut Digest, mesh: &TileMesh) {
    digest.numbers(&mesh.positions).numbers(&mesh.normals).numbers(&mesh.colors).numbers(&mesh.uvs).numbers(&mesh.indices);
}
