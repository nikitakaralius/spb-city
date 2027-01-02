//! Сверка атласов листвы и фасадов с `client/tests/golden/engine/atlases.json`: холст для сверки вместо рисования мешает вызовы в число.
#![cfg(target_arch = "aarch64")]

use canvas::Studio;
use city::props::{build_facade_atlas, build_foliage_atlas};
use serde_json::{Value, json};

/// Отпечаток массива байтов из `client/tests/support/worker-stand.ts`.
fn print(data: &[u8]) -> String {
    let mut text = format!("Uint8Array{}", data.len()).into_bytes();
    text.extend_from_slice(data);
    format!("{:x}", md5::compute(text))[..12].to_owned()
}

#[test]
fn draw_atlases_для_компьютера_как_в_старой_игре() {
    // Arrange
    let reference: Value = serde_json::from_str(include_str!("../../../../client/tests/golden/engine/atlases.json")).unwrap();
    let studio = Studio::fingerprint();

    // Act
    let atlases = [build_facade_atlas(&studio), build_foliage_atlas(&studio, 2048)].map(|atlas| print(&atlas));

    // Assert
    assert_eq!(json!([{ "0": atlases[0], "1": atlases[1] }]), reference);
}
