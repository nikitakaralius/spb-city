use std::collections::VecDeque;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread;

use city::tiles::CityGenerator;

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

/// Первый генератор: его собирает первый же поток, остальные ждут и берут копию.
enum Source {
    Planned(Box<dyn FnOnce() -> CityGenerator + Send>),
    Ready(CityGenerator),
}

/// Строит плитки своими потоками, у каждого свой генератор.
pub struct BuilderThreads {
    source: Arc<Mutex<Option<Source>>>,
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
    let tile = catch_unwind(AssertUnwindSafe(|| BuiltTile::build(generator, job)));
    tile.unwrap_or_else(|_| {
        // холсты могли остаться недорисованными
        *generator = generator.fork();
        BuiltTile::Failed(job)
    })
}

/// None: план города не собрался, работать не с чем.
fn own_generator(source: &Mutex<Option<Source>>) -> Option<CityGenerator> {
    let mut source = source.lock().unwrap_or_else(PoisonError::into_inner);
    let first = match source.take()? {
        Source::Planned(open) => open(),
        Source::Ready(generator) => generator,
    };
    let own = first.fork();
    *source = Some(Source::Ready(first));
    Some(own)
}

impl BuilderThreads {
    pub fn new(source: CityGenerator, threads: usize) -> Self {
        Self::start_with(Source::Ready(source), threads)
    }

    /// `open` зовут уже в потоке: план города собирается не мгновенно.
    pub fn open(open: impl FnOnce() -> CityGenerator + Send + 'static, threads: usize) -> Self {
        Self::start_with(Source::Planned(Box::new(open)), threads)
    }

    fn start_with(source: Source, threads: usize) -> Self {
        let (sender, built) = channel();
        let mut pool = Self { source: Arc::new(Mutex::new(Some(source))), shared: Arc::default(), sender, built };
        pool.set_size(threads);
        pool
    }

    fn spawn(&self) {
        let (shared, sender, source) = (self.shared.clone(), self.sender.clone(), self.source.clone());
        let work = move || {
            let Some(mut generator) = own_generator(&source) else {
                shared.with(|board| board.alive -= 1);
                return;
            };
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
