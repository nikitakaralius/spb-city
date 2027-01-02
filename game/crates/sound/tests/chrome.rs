//! Сцены звучат так же громко, как старая игра в Chrome. Сверка по отсчётам: `cargo run --release -p sound --example compare`.
#![cfg(not(target_arch = "wasm32"))]

mod support;

use std::collections::BTreeMap;

use support::{Sides, graphs, town};

const WINDOW: usize = 8192;
const CLOSE: f64 = 0.0002;

fn loudness(side: &[f32]) -> Vec<f64> {
    side.as_chunks::<WINDOW>()
        .0
        .iter()
        .map(|part| (part.iter().map(|&value| f64::from(value).powi(2)).sum::<f64>() / WINDOW as f64).sqrt())
        .collect()
}

fn gap(name: &str, sides: &Sides) -> f64 {
    let wanted: BTreeMap<String, [Vec<f64>; 2]> = serde_json::from_str(include_str!("chrome.json")).unwrap();
    let ours = [loudness(&sides[0]), loudness(&sides[1])];
    assert_eq!(ours.each_ref().map(Vec::len), wanted[name].each_ref().map(Vec::len), "{name}");
    ours.iter().flatten().zip(wanted[name].iter().flatten()).map(|(ours, wanted)| (ours - wanted).abs()).fold(0.0, f64::max)
}

#[test]
fn render_single_nodes_matches_chrome() {
    for name in graphs::NAMES {
        // Act
        let sides = graphs::render(name);

        // Assert
        assert!(gap(name, &sides) < CLOSE, "{name}: {}", gap(name, &sides));
    }
}

#[test]
fn render_game_scenes_match_chrome_and_never_clip() {
    for (name, scene) in town::scenes() {
        // Act
        let sides = town::render(&scene);

        // Assert
        let peak = sides.iter().flatten().fold(0f32, |peak, value| peak.max(value.abs()));
        assert!(gap(&name, &sides) < CLOSE, "{name}: {}", gap(&name, &sides));
        assert!(peak > 0.05 && peak < 1.0, "{name}: {peak}");
    }
}
