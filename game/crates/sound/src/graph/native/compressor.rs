//! Компрессор с опережением и самонастройкой отпускания, тот же расчёт, что в Chrome.

use std::f32::consts::FRAC_PI_2;

use super::{BLOCK, Block, Lane, Moment, Process};

const DELAY_ROOM: usize = 1024;
const DIVISION: usize = 32;
const LOOK_AHEAD: f32 = 0.006;
const RELEASE_ZONES: [f64; 4] = [0.09, 0.16, 0.42, 0.98];
const DETECTOR_RELEASE: f32 = 0.0025;
const RELEASE_SPACING: f32 = 5.0;

fn decibels(level: f32) -> f32 {
    if level <= 0.0 { -1000.0 } else { 20.0 * level.log10() }
}

fn level(decibels: f32) -> f32 {
    10f32.powf(0.05 * decibels)
}

/// Кривая громкости: до порога как есть, потом колено и прямая с наклоном.
#[derive(Clone, Copy, Default)]
struct Curve {
    settings: Option<[f32; 3]>,
    threshold: f32,
    slope: f32,
    k: f32,
    knee_end: f32,
    knee_end_db: f32,
    knee_out_db: f32,
}

impl Curve {
    fn new(settings @ [threshold_db, knee, ratio]: [f32; 3]) -> Self {
        let mut curve = Self { settings: Some(settings), threshold: level(threshold_db), slope: 1.0 / ratio, ..Self::default() };
        curve.k = curve.k_at_slope(threshold_db + knee, 1.0 / ratio);
        curve.knee_end_db = threshold_db + knee;
        curve.knee_end = level(curve.knee_end_db);
        curve.knee_out_db = decibels(curve.knee(curve.knee_end, curve.k));
        curve
    }

    fn knee(&self, x: f32, k: f32) -> f32 {
        if x < self.threshold { x } else { self.threshold + (1.0 - (-k * (x - self.threshold)).exp()) / k }
    }

    fn shape(&self, x: f32) -> f32 {
        if x < self.knee_end { self.knee(x, self.k) } else { level(self.knee_out_db + self.slope * (decibels(x) - self.knee_end_db)) }
    }

    fn slope_at(&self, x: f32, k: f32) -> f32 {
        if x < self.threshold {
            return 1.0;
        }
        let next = x * 1.001;
        (decibels(self.knee(next, k)) - decibels(self.knee(x, k))) / (decibels(next) - decibels(x))
    }

    fn k_at_slope(&self, knee_end_db: f32, slope: f32) -> f32 {
        let x = level(knee_end_db);
        let (mut low, mut high, mut k) = (0.1f32, 10000.0f32, 5.0f32);
        for _ in 0..15 {
            if self.slope_at(x, k) < slope {
                high = k;
            } else {
                low = k;
            }
            k = (low * high).sqrt();
        }
        k
    }
}

/// Отпускание зависит от того, насколько сильно сейчас прижато: чем сильнее, тем быстрее.
struct Release([f32; 5]);

impl Release {
    fn new(frames: f32) -> Self {
        let [y1, y2, y3, y4] = RELEASE_ZONES.map(|zone| f64::from(frames) * zone);
        Self([
            (0.9999999999999998 * y1 + 1.8432219684323923e-16 * y2 - 1.9373394351676423e-16 * y3 + 8.824516011816245e-18 * y4) as f32,
            (-1.5788320352845888 * y1 + 2.3305837032074286 * y2 - 0.9141194204840429 * y3 + 0.1623677525612032 * y4) as f32,
            (0.5334142869106424 * y1 - 1.272736789213631 * y2 + 0.9258856042207512 * y3 - 0.18656310191776226 * y4) as f32,
            (0.08783463138207234 * y1 - 0.1694162967925622 * y2 + 0.08588057951595272 * y3 - 0.00429891410546283 * y4) as f32,
            (-0.042416883008123074 * y1 + 0.1115693827987602 * y2 - 0.09764676325265872 * y3 + 0.028494263462021576 * y4) as f32,
        ])
    }

    fn frames(&self, pressed_db: f32) -> f32 {
        let x = 0.25 * (pressed_db.clamp(-12.0, 0.0) + 12.0);
        let [a, b, c, d, e] = self.0;
        a + x * (b + x * (c + x * (d + x * e)))
    }
}

