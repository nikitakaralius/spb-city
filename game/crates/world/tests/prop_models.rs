//! Сверка моделей предметов, башен и тумб со старой игрой бит в бит.
//! Отпечатки снимает `game/tools/prop-models-reference.ts`.

use serde_json::{Value, json};
use shared::digest::{Dice, Digest};
use shared::geometry::PropMesh;
use shared::js;
use world::props::{InstanceLists, PropModel, TowerKind, TowerSpot, place_parapet_posts, split_towers};

fn reference() -> Value {
    serde_json::from_str(include_str!("prop_models.json")).unwrap()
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

fn print_of_lists(lists: &InstanceLists) -> Value {
    json!([lists.len(), Digest::new().numbers(&lists.places).hex(), Digest::new().numbers(&lists.params).hex()])
}

#[test]
fn build_every_prop_model_matches_old_game() {
    // Arrange
    let reference = reference();
    let expected = reference["models"].as_object().unwrap();

    // Act
    let actual: serde_json::Map<_, _> = PropModel::all().map(|model| (model.name().to_owned(), print_of(&model.build()))).collect();

    // Assert
    let wrong: Vec<_> = expected.iter().filter(|(name, print)| actual.get(*name) != Some(print)).map(|(name, _)| name).collect();
    assert!(wrong.is_empty(), "{wrong:?}");
    assert_eq!(actual.len(), expected.len());
}

#[test]
fn build_towers_in_both_details_matches_old_game() {
    // Arrange
    let reference = reference();

    for (kind, name) in [(TowerKind::PowerPylon, "pylon"), (TowerKind::TowerCrane, "crane")] {
        for is_low_detail in [false, true] {
            // Act
            let mesh = kind.build(is_low_detail);

            // Assert
            assert_eq!(print_of(&mesh), reference["towers"][format!("{name} {is_low_detail}")], "{name} {is_low_detail}");
        }
    }
}

#[test]
fn place_posts_and_split_towers_matches_old_game() {
    // Arrange
    let reference = reference();
    let mut dice = Dice::new(41);
    let mut walls = Vec::new();
    for i in 0..300 {
        let angle = dice.between(0.0, 7.0);
        let (x, y) = (dice.between(-9000.0, 9000.0), dice.between(-9000.0, 9000.0));
        let to = [x + js::cos(angle) * dice.between(0.1, 90.0), y + js::sin(angle) * dice.between(0.1, 90.0)];
        let top = if i % 3 == 0 { 0.9 } else { 1.2 };
        walls.extend([x, y, to[0], to[1], dice.between(0.3, 0.8), top, js::cos(angle), js::sin(angle)].map(|number| number as f32));
    }
    let spots: Vec<_> = (0..200)
        .map(|_| TowerSpot {
            x: dice.between(-6000.0, 6000.0),
            y: dice.between(-6000.0, 6000.0),
            heading: dice.between(-4.0, 4.0),
            scale: dice.between(0.5, 1.5),
        })
        .collect();

    // Act
    let posts = place_parapet_posts([-1500.0, 2500.0], &walls);
    let views = [([0.0, 0.0], [300.0, 2000.0]), ([3000.0, -2000.0], [700.0, 4000.0]), ([-4000.0, 500.0], [1500.0, 9000.0])];
    let splits = views.map(|(at, limits)| split_towers(&spots, at, limits).map(|lists| print_of_lists(&lists)));

    // Assert
    assert_eq!(print_of_lists(&posts), reference["posts"]);
    assert_eq!(json!(splits), reference["splits"]);
}
