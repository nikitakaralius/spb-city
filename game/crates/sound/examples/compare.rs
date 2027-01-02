//! Сверка со звуком старой игры, который записал `node game/tools/sound-reference.ts`.
//! cargo run --release -p sound --example compare [сцена…]

#[path = "../tests/support/mod.rs"]
mod support;

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

use support::{RATE, STEP, Sides, graphs, town};

/// Самая большая допустимая разница, доля от громкости сцены.
const CLOSE: f64 = 0.001;

fn read(name: &str) -> Option<Sides> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../reference/sound").join(format!("{name}.f32"));
    let bytes = std::fs::read(path).ok()?;
    let samples: Vec<f32> = bytes.as_chunks().0.iter().map(|four| f32::from_le_bytes(*four)).collect();
    let (left, right) = samples.split_at(samples.len() / 2);
    Some([left.to_vec(), right.to_vec()])
}

/// Наш звук кладём рядом с образцом, чтобы послушать или разобрать разницу.
fn save(name: &str, sides: &Sides) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../reference/sound").join(format!("{name}.rust.f32"));
    let bytes: Vec<u8> = sides.iter().flatten().flat_map(|sample| sample.to_le_bytes()).collect();
    if let Err(error) = std::fs::write(&path, bytes) {
        eprintln!("{}: {error}", path.display());
    }
}

fn energy(samples: impl Iterator<Item = f64>, count: usize) -> f64 {
    (samples.map(|value| value * value).sum::<f64>() / count as f64).sqrt()
}

fn compare(name: &str, ours: &Sides) -> bool {
    save(name, ours);
    let Some(theirs) = read(name) else {
        println!("{name}: нет образца");
        return false;
    };
    let pairs = || ours.iter().zip(&theirs).flat_map(|(ours, theirs)| ours.iter().zip(theirs)).map(|(a, b)| (f64::from(*a), f64::from(*b)));
    let count = ours[0].len() * 2;
    let loudness = energy(pairs().map(|(_, b)| b), count);
    let gap = energy(pairs().map(|(a, b)| a - b), count);
    let worst = pairs().map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
    let peak = pairs().map(|(a, _)| a.abs()).fold(0.0, f64::max);
    let loudest = pairs().map(|(_, b)| b.abs()).fold(0.0, f64::max);
    let first = (0..ours[0].len()).find(|&i| (0..2).any(|side| (ours[side][i] - theirs[side][i]).abs() > 0.001));
    let is_close = ours[0].len() == theirs[0].len() && gap <= loudness * CLOSE;
    println!(
        "{name:<11} громкость {loudness:.5}, разница {:.6}% (худший отсчёт {worst:.2e}), пик {peak:.4} и {loudest:.4}, разошлись с {}{}",
        gap / loudness * 100.0,
        first.map_or("нигде".to_owned(), |first| format!("{:.3} с, шаг {}", first as f64 / RATE, first / STEP)),
        if is_close { "" } else { "  ← НЕ СОШЛОСЬ" }
    );
    is_close
}

fn main() -> ExitCode {
    let wanted: Vec<String> = std::env::args().skip(1).collect();
    let is = |name: &str| wanted.is_empty() || wanted.iter().any(|one| one == name);
    let mut is_close = true;
    for name in graphs::NAMES.into_iter().filter(|name| is(name)) {
        is_close &= compare(name, &graphs::render(name));
    }
    for (name, scene) in town::scenes().iter().filter(|(name, _)| is(name)) {
        let start = Instant::now();
        let ours = town::render(scene);
        let share = start.elapsed().as_secs_f64() / (ours[0].len() as f64 / RATE);
        is_close &= compare(name, &ours);
        println!("{:<11} счёт занял {:.1}% от длины звука вместе с загрузкой", "", share * 100.0);
    }
    if is_close { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
