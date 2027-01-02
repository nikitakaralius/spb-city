//! Те же сцены, что `game/tools/sound-samples`, только на новом звуке.
#![allow(dead_code)]

pub mod graphs;
pub mod town;

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use shared::random::{Random, SeededRandom};
use sound::city::VolumeMemory;
use sound::files::{Folder, Library, Pending, Shelf};
use sound::graph::{Buffer, Context};

pub const RATE: f64 = 48000.0;
pub const STEP: usize = 1024;

pub type Sides = [Vec<f32>; 2];

/// Одна случайность на всех, как `Math.random`. `next` подкладывает ближайшее число.
#[derive(Clone)]
pub struct Dice(Rc<RefCell<(SeededRandom, Option<f64>)>>);

impl Dice {
    pub fn new(seed: u32) -> Self {
        Self(Rc::new(RefCell::new((SeededRandom::new(seed), None))))
    }

    pub fn put(&self, next: f64) {
        self.0.borrow_mut().1 = Some(next);
    }
}

impl Random for Dice {
    fn unit(&mut self) -> f64 {
        let mut dice = self.0.borrow_mut();
        let next = dice.1.take();
        next.unwrap_or_else(|| dice.0.unit())
    }
}

pub struct NoMemory;

impl VolumeMemory for NoMemory {
    fn read(&self) -> Option<String> {
        None
    }

    fn write(&mut self, _: &str) {}
}

/// Настоящие записи, но приходят они только между шагами.
pub struct StepShelf {
    library: Library,
    clips: RefCell<Vec<Pending<Buffer>>>,
    texts: RefCell<Vec<Pending<String>>>,
}

impl StepShelf {
    pub fn new(context: &Context) -> Self {
        let sounds = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../client/sounds");
        Self { library: Library::new(context, Folder(sounds)), clips: RefCell::default(), texts: RefCell::default() }
    }

    pub fn settle(&self) {
        for clip in self.clips.take() {
            clip.wait();
        }
        for text in self.texts.take() {
            text.wait();
        }
    }
}

impl Shelf for StepShelf {
    fn clip(&self, name: &str) -> Pending<Buffer> {
        let clip = self.library.clip(name);
        self.clips.borrow_mut().push(clip.clone());
        clip
    }

    fn text(&self, file: &str) -> Pending<String> {
        let text = self.library.text(file);
        self.texts.borrow_mut().push(text.clone());
        text
    }
}
