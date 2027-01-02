//! Звуки без записей, из тонов и шума: самолёт и ветер в бою, самокат, истребитель.

use shared::js;
use shared::random::Random;

use crate::city::CitySound;
use crate::graph::{Buffer, Context, Filter, FilterKind, Gain, Node, Oscillator, Param, Source, Wave};

/// Каким сделать звук.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mix {
    pub level: f64,
    /// Высота или срез, герцы.
    pub tone: f64,
    pub pan: f64,
    /// Хлопки ткани.
    pub flap: f64,
}

/// Чей это звук.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineKind {
    /// Звёздный мотор: низкий рокот винта, дробь цилиндров и шелест воздуха.
    Plane,
    /// Ровный поток с порывами и хлопки ткани, пока купол раскрывается.
    Wind,
    /// Электромотор самоката: тонкий вой, который растёт со скоростью, и шорох колёс.
    Scooter,
    Jet,
}

const NOISE_SECONDS: f64 = 3.0;
const SEAM: usize = 4000;
const FADE: f64 = 0.12;
const SILENT: f64 = 0.001;
const FORGET: f64 = 1.5;

fn make_rumble(context: &Context, random: &mut dyn Random) -> Buffer {
    let mut brown = 0.0;
    let mut samples: Vec<f32> = (0..(NOISE_SECONDS * context.rate()) as usize)
        .map(|_| {
            brown = (brown + 0.04 * (random.unit() * 2.0 - 1.0)) / 1.04;
            (brown * 3.0) as f32
        })
        .collect();
    let tail = samples.len() - SEAM;
    for i in 0..SEAM {
        let part = i as f64 / SEAM as f64;
        samples[tail + i] = (f64::from(samples[tail + i]) * (1.0 - part) + f64::from(samples[i]) * part) as f32;
    }
    context.buffer("rumble", vec![samples])
}

/// Как настроить параметр под то, что слышно.
struct Knob {
    param: Param,
    time: f64,
    value: fn(&Mix) -> f64,
}

struct Workshop<'context> {
    context: &'context Context,
    random: &'context mut dyn Random,
    rumble: Buffer,
    tones: Vec<Oscillator>,
    noises: Vec<Source>,
    knobs: Vec<Knob>,
}

impl Workshop<'_> {
    fn gain(&self, value: f64, target: &Node) -> Gain {
        let node = self.context.gain(value);
        node.connect(target);
        node
    }

    /// Усилитель, который качает параметр.
    fn swing(&self, value: f64, target: &Param) -> Gain {
        let node = self.context.gain(value);
        node.modulate(target);
        node
    }

    fn filter(&self, kind: FilterKind, frequency: f64, q: f64, target: &Node) -> Filter {
        let node = self.context.filter(kind, frequency);
        node.q.set(q);
        node.connect(target);
        node
    }

    fn tone(&mut self, wave: Wave, frequency: f64, target: &Node) -> Param {
        let node = self.context.oscillator(wave, frequency);
        node.connect(target);
        node.start(0.0);
        let param = node.frequency.clone();
        self.tones.push(node);
        param
    }

    fn noise(&mut self, target: &Node) {
        let node = self.context.looped(&self.rumble, SEAM as f64 / self.context.rate(), NOISE_SECONDS);
        node.connect(target);
        node.start(0.0, self.random.unit() * 2.0);
        self.noises.push(node);
    }

    fn knob(&mut self, param: &Param, time: f64, value: fn(&Mix) -> f64) {
        self.knobs.push(Knob { param: param.clone(), time, value });
    }

    fn side(&mut self, output: &Node, time: f64) -> Node {
        let panner = self.context.panner(0.0);
        panner.connect(output);
        self.knob(&panner.pan, time, |mix| mix.pan);
        (*panner).clone()
    }

    fn build_plane(&mut self, output: &Node) {
        let side = self.side(output, FADE);
        let master = self.gain(0.0, &side);
        let muffler = self.filter(FilterKind::Lowpass, 600.0, 0.4, &master);
        let beat = self.gain(0.75, &muffler);
        for (wave, frequency, level) in [(Wave::Sawtooth, 58.0, 0.42), (Wave::Sawtooth, 87.4, 0.2), (Wave::Triangle, 116.7, 0.3)] {
            let gain = self.gain(level, &beat);
            self.tone(wave, frequency, &gain);
        }
        let air = self.gain(0.8, &beat);
        let air = self.filter(FilterKind::Bandpass, 340.0, 0.6, &air);
        self.noise(&air);
        for (frequency, depth) in [(14.5, 0.22), (0.37, 0.08)] {
            let swing = self.swing(depth, &beat.gain);
            self.tone(Wave::Sine, frequency, &swing);
        }
        self.knob(&master.gain, FADE, |mix| mix.level);
        self.knob(&muffler.frequency, 0.2, |mix| mix.tone);
    }

    fn build_wind(&mut self, output: &Node) {
        let master = self.gain(0.0, output);
        let gusts = self.gain(0.8, &master);
        let stream = self.filter(FilterKind::Bandpass, 400.0, 0.45, &gusts);
        let hiss = self.gain(0.5, &gusts);
        let hiss = self.filter(FilterKind::Highpass, 1800.0, 0.3, &hiss);
        let flaps = self.gain(0.0, output);
        let soft = self.filter(FilterKind::Lowpass, 900.0, 0.7, &flaps);
        let cloth = self.gain(0.5, &soft);
        for target in [&*stream, &*hiss, &*cloth] {
            self.noise(target);
        }
        for (wave, frequency, depth, target) in
            [(Wave::Sine, 0.23, 0.16, &gusts.gain), (Wave::Sine, 0.61, 0.09, &gusts.gain), (Wave::Square, 12.0, 0.5, &cloth.gain)]
        {
            let swing = self.swing(depth, target);
            self.tone(wave, frequency, &swing);
        }
        self.knob(&master.gain, 0.2, |mix| mix.level);
        self.knob(&stream.frequency, 0.2, |mix| mix.tone);
        self.knob(&flaps.gain, 0.06, |mix| mix.flap);
    }

    fn build_scooter(&mut self, output: &Node) {
        let side = self.side(output, FADE);
        let master = self.gain(0.0, &side);
        let soft = self.filter(FilterKind::Lowpass, 1400.0, 0.3, &master);
        let low = self.gain(0.5, &soft);
        let low = self.tone(Wave::Triangle, 120.0, &low);
        let high = self.gain(0.35, &soft);
        let high = self.tone(Wave::Sine, 242.0, &high);
        let wheels = self.gain(0.9, &master);
        let wheels = self.filter(FilterKind::Bandpass, 700.0, 0.5, &wheels);
        self.noise(&wheels);
        self.knob(&master.gain, FADE, |mix| mix.level);
        self.knob(&low, 0.08, |mix| mix.tone);
        self.knob(&high, 0.08, |mix| mix.tone * 2.02);
    }

    fn build_jet(&mut self, output: &Node) {
        let side = self.side(output, 0.05);
        let volume = self.gain(0.0, &side);
        let roar = self.filter(FilterKind::Lowpass, 750.0, 0.65, &volume);
        let noise = self.gain(1.8, &roar);
        self.noise(&noise);
        let whine = self.gain(0.045, &volume);
        let whine = self.tone(Wave::Sine, 500.0, &whine);
        let bass = self.gain(0.28, &volume);
        let bass = self.tone(Wave::Triangle, 70.0, &bass);
        self.knob(&volume.gain, 0.065, |mix| mix.level);
        self.knob(&whine, 0.065, |mix| mix.tone);
        self.knob(&bass, 0.065, |mix| mix.tone * 0.12);
        self.knob(&roar.frequency, 0.08, |mix| 400.0 + mix.level * 4600.0);
    }
}

