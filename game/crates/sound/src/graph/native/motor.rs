//! Мотор из кусочков настоящей записи: к оборотам подбираются похожие циклы и сшиваются внахлёст.

use std::f64::consts::PI;
use std::sync::Arc;

use shared::js;
use shared::random::Random;

use super::super::MotorCycles;
use super::{BLOCK, Block, Lane, Moment, Process};

const REDLINE: f64 = 6800.0;
const SPAN: f64 = 0.13;
const NEAR: f64 = 0.05;

/// Место в записи: проезд и номер цикла мотора.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Spot {
    line: usize,
    cycle: usize,
}

struct Bank {
    marks: Vec<Vec<f64>>,
    speeds: Vec<Vec<f64>>,
    last: Option<Spot>,
}

impl Bank {
    fn new(runs: &[Vec<f64>], rate: f64) -> Self {
        let marks: Vec<Vec<f64>> = runs.iter().map(|run| run.iter().map(|time| time * rate).collect()).collect();
        let speeds = marks.iter().map(|run| run.windows(2).map(|pair| (120.0 * rate) / (pair[1] - pair[0])).collect()).collect();
        Self { marks, speeds, last: None }
    }

    /// Места, где впереди хватает циклов, и насколько там другие обороты.
    fn rated(&self, rpm: f64, cycles: usize) -> impl Iterator<Item = (Spot, f64)> + '_ {
        self.speeds.iter().enumerate().flat_map(move |(line, speeds)| {
            let fitting = (speeds.len() + 1).saturating_sub(cycles);
            (0..fitting.min(speeds.len())).map(move |cycle| (Spot { line, cycle }, (speeds[cycle + (cycles >> 1)] / rpm - 1.0).abs()))
        })
    }

    fn pick(&mut self, rpm: f64, cycles: usize, random: &mut dyn Random) -> Spot {
        let best = self.rated(rpm, cycles).fold(f64::INFINITY, |least, (_, miss)| least.min(miss));
        let last = self.last;
        let fits = move |&(spot, miss): &(Spot, f64)| miss <= best + NEAR && Some(spot) != last;
        let count = self.rated(rpm, cycles).filter(fits).count();
        let picked = if count > 0 {
            let index = (random.unit() * count as f64) as usize;
            self.rated(rpm, cycles).filter(fits).nth(index)
        } else {
            self.rated(rpm, cycles).next()
        };
        let spot = picked.map_or_else(Spot::default, |(spot, _)| spot);
        self.last = Some(spot);
        spot
    }

    fn read(&self, samples: &[f32], spot: Spot, phase: f64) -> f64 {
        let marks = &self.marks[spot.line];
        let whole = phase.floor();
        let first = spot.cycle + whole as usize;
        let (Some(&start), Some(&end)) = (marks.get(first), marks.get(first + 1)) else { return 0.0 };
        let place = start + (end - start) * (phase - whole);
        let index = place.floor();
        let t = place - index;
        let at = |shift: isize| (index as isize).checked_add(shift).and_then(|at| samples.get(at as usize)).copied().map_or(0.0, f64::from);
        let (a, b, c, d) = (at(-1), at(0), at(1), at(2));
        b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
    }
}

struct Grain {
    from: f64,
    half: f64,
    spots: [Spot; 4],
}

/// Сам мотор: обороты и газ на входе, выхлоп и впуск на выходе.
pub struct MotorVoice {
    samples: Arc<[f32]>,
    banks: [Bank; 4],
    grains: Vec<Grain>,
    phase: f64,
    next: f64,
    rate: f64,
    random: Box<dyn Random + Send>,
}

impl MotorVoice {
    pub fn new(samples: Arc<[f32]>, cycles: &MotorCycles, rate: f64, random: Box<dyn Random + Send>) -> Self {
        let banks =
            [&cycles.exhaust_load, &cycles.exhaust_coast, &cycles.intake_load, &cycles.intake_coast].map(|runs| Bank::new(runs, rate));
        Self { samples, banks, grains: Vec::with_capacity(8), phase: 0.0, next: 0.0, rate, random }
    }

    fn sow(&mut self, rpm: f64) {
        let half = js::max(1.0, js::round((SPAN * (0.8 + 0.4 * self.random.unit()) * rpm) / 120.0));
        let cycles = (half * 2.0) as usize;
        let random = &mut *self.random;
        let spots = self.banks.each_mut().map(|bank| bank.pick(rpm, cycles, random));
        self.grains.push(Grain { from: self.next, half, spots });
        self.next += half;
    }

    /// Прибавляет звук к тому, что уже есть в кусках.
    pub fn render(&mut self, rpm: f64, load: f64, exhaust: &mut [f32], intake: &mut [f32]) {
        let rpm = js::max(200.0, rpm);
        let high = js::min(1.0, rpm / REDLINE);
        let pull = js::clamp(load, 0.0, 1.0) * PI * 0.5;
        let levels = [js::sin(pull) * (0.6 + 0.4 * high), js::cos(pull) * (0.3 + 0.36 * js::pow(high, 1.4))];
        for (out, air) in exhaust.iter_mut().zip(intake) {
            while self.phase >= self.next - 1e-9 {
                self.sow(rpm);
            }
            let phase = self.phase;
            self.grains.retain(|grain| phase < grain.from + grain.half * 2.0);
            for &Grain { from, half, spots } in &self.grains {
                let phase = phase - from;
                let level = js::pow(js::sin((PI * phase) / (half * 2.0)), 1.5);
                let read = |bank: usize| self.banks[bank].read(&self.samples, spots[bank], phase);
                *out = (f64::from(*out) + level * (levels[0] * read(0) + levels[1] * read(1))) as f32;
                *air = (f64::from(*air) + level * (levels[0] * read(2) + levels[1] * read(3))) as f32;
            }
            self.phase += rpm / 120.0 / self.rate;
        }
    }
}

pub(crate) struct Engine {
    voice: MotorVoice,
    stopped_at: f64,
    is_over: bool,
}

impl Engine {
    pub const fn new(voice: MotorVoice) -> Self {
        Self { voice, stopped_at: f64::INFINITY, is_over: false }
    }
}

impl Process for Engine {
    fn is_slow(&self) -> bool {
        true
    }

    fn stop(&mut self, at: f64) {
        self.stopped_at = at;
    }

    fn process(&mut self, _: &Block, lanes: &[Lane], outputs: &mut [Block], moment: Moment) -> bool {
        self.is_over |= moment.seconds() >= self.stopped_at;
        if self.is_over {
            for output in outputs {
                output.hush(1);
            }
            return false;
        }
        let [exhaust, intake] = outputs else { return false };
        for output in [&mut *exhaust, &mut *intake] {
            output.channels = 1;
            output.silent = false;
            output.data[0] = [0.0; BLOCK];
        }
        self.voice.render(f64::from(lanes[0].values[0]), f64::from(lanes[1].values[0]), &mut exhaust.data[0], &mut intake.data[0]);
        true
    }
}
