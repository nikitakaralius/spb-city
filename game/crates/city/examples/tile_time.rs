//! Время сборки плиток: `cargo run --release -p city --example tile_time [кругов]`. Пара к tools/tiles-time.ts.
//! Холст для отпечатков почти ничего не стоит, настоящий рисует маску земли и вывески.

#[path = "../tests/plan_kit/mod.rs"]
mod plan_kit;
#[path = "../tests/tile_kit/mod.rs"]
mod tile_kit;

use std::hint::black_box;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use canvas::Studio;
use city::tiles::{CityGenerator, CityPlan};
use tile_kit::golden_tiles;

const CENTRE: usize = 5;

fn milliseconds(work: impl FnOnce()) -> f64 {
    let start = Instant::now();
    work();
    start.elapsed().as_secs_f64() * 1000.0
}

fn build(generator: &mut CityGenerator, tile: usize, kind: usize) {
    if kind == 0 {
        black_box(generator.building_tile(tile));
    } else {
        black_box(generator.street_tile(tile));
    }
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

fn show(values: &[f64]) -> String {
    values.iter().map(|value| format!("{value:.1}")).collect::<Vec<_>>().join(" ")
}

fn measure(name: &str, plan: &Arc<CityPlan>, studio: Studio, rounds: usize) {
    let tiles = golden_tiles();
    let mut generator = CityGenerator::new(plan.clone(), studio);
    let mut times = [0, 1].map(|_| vec![vec![]; tiles.len()]);
    for _ in 0..=rounds {
        for (place, &tile) in tiles.iter().enumerate() {
            for (kind, times) in times.iter_mut().enumerate() {
                times[place].push(milliseconds(|| build(&mut generator, tile, kind)));
            }
        }
    }
    for (kind, times) in times.iter().enumerate() {
        let first: Vec<f64> = times.iter().map(|list| list[0]).collect();
        let median = |list: &Vec<f64>| {
            let mut warm = list[1..].to_vec();
            warm.sort_by(f64::total_cmp);
            warm[warm.len() / 2]
        };
        let warm: Vec<f64> = times.iter().map(median).collect();
        for (title, values) in [("первый раз".to_string(), first), (format!("медиана {rounds} кругов"), warm)] {
            let (centre, city) = (mean(&values[..CENTRE]), mean(&values[CENTRE..]));
            println!("{name}, вид {kind}, {title}: центр {centre:.2} мс, весь город {city:.2} мс\n  {}", show(&values));
        }
    }
}

/// Плитки вокруг центра, кроме эталонных, обоих видов, на `threads` потоках.
fn measure_threads(name: &str, plan: &Arc<CityPlan>, studio: Studio, threads: usize) {
    let around = (-5..5).flat_map(|row: isize| (-5..5).map(move |column| (2428 + row * 65 + column) as usize));
    let tiles: Vec<usize> = around.filter(|tile| !golden_tiles().contains(tile)).collect();
    let next = AtomicUsize::new(0);
    let source = CityGenerator::new(plan.clone(), studio);
    let time = milliseconds(|| {
        std::thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(|| {
                    let mut generator = source.fork();
                    while let Some(&tile) = tiles.get(next.fetch_add(1, Ordering::Relaxed)) {
                        build(&mut generator, tile, 0);
                        build(&mut generator, tile, 1);
                    }
                });
            }
        });
    });
    println!("{name}, плиток центра {}, оба вида, потоков {threads}: {time:.0} мс", tiles.len());
}

fn main() {
    let rounds = std::env::args().nth(1).and_then(|rounds| rounds.parse().ok()).unwrap_or(7);
    let mut plan = None;
    println!("город готов за {:.0} мс", milliseconds(|| plan = Some(Arc::new(plan_kit::open_plan()))));
    let Some(plan) = plan else { return };
    measure("холст отпечатков", &plan, Studio::fingerprint(), rounds);
    measure("настоящий холст", &plan, Studio::with_builtin_fonts(), rounds);
    for threads in [1, 4, std::thread::available_parallelism().map_or(8, usize::from)] {
        measure_threads("холст отпечатков", &plan, Studio::fingerprint(), threads);
        measure_threads("настоящий холст", &plan, Studio::with_builtin_fonts(), threads);
    }
}
