use shared::js;
use shared::random::Random;

use super::synth::{NoiseShape, ToneShape, play_noise, play_tone};
use super::{Later, Stage};
use crate::clip::{Play, play_clip};
use crate::graph::{FilterKind, Wave};

/// Чем звучит удар.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Metal,
    Glass,
    Melon,
    Box,
    Splash,
    Horn,
    Ball,
    Snow,
    /// Сигнализация, две ноты по очереди.
    AlarmLow,
    AlarmHigh,
    Quack,
    Wing,
    Flap,
}

/// Из какого набора запись и громкость при силе 1; остального в записях нет, его играет синтез.
const fn recorded(hit: Hit) -> Option<(&'static str, f64)> {
    Some(match hit {
        Hit::Metal => ("hit-metal", 0.5),
        Hit::Glass => ("hit-glass", 0.6),
        Hit::Melon => ("hit-body", 0.8),
        Hit::Box => ("hit-wood", 0.7),
        Hit::Splash => ("splash", 0.9),
        Hit::Horn => ("horn", 0.35),
        _ => return None,
    })
}

const fn noise(frequency: f64, q: f64, duration: f64, level: f64, kind: FilterKind) -> NoiseShape {
    NoiseShape { frequency, q, duration, level, kind }
}

const fn tone(frequency: f64, duration: f64, level: f64, pan: f64, wave: Wave, end: Option<f64>) -> ToneShape {
    ToneShape { frequency, duration, level, pan, wave, end }
}

impl Stage {
    fn tone(&self, shape: ToneShape) {
        play_tone(&self.context, &self.mixer.buses.world, shape);
    }

    fn noise(&self, shape: NoiseShape, random: &mut dyn Random) {
        play_noise(&self.context, &self.mixer.buses.world, &self.noise, shape, random);
    }

    pub(super) fn hit(&mut self, hit: Hit, strength: f64, pan: f64, random: &mut dyn Random) {
        // нечисло проходит, как и раньше: записи оно не слышно
        if strength < 0.02 {
            return;
        }
        let jitter = 0.9 + random.unit() * 0.2;
        if let Some((set, level)) = recorded(hit) {
            if let Some(clip) = self.pick(set, random) {
                self.play(&clip, Play { level: level * js::min(1.5, strength), rate: jitter, pan, ..Play::default() });
            }
            return;
        }
        match hit {
            Hit::Ball => {
                self.tone(tone(190.0 * jitter, 0.13, 0.4 * strength, pan, Wave::Sine, Some(110.0)));
                self.noise(noise(520.0, 0.8, 0.05, 0.16 * strength, FilterKind::Bandpass), random);
            }
            Hit::Snow => {
                self.noise(noise(1500.0 * jitter, 0.6, 0.11, 0.34 * strength, FilterKind::Bandpass), random);
                self.noise(noise(260.0, 0.8, 0.09, 0.3 * strength, FilterKind::Lowpass), random);
            }
            Hit::AlarmLow => self.tone(tone(620.0, 0.3, 0.22 * strength, pan, Wave::Square, None)),
            Hit::AlarmHigh => self.tone(tone(830.0, 0.3, 0.22 * strength, pan, Wave::Square, None)),
            Hit::Quack => {
                self.tone(tone(210.0, 0.22, 0.22 * strength, pan, Wave::Sawtooth, Some(150.0)));
                self.tone(tone(318.0, 0.22, 0.1 * strength, pan, Wave::Square, Some(225.0)));
            }
            Hit::Wing => {
                for flap in 0..9 {
                    let flap = f64::from(flap);
                    self.later(flap * 58.0 + random.unit() * 20.0, Later::WingFlap { level: 0.085 * strength * (1.0 - flap * 0.07) });
                }
            }
            Hit::Flap => self.noise(noise(300.0, 0.7, 0.14, 0.2 * strength, FilterKind::Lowpass), random),
            Hit::Metal | Hit::Glass | Hit::Melon | Hit::Box | Hit::Splash | Hit::Horn => {}
        }
    }

    pub(super) fn wing_flap(&self, level: f64, random: &mut dyn Random) {
        let frequency = 1100.0 + random.unit() * 500.0;
        self.noise(noise(frequency, 0.9, 0.045, level, FilterKind::Bandpass), random);
    }

    pub(super) fn chime(&self, frequency: f64, duration: f64) {
        self.tone(tone(frequency, duration, 0.09, 0.0, Wave::Triangle, None));
    }

    pub(super) fn play(&self, clip: &crate::graph::Buffer, play: Play) {
        play_clip(&self.context, clip, &self.mixer.buses.world, play);
    }

    fn play_from(&mut self, set: &str, random: &mut dyn Random, shape: impl FnOnce(&mut dyn Random) -> Play) {
        if let Some(clip) = self.pick(set, random) {
            let play = shape(random);
            self.play(&clip, play);
        }
    }

    pub(super) fn ouch(&mut self, voice: f64, random: &mut dyn Random) {
        self.play_from("ouch", random, |_| Play {
            level: 0.3,
            rate: if voice < 0.5 { 1.32 + voice * 0.3 } else { 0.8 + voice * 0.3 },
            ..Play::default()
        });
    }

    pub(super) fn bump(&mut self, strength: f64, random: &mut dyn Random) {
        self.play_from("hit-body", random, |random| Play { level: 0.9 * strength, rate: 0.75 + random.unit() * 0.15, ..Play::default() });
    }

    pub(super) fn whizz(&mut self, closeness: f64, pan: f64, random: &mut dyn Random) {
        self.play_from("whizz", random, |random| Play {
            level: 0.25 + 0.5 * closeness,
            rate: 0.95 + random.unit() * 0.3,
            pan,
            ..Play::default()
        });
    }
}
