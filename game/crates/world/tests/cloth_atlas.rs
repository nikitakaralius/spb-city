//! Сверка картинок ткани со старой игрой: холст для сверки мешает вызовы в число.
//! Отпечаток снимает `game/tools/cloth-atlas-reference.ts`.

use canvas::Studio;
use serde_json::{Value, json};
use world::props::ClothAtlas;

#[test]
fn paint_atlas_step_by_step_makes_same_calls_as_old_game() {
    // Arrange
    let reference: Value = serde_json::from_str(include_str!("cloth_atlas.json")).unwrap();
    let mut atlas = ClothAtlas::new(&Studio::fingerprint());

    // Act
    let mut steps = 0;
    let picture = loop {
        match atlas.step() {
            Some(picture) => break picture,
            None => steps += 1,
        }
    };

    // Assert
    let print = format!("{:x}", md5::compute(&picture));
    assert_eq!(json!({ "steps": steps, "size": picture.len(), "print": print }), reference);
}