struct Sounding {
    output: Gain,
    tones: Vec<Oscillator>,
    noises: Vec<Source>,
    knobs: Vec<Knob>,
}

impl Sounding {
    fn new(kind: EngineKind, context: &Context, world: &Node, random: &mut dyn Random) -> Self {
        let output = context.gain(1.0);
        output.connect(world);
        let rumble = make_rumble(context, random);
        let mut workshop = Workshop { context, random, rumble, tones: Vec::new(), noises: Vec::new(), knobs: Vec::new() };
        match kind {
            EngineKind::Plane => workshop.build_plane(&output),
            EngineKind::Wind => workshop.build_wind(&output),
            EngineKind::Scooter => workshop.build_scooter(&output),
            EngineKind::Jet => workshop.build_jet(&output),
        }
        let Workshop { tones, noises, knobs, .. } = workshop;
        Self { output, tones, noises, knobs }
    }

    fn stop(&self) {
        self.output.disconnect();
        self.tones.iter().for_each(|tone| tone.stop(0.0));
        self.noises.iter().for_each(|noise| noise.stop(0.0));
    }
}

/// Звук, который заводится, когда его слышно, и убирается, когда замолчал.
pub struct EngineVoice {
    kind: EngineKind,
    sounding: Option<Sounding>,
    quiet: f64,
}

impl EngineVoice {
    pub const fn new(kind: EngineKind) -> Self {
        Self { kind, sounding: None, quiet: 0.0 }
    }

    /// Каждый кадр; `None` значит, что его не слышно.
    pub fn step(&mut self, city: &CitySound, mix: Option<Mix>, dt: f64, random: &mut dyn Random) {
        let mix = mix.filter(|mix| mix.level > SILENT);
        let (Some(context), Some(world)) = (city.context(), city.world()) else { return };
        if self.sounding.is_none() && mix.is_none() {
            return;
        }
        let sounding = self.sounding.get_or_insert_with(|| Sounding::new(self.kind, context, world, random));
        self.quiet = if mix.is_some() { 0.0 } else { self.quiet + dt };
        if self.quiet > FORGET {
            sounding.stop();
            self.sounding = None;
            return;
        }
        let mix = mix.unwrap_or(Mix { tone: 300.0, ..Mix::default() });
        let now = context.now();
        for Knob { param, time, value } in &sounding.knobs {
            param.glide(value(&mix), now, *time);
        }
    }
}

/// Каким слышно самокат: скорость, расстояние до него и сторона.
pub fn hear_scooter(speed: f64, distance: f64, pan: f64) -> Mix {
    const LOUDEST: f64 = 0.07;
    const HEARD: f64 = 45.0;
    const NEAR: f64 = 6.0;
    const FASTEST: f64 = 12.0;
    let share = js::clamp(speed / FASTEST, 0.0, 1.2);
    let near = if distance > HEARD { 0.0 } else { 1.0 / (1.0 + js::pow(distance / NEAR, 2.0)) };
    Mix { level: LOUDEST * share * near, tone: 110.0 + 190.0 * share, pan, flap: 0.0 }
}
