use std::f64::consts::PI;

use super::super::FilterKind;
use super::{BLOCK, Block, Lane, Moment, Process};

#[derive(Clone, Copy, Default)]
struct Shape {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
}

impl Shape {
    const fn level(b0: f64) -> Self {
        Self { b0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0 }
    }

    fn scaled([b0, b1, b2, a0, a1, a2]: [f64; 6]) -> Self {
        Self { b0: b0 / a0, b1: b1 / a0, b2: b2 / a0, a1: a1 / a0, a2: a2 / a0 }
    }

    /// Частота в долях половины частоты звука, у срезов резкость в децибелах: так в Web Audio.
    fn new(kind: FilterKind, frequency: f64, q: f64, gain: f64) -> Self {
        let cutoff = frequency.clamp(0.0, 1.0);
        let (sin, cos) = (PI * cutoff).sin_cos();
        let edge = 0.5 * sin * 10f64.powf(-0.05 * q);
        match kind {
            FilterKind::Lowpass if cutoff >= 1.0 => Self::level(1.0),
            FilterKind::Lowpass if cutoff <= 0.0 => Self::level(0.0),
            FilterKind::Lowpass => {
                let beta = 0.5 * (1.0 - cos);
                Self::scaled([beta, 2.0 * beta, beta, 1.0 + edge, -2.0 * cos, 1.0 - edge])
            }
            FilterKind::Highpass if cutoff >= 1.0 => Self::level(0.0),
            FilterKind::Highpass if cutoff <= 0.0 => Self::level(1.0),
            FilterKind::Highpass => {
                let beta = 0.5 * (1.0 + cos);
                Self::scaled([beta, -2.0 * beta, beta, 1.0 + edge, -2.0 * cos, 1.0 - edge])
            }
            FilterKind::Bandpass if cutoff <= 0.0 || cutoff >= 1.0 => Self::level(0.0),
            FilterKind::Bandpass if q <= 0.0 => Self::level(1.0),
            FilterKind::Bandpass => {
                let alpha = sin / (2.0 * q);
                Self::scaled([alpha, 0.0, -alpha, 1.0 + alpha, -2.0 * cos, 1.0 - alpha])
            }
            FilterKind::Highshelf => {
                let a = 10f64.powf(gain / 40.0);
                if cutoff >= 1.0 {
                    return Self::level(1.0);
                }
                if cutoff <= 0.0 {
                    return Self::level(a * a);
                }
                let slope = 2.0 * a.sqrt() * 0.5 * sin * 2f64.sqrt();
                let (plus, minus) = (a + 1.0, a - 1.0);
                Self::scaled([
                    a * (plus + minus * cos + slope),
                    -2.0 * a * (minus + plus * cos),
                    a * (plus + minus * cos - slope),
                    plus - minus * cos + slope,
                    2.0 * (minus - plus * cos),
                    plus - minus * cos - slope,
                ])
            }
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Memory {
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}

impl Memory {
    fn step(&mut self, shape: &Shape, x: f64) -> f64 {
        let y = shape.b0 * x + shape.b1 * self.x1 + shape.b2 * self.x2 - shape.a1 * self.y1 - shape.a2 * self.y2;
        *self = Self { x1: x, x2: self.x1, y1: y, y2: self.y1 };
        y
    }

    fn is_quiet(&self) -> bool {
        [self.x1, self.x2, self.y1, self.y2].iter().all(|value| value.abs() < 1e-9)
    }
}

pub(crate) struct Biquad {
    kind: FilterKind,
    memory: [Memory; 2],
    shape: Shape,
    shaped_by: Option<[f32; 3]>,
}

impl Biquad {
    pub fn new(kind: FilterKind) -> Self {
        Self { kind, memory: Default::default(), shape: Shape::default(), shaped_by: None }
    }

    fn tune(&mut self, lanes: &[Lane], at: usize, rate: f64) {
        let wanted = [lanes[0].values[at], lanes[1].values[at], lanes[2].values[at]];
        if self.shaped_by != Some(wanted) {
            self.shaped_by = Some(wanted);
            let [frequency, q, gain] = wanted.map(f64::from);
            self.shape = Shape::new(self.kind, frequency / (rate / 2.0), q, gain);
        }
    }
}

impl Process for Biquad {
    fn process(&mut self, input: &Block, lanes: &[Lane], outputs: &mut [Block], moment: Moment) -> bool {
        let output = &mut outputs[0];
        if input.silent && self.memory.iter().all(Memory::is_quiet) {
            self.memory = Default::default();
            output.hush(input.channels);
            return false;
        }
        output.channels = input.channels;
        output.silent = false;
        let is_steady = lanes.iter().all(|lane| lane.steady);
        for at in 0..BLOCK {
            if at == 0 || !is_steady {
                self.tune(lanes, at, moment.rate);
            }
            for channel in 0..input.channels {
                output.data[channel][at] = self.memory[channel].step(&self.shape, f64::from(input.data[channel][at])) as f32;
            }
        }
        if input.channels == 1 {
            self.memory[1] = self.memory[0];
        }
        true
    }
}
