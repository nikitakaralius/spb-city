use shared::js;
use shared::random::Random;

use super::echo::Echoes;
use super::limiter::create_limiter;
use super::space::Space;
use crate::graph::{Analyser, Compressor, Context, Gain, Node, Press};

const LEVEL: f64 = 0.8;
/// Тихое отдаётся только от близких стен: во дворе и в метро.
const QUIET_ECHO_YARD: f64 = 0.3;
const QUIET_ECHO_HALL: f64 = 0.5;
const HEARD: usize = 16384;

/// Как фон уступает выстрелу, секунды.
struct Duck {
    deepest: f64,
    attack: f64,
    hold: f64,
    release: f64,
}

const DUCK: Duck = Duck { deepest: 0.4, attack: 0.012, hold: 0.14, release: 0.45 };

/// Громкость сейчас, децибелы.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Level {
    pub peak: f64,
    pub average: f64,
}

/// Дорожки пульта.
#[derive(Clone)]
pub struct Buses {
    /// Выстрелы.
    pub shots: Gain,
    /// Перезарядка и гильзы.
    pub hands: Gain,
    /// Машины, шаги и удары.
    pub world: Gain,
    /// Фон.
    pub city: Gain,
    /// Знаки игроку: их ничто не глушит.
    pub signs: Gain,
    /// Музыка: её тоже.
    pub music: Gain,
}

/// Пульт. У стрельбы свой компрессор, поэтому выстрел не давит остальное; фон под неё уступает сам.
pub struct Mixer {
    context: Context,
    pub buses: Buses,
    master: Gain,
    analyser: Analyser,
    quieter: Gain,
    echo: Echoes,
    quiet: Gain,
}

fn create_press(context: &Context, output: &Node) -> Compressor {
    let press = context.compressor(Press { threshold: -16.0, ratio: 5.0, ..Press::default() });
    press.connect(output);
    press
}

impl Mixer {
    pub fn new(context: &Context, gain: f64, random: &mut dyn Random) -> Self {
        let master = context.gain(gain);
        master.connect(&create_limiter(context));
        let analyser = context.analyser(HEARD);
        master.connect(&analyser);

        let bus = |output: &Node| {
            let input = context.gain(LEVEL);
            input.connect(output);
            input
        };
        let common = create_press(context, &master);
        let quieter = context.gain(1.0);
        quieter.connect(&common);
        let gun = create_press(context, &master);
        let buses = Buses {
            shots: bus(&gun),
            hands: bus(&gun),
            world: bus(&common),
            city: bus(&quieter),
            signs: bus(&master),
            music: bus(&master),
        };

        let echo = Echoes::new(context, &master, random);
        let quiet = context.gain(0.0);
        buses.shots.connect(&echo.input);
        buses.hands.connect(&quiet);
        buses.world.connect(&quiet);
        quiet.connect(&echo.input);
        Self { context: context.clone(), buses, master, analyser, quieter, echo, quiet }
    }

    pub fn place(&mut self, space: &Space) {
        self.echo.place(space);
        self.quiet.gain.glide(space.yard * QUIET_ECHO_YARD + space.hall * QUIET_ECHO_HALL, self.context.now(), 0.35);
    }

    pub fn turn(&self, gain: f64) {
        self.master.gain.glide(gain, self.context.now(), 0.08);
    }

    /// Фон ненадолго уступает выстрелу; `loudness`: 1 у своего, меньше у далёкого.
    pub fn duck(&self, loudness: f64) {
        let now = self.context.now();
        let depth = 1.0 - (1.0 - DUCK.deepest) * js::min(1.0, loudness);
        self.quieter.gain.cancel(now);
        self.quieter.gain.glide(depth, now, DUCK.attack);
        self.quieter.gain.glide(1.0, now + DUCK.hold, DUCK.release);
    }

    pub fn level(&self) -> Level {
        let samples = self.analyser.samples();
        let (peak, sum) = samples
            .iter()
            .map(|&sample| f64::from(sample))
            .fold((0.0, 0.0), |(peak, sum), sample| (js::max(peak, sample.abs()), sum + sample * sample));
        let decibels = |amplitude: f64| js::round(200.0 * js::log10(amplitude + 0.000001)) / 10.0;
        Level { peak: decibels(peak), average: decibels((sum / samples.len() as f64).sqrt()) }
    }
}
