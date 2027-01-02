//! Свёртка с отзвуком места кусками по 128 отсчётов, без задержки.

use std::sync::Arc;

use realfft::num_complex::Complex32;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};

use super::{BLOCK, Block, Lane, Moment, Process};

const SIZE: usize = BLOCK * 2;
const BINS: usize = BLOCK + 1;
/// -58 децибел.
const CALIBRATION: f32 = 0.001_258_925_4;
const CALIBRATION_RATE: f32 = 44100.0;
const LEAST_POWER: f32 = 0.000125;

#[derive(Clone)]
struct Spectrum {
    re: [f32; BINS],
    im: [f32; BINS],
}

impl Spectrum {
    const ZERO: Self = Self { re: [0.0; BINS], im: [0.0; BINS] };

    fn of(transform: &dyn RealToComplex<f32>, samples: &mut [f32; SIZE]) -> Self {
        let mut bins = [Complex32::default(); BINS];
        let mut spectrum = Self::ZERO;
        // длины постоянные и всегда подходят
        if transform.process(samples, &mut bins).is_ok() {
            for (index, bin) in bins.iter().enumerate() {
                spectrum.re[index] = bin.re;
                spectrum.im[index] = bin.im;
            }
        }
        spectrum
    }

    fn add_product(&mut self, a: &Self, b: &Self) {
        for index in 0..BINS {
            self.re[index] += a.re[index] * b.re[index] - a.im[index] * b.im[index];
            self.im[index] += a.re[index] * b.im[index] + a.im[index] * b.re[index];
        }
    }
}

struct Ear {
    answer: Vec<Spectrum>,
    heard: Vec<Spectrum>,
    last: [f32; BLOCK],
}

pub(crate) struct Room {
    ears: [Ear; 2],
    forward: Arc<dyn RealToComplex<f32>>,
    back: Arc<dyn ComplexToReal<f32>>,
    place: usize,
    quiet: usize,
}

/// Отзвуки разной громкости звучат примерно одинаково громко: так делает `ConvolverNode`.
fn even_out(channels: &[&[f32]], rate: f32) -> f32 {
    let count = channels.iter().map(|samples| samples.len()).sum::<usize>();
    let sum: f32 = channels.iter().map(|samples| samples.iter().map(|value| value * value).sum::<f32>()).sum();
    let power = (sum / count as f32).sqrt();
    let power = if power.is_finite() { power.max(LEAST_POWER) } else { LEAST_POWER };
    CALIBRATION / power * (CALIBRATION_RATE / rate)
}

impl Room {
    pub fn new(channels: &[Arc<[f32]>], rate: f64) -> Self {
        let mut planner = RealFftPlanner::<f32>::new();
        let (forward, back) = (planner.plan_fft_forward(SIZE), planner.plan_fft_inverse(SIZE));
        let sides = [&*channels[0], &*channels[channels.len() - 1]];
        let scale = even_out(&channels.iter().map(|samples| &**samples).collect::<Vec<_>>(), rate as f32) / SIZE as f32;
        let ears = sides.map(|samples| {
            let answer: Vec<Spectrum> = samples
                .chunks(BLOCK)
                .map(|chunk| {
                    let mut padded = [0.0; SIZE];
                    for (to, from) in padded.iter_mut().zip(chunk) {
                        *to = from * scale;
                    }
                    Spectrum::of(&*forward, &mut padded)
                })
                .collect();
            Ear { heard: vec![Spectrum::ZERO; answer.len()], answer, last: [0.0; BLOCK] }
        });
        Self { ears, forward, back, place: 0, quiet: usize::MAX / 2 }
    }
}

impl Process for Room {
    fn process(&mut self, input: &Block, _: &[Lane], outputs: &mut [Block], _: Moment) -> bool {
        let output = &mut outputs[0];
        let length = self.ears[0].answer.len();
        self.quiet = if input.silent { self.quiet.saturating_add(1) } else { 0 };
        if self.quiet > length + 1 {
            output.hush(2);
            return false;
        }
        output.channels = 2;
        output.silent = false;
        for (side, ear) in self.ears.iter_mut().enumerate() {
            let now = &input.data[side.min(input.channels - 1)];
            let mut samples = [0.0; SIZE];
            samples[..BLOCK].copy_from_slice(&ear.last);
            samples[BLOCK..].copy_from_slice(now);
            ear.last = *now;
            ear.heard[self.place] = Spectrum::of(&*self.forward, &mut samples);

            let mut sum = Spectrum::ZERO;
            let (recent, old) = ear.heard.split_at(self.place + 1);
            for (heard, answer) in recent.iter().rev().chain(old.iter().rev()).zip(&ear.answer) {
                sum.add_product(heard, answer);
            }
            let mut bins = [Complex32::default(); BINS];
            for (index, bin) in bins.iter_mut().enumerate() {
                *bin = Complex32::new(sum.re[index], sum.im[index]);
            }
            bins[0].im = 0.0;
            bins[BLOCK].im = 0.0;
            if self.back.process(&mut bins, &mut samples).is_ok() {
                output.data[side].copy_from_slice(&samples[BLOCK..]);
            }
        }
        self.place = (self.place + 1) % length;
        true
    }
}
