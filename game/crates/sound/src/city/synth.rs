//! Простые звуки, из которых собраны остальные: тон и всплеск шума.

use shared::js;
use shared::random::Random;

use crate::graph::{Buffer, Context, FilterKind, Node, Wave};

/// Белый шум по кругу: стык начала с концом сглажен.
pub(super) fn make_noise(context: &Context, seconds: f64, random: &mut dyn Random) -> Buffer {
    let mut samples: Vec<f32> = (0..(seconds * context.rate()) as usize).map(|_| (random.unit() * 2.0 - 1.0) as f32).collect();
    let fade = 2000;
    let tail = samples.len() - fade;
    for i in 0..fade {
        let part = i as f64 / fade as f64;
        samples[i] = (f64::from(samples[i]) * part + f64::from(samples[tail + i]) * (1.0 - part)) as f32;
    }
    context.buffer("noise", vec![samples])
}

#[derive(Clone, Copy)]
pub(super) struct ToneShape {
    pub frequency: f64,
    pub duration: f64,
    pub level: f64,
    pub pan: f64,
    pub wave: Wave,
    /// К какой высоте съезжает.
    pub end: Option<f64>,
}

#[derive(Clone, Copy)]
pub(super) struct NoiseShape {
    pub frequency: f64,
    pub q: f64,
    pub duration: f64,
    pub level: f64,
    pub kind: FilterKind,
}

pub(super) fn play_tone(context: &Context, output: &Node, tone: ToneShape) {
    let now = context.now();
    let oscillator = context.oscillator(tone.wave, tone.frequency);
    let gain = context.gain(1.0);
    let panner = context.panner(tone.pan);
    oscillator.frequency.set_at(tone.frequency, now);
    if let Some(end) = tone.end {
        oscillator.frequency.exponential_to(end, now + tone.duration);
    }
    gain.gain.set_at(0.0001, now);
    gain.gain.linear_to(tone.level, now + js::min(0.012, tone.duration * 0.2));
    gain.gain.exponential_to(0.0001, now + tone.duration);
    oscillator.connect(&gain);
    gain.connect(&panner);
    panner.connect(output);
    oscillator.start(now);
    oscillator.stop(now + tone.duration + 0.05);
}

pub(super) fn play_noise(context: &Context, output: &Node, noise: &Buffer, shape: NoiseShape, random: &mut dyn Random) {
    let now = context.now();
    let source = context.source(noise);
    let filter = context.filter(shape.kind, shape.frequency);
    let gain = context.gain(1.0);
    filter.q.set(shape.q);
    gain.gain.set_at(shape.level, now);
    gain.gain.exponential_to(0.0001, now + shape.duration);
    source.connect(&filter);
    filter.connect(&gain);
    gain.connect(output);
    source.start_for(now, random.unit() * 2.5, shape.duration + 0.05);
}