pub(crate) struct Squeeze {
    curve: Curve,
    detector: f32,
    gain: f32,
    deepest_attack: f32,
    delay: [Box<[f32; DELAY_ROOM]>; 2],
    read: usize,
    write: usize,
    ahead: usize,
    quiet: usize,
}

impl Squeeze {
    pub fn new() -> Self {
        let room = || Box::new([0.0; DELAY_ROOM]);
        Self {
            curve: Curve::default(),
            detector: 0.0,
            gain: 1.0,
            deepest_attack: -1.0,
            delay: [room(), room()],
            read: 0,
            write: 0,
            ahead: 0,
            quiet: 0,
        }
    }

    /// Во сколько раз менять громкость за отсчёт; меньше единицы значит, что прижимаем.
    fn envelope(&mut self, wanted: f32, release: &Release, attack_frames: f32) -> f32 {
        let is_releasing = wanted > self.gain;
        let mut pressed = if wanted == 0.0 { if is_releasing { -1.0 } else { 1.0 } } else { decibels(self.gain / wanted) };
        if is_releasing {
            self.deepest_attack = -1.0;
            if !pressed.is_finite() {
                pressed = -1.0;
            }
            return level(RELEASE_SPACING / release.frames(pressed));
        }
        if !pressed.is_finite() {
            pressed = 1.0;
        }
        if self.deepest_attack < pressed {
            self.deepest_attack = pressed;
        }
        let depth = self.deepest_attack.max(0.5);
        1.0 - (0.25 / depth).powf(1.0 / attack_frames)
    }

    fn detect(&mut self, loudness: f32, rate: f32) {
        let shaped = self.curve.shape(loudness);
        let attenuation = if loudness <= 0.0001 { 1.0 } else { shaped / loudness };
        let depth = (-decibels(attenuation)).max(2.0);
        let speed = if attenuation > self.detector { level(depth / (DETECTOR_RELEASE * rate)) - 1.0 } else { 1.0 };
        self.detector = (self.detector + (attenuation - self.detector) * speed).min(1.0);
        if !self.detector.is_finite() {
            self.detector = 1.0;
        }
    }
}

impl Process for Squeeze {
    fn is_slow(&self) -> bool {
        true
    }

    fn process(&mut self, input: &Block, lanes: &[Lane], outputs: &mut [Block], moment: Moment) -> bool {
        let output = &mut outputs[0];
        let rate = moment.rate as f32;
        let [threshold, knee, ratio, attack, release] = [0, 1, 2, 3, 4].map(|index: usize| lanes[index].values[0]);
        if self.curve.settings != Some([threshold, knee, ratio]) {
            self.curve = Curve::new([threshold, knee, ratio]);
        }
        self.quiet = if input.silent { self.quiet.saturating_add(BLOCK) } else { 0 };
        output.channels = 2;
        output.silent = self.quiet > DELAY_ROOM + BLOCK;
        let is_sounding = !output.silent;
        let ahead = ((LOOK_AHEAD * rate) as usize).min(DELAY_ROOM - 1);
        if self.ahead != ahead {
            self.ahead = ahead;
            (self.read, self.write) = (0, ahead);
        }
        let makeup = (1.0 / self.curve.shape(1.0)).powf(0.6);
        let attack_frames = attack.max(0.001) * rate;
        let release = Release::new(rate * release);

        for start in (0..BLOCK).step_by(DIVISION) {
            let wanted = self.detector.asin() / FRAC_PI_2;
            let envelope = self.envelope(wanted, &release, attack_frames);
            for at in start..start + DIVISION {
                let mut loudness = 0f32;
                for channel in 0..2 {
                    let sample = input.data[channel.min(input.channels - 1)][at];
                    self.delay[channel][self.write] = sample;
                    loudness = loudness.max(sample.abs());
                }
                self.detect(loudness, rate);
                self.gain = if envelope < 1.0 { self.gain + (wanted - self.gain) * envelope } else { (self.gain * envelope).min(1.0) };
                let total = makeup * (FRAC_PI_2 * self.gain).sin();
                for channel in 0..2 {
                    output.data[channel][at] = self.delay[channel][self.read] * total;
                }
                self.read = (self.read + 1) % DELAY_ROOM;
                self.write = (self.write + 1) % DELAY_ROOM;
            }
        }
        is_sounding
    }
}
