//! Те же сцены, что `game/tools/sound-samples`, только на новом звуке.
#![allow(dead_code)]

#[cfg(not(target_arch = "wasm32"))]
pub mod graphs;
#[cfg(not(target_arch = "wasm32"))]
mod shelf;
pub mod town;

use std::cell::RefCell;
use std::rc::Rc;

use shared::random::{Random, SeededRandom};
use sound::city::VolumeMemory;

#[cfg(not(target_arch = "wasm32"))]
pub use shelf::StepShelf;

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
