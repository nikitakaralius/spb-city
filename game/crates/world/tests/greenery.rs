//! Сверка деревьев, кустов и посадок со старой игрой бит в бит.
//! Отпечатки снимает `game/tools/greenery-reference.ts`.

use std::path::Path;

use city::tiles::tile_origin;
use serde_json::{Value, json};
use shared::city::City;
use shared::digest::{Dice, Digest};
use world::props::greenery::{
    PlantKind, PlantMesh, PlantedTile, ScatteredPlant, TREE_SPECIES, build_tree, hedge_sections, pick_tree_species, scatter_plants,
};

fn reference() -> Value {
    serde_json::from_str(include_str!("greenery.json")).unwrap()
}

fn digest_of(numbers: &[f32]) -> String {
    Digest::new().numbers(numbers).hex()
}

fn print_of(mesh: &PlantMesh) -> Value {
    json!([
        mesh.vertex_count(),
        digest_of(&mesh.positions),
        digest_of(&mesh.normals),
        digest_of(&mesh.colors),
        digest_of(&mesh.offsets),
        Digest::new().numbers(&mesh.indices).hex(),
        Digest::new().numbers(&mesh.lite_indices).hex(),
    ])
}

fn open_city() -> City {
    let read = |name: &str| std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../client/data").join(name)).unwrap();
    City::decode(&read("city.bin"), &read("roads/routes.json")).unwrap()
}

#[test]
fn build_every_tree_matches_old_game() {
    // Arrange
    let reference = reference();

    for species in 0..TREE_SPECIES {
        // Act
        let tree = build_tree(species);

        // Assert
        let mut branches = Vec::new();
        for branch in &tree.branches {
            branches.extend(branch.points.iter().flat_map(|point| point.to_array()));
            branches.push(branch.radius);
        }
        let expected = &reference["trees"][species];
        assert_eq!(print_of(&tree.mesh), expected["mesh"], "порода {species}");
        assert_eq!(json!(tree.sphere), expected["sphere"], "порода {species}");
        assert_eq!(json!([tree.branches.len(), Digest::new().numbers(&branches).hex()]), expected["branches"], "порода {species}");
    }
}

#[test]
fn build_every_plant_matches_old_game() {
    // Arrange
    let reference = reference();

    // Act
    let plants = PlantKind::ALL.map(|kind| print_of(&kind.build()));

    // Assert
    assert_eq!(json!(plants), reference["plants"]);
}

#[test]
fn pick_species_and_scatter_plants_matches_old_game() {
    // Arrange
    let (reference, city) = (reference(), open_city());
    let mut dice = Dice::new(7);
    let is_lawn = |x: f64, y: f64| (((x + y * 0.3) / 23.0).floor() + ((y - x * 0.2) / 31.0).floor()) % 3.0 != 0.0;

    // Act
    let picks: Vec<_> = (0..5000)
        .map(|_| {
            let (height, seed) = (dice.between(0.0, 20.0), dice.unit());
            let x = dice.between(-9000.0, 9000.0);
            pick_tree_species(height, seed, [x, dice.between(-9000.0, 9000.0)]) as u32
        })
        .collect();
    let sections: Vec<_> =
        hedge_sections().iter().flat_map(|section| [section.at[0], section.at[1], section.yaw, section.height]).collect();
    // порядок мест тот же, что в скрипте
    let places = [
        [0.0, 0.0],
        [1000.0, 700.0],
        [-700.0, 300.0],
        [1500.0, -600.0],
        [2400.0, -900.0],
        [600.0, -1700.0],
        [4200.0, 900.0],
        [300.0, -9700.0],
        [-4300.0, 800.0],
    ];
    let scattered: serde_json::Map<_, _> = places
        .into_iter()
        .map(|[x, y]| {
            let tile = shared::city::tile_index_at(x, y).unwrap();
            let trunks: Vec<_> = (0..300)
                .map(|_| {
                    let x = dice.between(0.0, 500.0) as f32;
                    [x, dice.between(-500.0, 0.0) as f32]
                })
                .collect();
            let vases: Vec<_> = (0..5)
                .map(|_| {
                    let (x, z) = (dice.between(0.0, 500.0), dice.between(-500.0, 0.0));
                    let height = dice.between(0.5, 1.0);
                    [x, z, height, 0.4, dice.unit()].map(|number| number as f32)
                })
                .collect();
            let plants = scatter_plants(&PlantedTile {
                buildings: &city.buildings,
                tile,
                origin: tile_origin(tile),
                is_lawn: &is_lawn,
                trunks: &trunks,
                vases: &vases,
            });
            let count = |kind: PlantKind| plants.iter().filter(|plant| plant.kind == kind).count();
            let numbers: Vec<_> = plants
                .iter()
                .flat_map(|&ScatteredPlant { kind, x, z, yaw, scale, seed }| [kind.code() as f32, x, z, yaw, scale, seed])
                .collect();
            (tile.to_string(), json!([PlantKind::ALL.map(count), digest_of(&numbers)]))
        })
        .collect();

    // Assert
    assert_eq!(Digest::new().numbers(&picks).hex(), reference["picks"]);
    assert_eq!(json!([hedge_sections().len(), Digest::new().numbers(&sections).hex()]), reference["sections"]);
    assert_eq!(Value::Object(scattered), reference["scattered"]);
}
