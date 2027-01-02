use std::collections::VecDeque;

use indexmap::IndexSet;
use render::tiles::TileLayer;
use shared::digest::{Dice, Digest};
use world::town::{
    BuiltTile, KeptPlace, StreamCenter, StreamScene, Streaming, TileBuilder, TileJob, TileShelf, are_tiles_ready, loaded_distance,
    tiles_around,
};

use crate::kit::{Clock, Walker, print_of};

#[derive(Default)]
struct Shelf {
    city: IndexSet<usize>,
    detail: IndexSet<usize>,
    dropped: Vec<f64>,
    waiting: usize,
}

impl Shelf {
    fn layer(&mut self, layer: TileLayer) -> &mut IndexSet<usize> {
        if layer == TileLayer::City { &mut self.city } else { &mut self.detail }
    }
}

impl TileShelf for Shelf {
    fn has(&self, job: TileJob) -> bool {
        if job.layer == TileLayer::City { self.city.contains(&job.tile) } else { self.detail.contains(&job.tile) }
    }

    fn numbers(&self, layer: TileLayer) -> Vec<usize> {
        if layer == TileLayer::City { self.city.iter().copied().collect() } else { self.detail.iter().copied().collect() }
    }

    fn remove(&mut self, job: TileJob) {
        self.layer(job.layer).shift_remove(&job.tile);
        self.dropped.push(job.tile as f64);
    }

    fn waiting(&self) -> usize {
        self.waiting
    }
}

/// Строители, которые сдают плитку, когда попросит тест.
struct Builders {
    started: VecDeque<TileJob>,
    size: usize,
}

impl TileBuilder for Builders {
    fn idle(&self) -> usize {
        self.size - self.started.len()
    }

    fn start(&mut self, job: TileJob) {
        self.started.push_back(job);
    }

    fn take_built(&mut self) -> Vec<BuiltTile> {
        vec![]
    }

    fn set_size(&mut self, builders: usize) {
        self.size = builders;
    }

    fn size(&self) -> usize {
        self.size
    }
}

fn row(job: &TileJob) -> [f64; 2] {
    [job.tile as f64, if job.layer == TileLayer::Detail { 1.0 } else { 0.0 }]
}

#[test]
fn step_long_walk_orders_and_drops_same_tiles_as_old_game() {
    // Arrange
    let mut dice = Dice::new(301);
    let mut digest = Digest::new();
    let (mut walker, mut clock, mut shelf) = (Walker::new(), Clock(0.0), Shelf::default());
    let mut builders = Builders { started: VecDeque::new(), size: 3 };
    let mut streaming = Streaming::default();
    let mut orders = 0;

    // Act
    for step in 0..24000 {
        if step % 1500 == 0 {
            walker.shuffle_device(&mut dice);
        }
        walker.walk(&mut dice, &mut clock);
        walker.view.is_jumping = dice.below(20) == 0;
        walker.view.is_veiled = dice.below(40) == 0;
        let is_world_ready = dice.below(10) > 0;
        let is_building_landmarks = dice.below(3) == 0;
        let is_on_hold = dice.below(50) == 0;
        shelf.waiting = if dice.below(8) == 0 { 2 } else { 0 };
        let [x, y] = [walker.view.x, walker.view.y];
        if dice.below(300) == 0 {
            let count = dice.below(3);
            let mut center = || StreamCenter {
                x: x + dice.between(-3000.0, 3000.0),
                y: y + dice.between(-3000.0, 3000.0),
                far: dice.between(500.0, 2200.0),
                near: 720.0,
                penalty: 0.0,
            };
            streaming.set_extra((0..count).map(|_| center()).collect());
        }
        if dice.below(500) == 0 {
            let count = dice.below(3);
            let mut place = || KeptPlace {
                x: x + dice.between(-3000.0, 3000.0),
                y: y + dice.between(-3000.0, 3000.0),
                height: dice.between(2.0, 400.0),
            };
            streaming.kept = (0..count).map(|_| place()).collect();
        }
        for _ in 0..dice.below(4) {
            let Some(job) = builders.started.pop_front() else { break };
            streaming.settle(job);
            shelf.layer(job.layer).insert(job.tile);
        }
        let before = builders.started.len();
        let scene = StreamScene {
            view: &walker.view,
            graphics: &walker.graphics,
            is_world_ready,
            is_building_landmarks,
            is_on_hold,
            has_much_memory: walker.has_much_memory,
        };
        streaming.step(&scene, &mut shelf, &mut builders, &mut || clock.now());
        let jobs: Vec<f64> = builders.started.iter().skip(before).flat_map(row).collect();
        orders += jobs.len() / 2;
        digest.numbers(&jobs).numbers(&std::mem::take(&mut shelf.dropped));
        digest.numbers(&[streaming.missing(), shelf.city.len(), shelf.detail.len()].map(|count| count as f64));
        if step % 20 == 0 {
            let ready = [(520.0, 250.0), (1100.0, 400.0)]
                .map(|(far, near)| f64::from(u8::from(are_tiles_ready(&|job| shelf.has(job), x, y, far, near))));
            digest.numbers(&[loaded_distance(&scene, &|job| shelf.has(job)), ready[0], ready[1]]);
        }
    }
    for [x, y, far, near] in [[0.0, 0.0, 900.0, 500.0], [-14800.0, 16200.0, 520.0, 250.0], [3000.5, -700.0, 380.0, 130.0]] {
        digest.numbers(&tiles_around(x, y, far, near).iter().flat_map(row).collect::<Vec<_>>());
    }

    // Assert
    assert_eq!(orders, print_of("orders"));
    assert_eq!(digest.hex(), print_of("queue"));
}
