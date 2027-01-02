use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};

use super::{BLOCK, Block, Lane, Moment, Process};

/// Последние отсчёты: пишет звуковой поток, читает игра.
pub(crate) struct Tape {
    samples: Vec<AtomicU32>,
    end: AtomicUsize,
}

impl Tape {
    pub fn new(length: usize) -> Arc<Self> {
        Arc::new(Self { samples: (0..length).map(|_| AtomicU32::new(0)).collect(), end: AtomicUsize::new(0) })
    }

    pub fn read(&self) -> Vec<f32> {
        let (length, end) = (self.samples.len(), self.end.load(Relaxed));
        (0..length).map(|index| f32::from_bits(self.samples[(end + index) % length].load(Relaxed))).collect()
    }
}

pub(crate) struct Listener(pub Arc<Tape>);

impl Process for Listener {
    fn process(&mut self, input: &Block, _: &[Lane], outputs: &mut [Block], _: Moment) -> bool {
        let Tape { samples, end } = &*self.0;
        let from = end.load(Relaxed);
        for at in 0..BLOCK {
            let value = if input.silent { 0.0 } else { input.mono(at) };
            samples[(from + at) % samples.len()].store(value.to_bits(), Relaxed);
        }
        end.store((from + BLOCK) % samples.len(), Relaxed);
        outputs[0].hush(1);
        outputs[0].add(input);
        false
    }
}
