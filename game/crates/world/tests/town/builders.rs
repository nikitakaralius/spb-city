use std::sync::Arc;
use std::time::{Duration, Instant};

use canvas::Studio;
use city::tiles::CityGenerator;
use render::tiles::TileLayer;
use world::town::{BuilderThreads, BuiltTile, SlowBuilder, TileBuilder, TileJob};

use crate::kit::open_plan;

const LONGEST_WAIT: Duration = Duration::from_secs(60);

fn generator() -> CityGenerator {
    CityGenerator::new(Arc::new(open_plan()), Studio::with_builtin_fonts())
}

/// Ждёт все заказанные плитки и отдаёт их по порядку номеров.
fn build_all(builder: &mut dyn TileBuilder, jobs: &[TileJob]) -> Vec<String> {
    jobs.iter().for_each(|&job| builder.start(job));
    let (started, mut built) = (Instant::now(), Vec::new());
    while built.len() < jobs.len() {
        assert!(started.elapsed() < LONGEST_WAIT, "плитки не построились");
        built.extend(builder.take_built());
        std::thread::sleep(Duration::from_millis(1));
    }
    let print = |tile: &BuiltTile| format!("{:x}", md5::compute(format!("{tile:?}")));
    let mut prints: Vec<_> = built.iter().map(|tile| (tile.job().tile, print(tile))).collect();
    prints.sort();
    prints.into_iter().map(|(tile, print)| format!("{tile} {print}")).collect()
}

#[test]
fn build_in_threads_gives_same_tiles_as_in_frame() {
    // Arrange
    let jobs: Vec<TileJob> = (2427..2431).map(|tile| TileJob { layer: TileLayer::City, tile }).collect();
    let mut threads = BuilderThreads::open(generator, 3);
    let mut slow = SlowBuilder::new(generator());

    // Act
    let in_threads = build_all(&mut threads, &jobs);
    threads.set_size(1);
    let by_one = build_all(&mut threads, &jobs);
    let in_frame = build_all(&mut slow, &jobs);

    // Assert
    assert_eq!(in_threads, in_frame);
    assert_eq!(by_one, in_frame);
    assert_eq!((threads.size(), threads.idle()), (1, 1));
}
