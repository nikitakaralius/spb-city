use std::collections::VecDeque;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread;

use city::tiles::CityGenerator;
use render::tiles::TileLayer;

use super::builder::{BuiltTile, TileBuilder, TileJob};

#[derive(Default)]
struct Board {
    jobs: VecDeque<TileJob>,
    /// сколько потоков должно остаться и сколько сейчас живы
    wanted: usize,
    alive: usize,
    busy: usize,
}

#[derive(Default)]
struct Shared {
    board: Mutex<Board>,
    changed: Condvar,
}

/// Строит плитки своими потоками, у каждого свой генератор.
pub struct BuilderThreads {
    source: CityGenerator,
    shared: Arc<Shared>,
    sender: Sender<BuiltTile>,
    built: Receiver<BuiltTile>,
}

impl Shared {
    fn with<R>(&self, work: impl FnOnce(&mut Board) -> R) -> R {
        work(&mut self.board.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Ждёт заказ. None: поток больше не нужен.
    fn next_job(&self) -> Option<TileJob> {
        let mut board = self.board.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            if board.alive > board.wanted {
                board.alive -= 1;
                return None;
            }
            if let Some(job) = board.jobs.pop_front() {
                board.busy += 1;
                return Some(job);
            }
            board = self.changed.wait(board).unwrap_or_else(PoisonError::into_inner);
        }
    }
}

fn build(generator: &mut CityGenerator, job: TileJob) -> BuiltTile {
    let tile = catch_unwind(AssertUnwindSafe(|| match job.layer {
        TileLayer::City => BuiltTile::City(Box::new(generator.building_tile(job.tile))),
        TileLayer::Detail => BuiltTile::Street(Box::new(generator.street_tile(job.tile))),
    }));
    tile.unwrap_or_else(|_| {
        // холсты могли остаться недорисованными
        *generator = generator.fork();
        BuiltTile::Failed(job)
    })
}

impl BuilderThreads {
    pub fn new(source: CityGenerator, threads: usize) -> Self {
        let (sender, built) = channel();
        let mut pool = Self { source, shared: Arc::default(), sender, built };
        pool.set_size(threads);
        pool
    }

    fn spawn(&self) {
        let (shared, sender, mut generator) = (self.shared.clone(), self.sender.clone(), self.source.fork());
        let work = move || {
            while let Some(job) = shared.next_job() {
                let is_heard = sender.send(build(&mut generator, job)).is_ok();
                shared.with(|board| board.busy -= 1);
                if !is_heard {
                    return;
                }
            }
        };
        if let Err(error) = thread::Builder::new().name("плитки".into()).spawn(work) {
            eprintln!("поток плиток не запустился: {error}");
            self.shared.with(|board| board.alive -= 1);
        }
    }
}

impl TileBuilder for BuilderThreads {
    fn idle(&self) -> usize {
        self.shared.with(|board| board.alive.min(board.wanted).saturating_sub(board.busy + board.jobs.len()))
    }

    fn start(&mut self, job: TileJob) {
        self.shared.with(|board| board.jobs.push_back(job));
        self.shared.changed.notify_one();
    }

    fn take_built(&mut self) -> Vec<BuiltTile> {
        self.built.try_iter().collect()
    }

    fn set_size(&mut self, threads: usize) {
        let missing = self.shared.with(|board| {
            board.wanted = threads;
            let missing = threads.saturating_sub(board.alive);
            board.alive += missing;
            missing
        });
        self.shared.changed.notify_all();
        (0..missing).for_each(|_| self.spawn());
    }

    fn size(&self) -> usize {
        self.shared.with(|board| board.wanted)
    }
}

impl Drop for BuilderThreads {
    fn drop(&mut self) {
        self.shared.with(|board| {
            board.wanted = 0;
            board.jobs.clear();
        });
        self.shared.changed.notify_all();
    }
}
