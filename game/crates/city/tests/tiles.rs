//! Сверка плиток с эталонами старой игры: client/tests/golden/engine и client/tests/city/worker.test.ts.

mod plan_kit;
mod tile_kit;

use std::collections::BTreeMap;
use std::sync::Arc;

use canvas::Studio;
use city::tiles::CityGenerator;
use tile_kit::{ISLAND_TILE, building_answer, golden_tiles, prints};

type Prints = BTreeMap<String, String>;

fn generator() -> CityGenerator {
    CityGenerator::new(Arc::new(plan_kit::open_plan()), Studio::fingerprint())
}

fn golden(name: &str) -> Vec<Prints> {
    let path = format!("{}/../../../client/tests/golden/engine/{name}.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn построить_плитки_центра_и_всего_города_совпадает_со_старой_игрой() {
    // Arrange
    let mut generator = generator();
    let expected: Vec<Prints> = [golden("tiles-centre"), golden("tiles-everywhere")].concat();

    // Act
    let answers: Vec<Prints> =
        golden_tiles().into_iter().flat_map(|tile| [prints(&building_answer(&generator.building_tile(tile)))]).collect();

    // Assert
    assert_eq!(answers, expected.into_iter().step_by(2).collect::<Vec<_>>());
}

#[test]
fn построить_плитку_острова_совпадает_с_эталоном_города() {
    // Arrange
    let mut generator = generator();

    // Act
    let houses = prints(&building_answer(&generator.building_tile(ISLAND_TILE)));

    // Assert
    let picked = ["wallCount", "walls", "roof"].map(|field| houses[field].as_str());
    assert_eq!(picked, ["a088ea2078cd", "d336184777ea", "0d5097bf6779"]);
}
