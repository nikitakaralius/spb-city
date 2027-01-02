//! Свой движок звука. Игра шлёт команды, звуковой поток их выполняет и считает блоки по 128 отсчётов.

mod analyser;
mod biquad;
mod compressor;
mod convolver;
mod engine;
mod handles;
pub mod motor;
mod oscillator;
mod simple;
mod source;
mod speakers;
mod timeline;
mod waves;

pub use handles::{Analyser, Buffer, Compressor, Context, Filter, Gain, Motor, Node, Oscillator, Panner, Param, Source, Studio};
pub(crate) use timeline::Event;

pub mod journal_types {
    pub use super::engine::Target;
    pub use super::source::{Circle, Start};
    pub use super::timeline::Event;
}

/// Сколько отсчётов считается за раз.
pub(crate) const BLOCK: usize = 128;

/// Кусок звука: один или два канала.
pub(crate) struct Block {
    pub channels: usize,
    pub silent: bool,
    pub data: [[f32; BLOCK]; 2],
}

impl Block {
    pub const fn new() -> Self {
        Self { channels: 1, silent: true, data: [[0.0; BLOCK]; 2] }
    }

    pub fn hush(&mut self, channels: usize) {
        self.channels = channels;
        if !self.silent {
            self.data = [[0.0; BLOCK]; 2];
            self.silent = true;
        }
    }

    /// Прибавляет другой кусок: моно ложится в оба канала.
    pub fn add(&mut self, other: &Self) {
        if other.channels > self.channels {
            self.data[1] = self.data[0];
            self.channels = 2;
        }
        if other.silent {
            return;
        }
        self.silent = false;
        for channel in 0..self.channels {
            let from = &other.data[channel.min(other.channels - 1)];
            for (sum, value) in self.data[channel].iter_mut().zip(from) {
                *sum += value;
            }
        }
    }

    pub fn mono(&self, at: usize) -> f32 {
        if self.channels == 1 { self.data[0][at] } else { 0.5 * (self.data[0][at] + self.data[1][at]) }
    }
}

/// Значения параметра на каждый отсчёт блока.
pub(crate) struct Lane {
    pub values: [f32; BLOCK],
    pub steady: bool,
}

/// Какой блок считается: номер первого отсчёта и частота.
#[derive(Clone, Copy)]
pub(crate) struct Moment {
    pub frame: u64,
    pub rate: f64,
}

impl Moment {
    pub fn seconds(self) -> f64 {
        self.frame as f64 / self.rate
    }
}

/// Узел графа внутри звукового потока.
pub(crate) trait Process: Send {
    /// Параметры меняются раз в блок, а не на каждом отсчёте.
    fn is_slow(&self) -> bool {
        false
    }

    /// Возвращает, звучит ли узел сам по себе: источник ещё не доиграл, хвост ещё не затих.
    fn process(&mut self, input: &Block, lanes: &[Lane], outputs: &mut [Block], moment: Moment) -> bool;

    /// `speed` это первый параметр узла в эту минуту.
    fn start(&mut self, _start: source::Start, _speed: f32) {}

    fn stop(&mut self, _at: f64) {}
}
