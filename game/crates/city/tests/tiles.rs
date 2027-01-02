//! Сверка плиток с эталонами старой игры: client/tests/golden/engine и client/tests/city/worker.test.ts.

mod plan_kit;
mod tile_kit;

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use canvas::Studio;
use city::tiles::{CityGenerator, TileMesh};
use shared::city::TILE_COUNT;
use tile_kit::{ISLAND_TILE, building_answer, golden_tiles, prints, street_answer};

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
    let mut both_kinds =
        |tile| [prints(&building_answer(&generator.building_tile(tile))), prints(&street_answer(&generator.street_tile(tile)))];
    let answers: Vec<Prints> = golden_tiles().into_iter().flat_map(&mut both_kinds).collect();

    // Assert
    assert_eq!(answers, expected);
}

#[test]
fn построить_плитку_острова_совпадает_с_эталоном_города() {
    // Arrange
    let mut generator = generator();

    // Act
    let houses = prints(&building_answer(&generator.building_tile(ISLAND_TILE)));
    let street = prints(&street_answer(&generator.street_tile(ISLAND_TILE)));

    // Assert
    let picked = ["wallCount", "walls", "roof"].map(|field| houses[field].as_str());
    assert_eq!(picked, ["a088ea2078cd", "d336184777ea", "0d5097bf6779"]);
    let picked = ["ground", "decals", "inst"].map(|field| street[field].as_str());
    assert_eq!(picked, ["cf167400370f", "9f9e9667c51a", "63dbfe207c74"]);
}

fn assert_whole(tile: usize, mesh: &TileMesh) {
    let count = mesh.positions.len() / 4;
    assert_eq!((mesh.normals.len(), mesh.colors.len(), mesh.uvs.len()), (count * 4, count * 4, count * 2), "плитка {tile}");
    assert!(mesh.indices.len().is_multiple_of(3) && mesh.indices.iter().all(|&index| (index as usize) < count), "плитка {tile}");
}

#[test]
fn построить_каждую_плитку_города_получаются_целые_сетки() {
    // Arrange
    let plan = Arc::new(plan_kit::open_plan());
    let (next, built) = (AtomicUsize::new(0), AtomicUsize::new(0));

    // Act, Assert
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                let mut generator = CityGenerator::new(Arc::clone(&plan), Studio::fingerprint());
                while let tile = next.fetch_add(1, Ordering::Relaxed)
                    && tile < TILE_COUNT
                {
                    let houses = generator.building_tile(tile);
                    let street = generator.street_tile(tile);
                    let street_meshes = [&street.ground, &street.decals, &street.snow, &street.solids];
                    let meshes = [&houses.mesh, &houses.land].into_iter().chain(street_meshes).flatten();
                    let whole = meshes.inspect(|mesh| assert_whole(tile, mesh)).count();
                    built.fetch_add(whole, Ordering::Relaxed);
                }
            });
        }
    });
    assert!(built.into_inner() > TILE_COUNT, "плитки пустые");
}
