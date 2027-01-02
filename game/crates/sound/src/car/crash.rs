use shared::js;
use shared::random::Random;

use super::sound::{Loops, parse};
use crate::files::{Files, Pending};
use crate::graph::{Buffer, Compressor, Context, FilterKind, Gain, Node, Press};

const BIG: [&str; 4] = ["crash-big-1", "crash-big-2", "crash-big-3", "crash-big-4"];
const CRUNCH: [&str; 5] = ["crash-mid-1", "crash-mid-2", "crash-mid-3", "crash-mid-4", "crash-mid-5"];
const GLASS: [&str; 3] = ["crash-glass-1", "crash-glass-2", "crash-glass-3"];
/// Низкий удар под всеми остальными.
const WEIGHT: usize = 2;
const HEAVY_POWER: f64 = 0.35;
const GLASS_POWER: f64 = 0.45;
const LIMITER: Press = Press { threshold: -9.0, knee: 4.0, ratio: 12.0, attack: 0.001, release: 0.12 };

/// Дубли одного звука, подряд один и тот же не звучит.
struct Takes {
    clips: Vec<Pending<Buffer>>,
    last: Option<usize>,
}

impl Takes {
    fn new(files: &Files, names: &[&str]) -> Self {
        Self { clips: names.iter().map(|name| files.clip(name)).collect(), last: None }
    }

    /// Выбирает и среди незагруженных: тогда этот слой просто промолчит.
    fn pick(&mut self, random: &mut dyn Random) -> Pending<Buffer> {
        let fresh: Vec<usize> = (0..self.clips.len()).filter(|&take| Some(take) != self.last).collect();
        let take = fresh[(random.unit() * fresh.len() as f64) as usize];
        self.last = Some(take);
        self.clips[take].clone()
    }
}

/// Откуда слышно удар: близость от 0 до 1 и сторона от -1 до 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Earshot {
    pub nearness: f64,
    pub side: f64,
}

impl Default for Earshot {
    fn default() -> Self {
        Self { nearness: 1.0, side: 0.0 }
    }
}

/// Удары машин и визг шин без водителя.
pub struct CrashSound {
    context: Context,
    limiter: Compressor,
    big: Takes,
    crunch: Takes,
    glass: Takes,
    skid: Gain,
    skid_recording: Pending<Buffer>,
    skid_place: Pending<String>,
    is_skid_on: bool,
}

impl CrashSound {
    pub fn new(context: &Context, output: &Node, files: &Files) -> Self {
        let limiter = context.compressor(LIMITER);
        limiter.connect(output);
        let skid = context.gain(0.0);
        skid.connect(&limiter);
        let mut sound = Self {
            context: context.clone(),
            limiter,
            big: Takes::new(files, &BIG),
            crunch: Takes::new(files, &CRUNCH),
            glass: Takes::new(files, &GLASS),
            skid,
            skid_recording: files.clip("car-loops"),
            skid_place: files.text("car-loops.json"),
            is_skid_on: false,
        };
        sound.start_skid();
        sound
    }

    /// Визг крутится всегда, его просто не слышно.
    fn start_skid(&mut self) {
        if self.is_skid_on {
            return;
        }
        let (Some(recording), Some(loops)) = (self.skid_recording.get(), parse::<Loops>(&self.skid_place)) else { return };
        let source = loops.slide.play(&self.context, recording);
        source.rate.set(0.85);
        source.connect(&self.skid);
        source.start(0.0, loops.slide.at);
        self.is_skid_on = true;
    }

    fn lowpass(&self, frequency: f64, target: &Node) -> Node {
        let filter = self.context.filter(FilterKind::Lowpass, frequency);
        filter.connect(target);
        (*filter).clone()
    }

    fn play(&self, clip: &Pending<Buffer>, target: &Node, level: f64, rate: f64, delay: f64) {
        let Some(clip) = clip.get() else { return };
        let source = self.context.source(clip);
        let gain = self.context.gain(level);
        source.rate.set(rate);
        source.connect(&gain);
        gain.connect(target);
        source.start(self.context.now() + delay, 0.0);
    }

    /// Удар силой от 0 до 1: вес, скрежет, у сильного ещё грохот и стекло.
    pub fn hit(&mut self, power: f64, Earshot { nearness, side }: Earshot, random: &mut dyn Random) {
        self.start_skid();
        let place = self.context.panner(side * 0.7);
        place.connect(&self.limiter);
        let air = self.lowpass(900.0 + 17000.0 * nearness * nearness, &place);
        let loudness = nearness * (0.14 + 1.1 * power);

        let weight = self.big.clips[WEIGHT].clone();
        self.play(&weight, &self.lowpass(240.0, &air), loudness * 1.5, random.between(0.7, 0.85), 0.0);
        let crunch = self.crunch.pick(random);
        self.play(&crunch, &self.lowpass(1800.0 + 14000.0 * power, &air), loudness * 0.8, random.between(0.85, 1.1), 0.0);
        if power > HEAVY_POWER {
            let big = self.big.pick(random);
            let (rate, delay) = (random.between(0.9, 1.08), random.between(0.0, 0.02));
            self.play(&big, &air, loudness * js::min(1.0, power * 1.2), rate, delay);
        }
        if power > GLASS_POWER {
            let glass = self.glass.pick(random);
            let (rate, delay) = (random.between(0.92, 1.1), random.between(0.03, 0.09));
            self.play(&glass, &air, loudness * js::max(0.25, power * 0.55), rate, delay);
        }
    }

    pub fn skid(&mut self, level: f64) {
        self.start_skid();
        self.skid.gain.glide(level, self.context.now(), 0.06);
    }
}
