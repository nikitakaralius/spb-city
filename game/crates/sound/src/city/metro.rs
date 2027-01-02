//! Метро: зал, поезд, эскалатор, двери и шаги.

use shared::js;
use shared::random::Random;

use super::{Later, Stage};
use crate::clip::{LoopedClip, Play, loop_clip};
use crate::files::{Files, Pending};
use crate::graph::Buffer;

const TURN: f64 = 0.3;

/// Поездка в метро, какой её слышно.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MetroNoise {
    pub ride_shake: f64,
    pub near: f64,
    pub on_escalator: f64,
    pub bob_phase: f64,
    pub is_walking: bool,
}

#[derive(Default)]
struct MetroLoop {
    clip: Option<Pending<Buffer>>,
    sound: Option<LoopedClip>,
}

#[derive(Default)]
pub(super) struct Metro {
    hall: MetroLoop,
    ride: MetroLoop,
    escalator: MetroLoop,
    last_step: f64,
}

impl MetroLoop {
    fn load(&mut self, stage: (&crate::graph::Context, &crate::graph::Node, &Files), name: &str, random: &mut dyn Random) {
        let (context, output, files) = stage;
        let clip = self.clip.get_or_insert_with(|| files.clip(name));
        if let (Some(clip), None) = (clip.get(), &self.sound) {
            self.sound = Some(loop_clip(context, clip, output, random));
        }
    }

    fn glide(&self, now: f64, level: f64, rate: f64) {
        if let Some(sound) = &self.sound {
            sound.gain.glide(level, now, TURN);
            sound.rate.glide(rate, now, TURN);
        }
    }
}

impl Stage {
    pub(super) fn open_metro_doors(&mut self, random: &mut dyn Random) {
        if let Some(doors) = self.pick("metro-doors", random) {
            self.play(&doors, Play { level: 0.35, ..Play::default() });
        }
    }

    /// Отвечает, пора ли ступить.
    pub(super) fn ride_metro(&mut self, metro: Option<MetroNoise>, is_on: bool, random: &mut dyn Random) -> bool {
        let now = self.context.now();
        let loops = &mut self.metro;
        let Some(metro) = metro else {
            for sound in [&loops.hall, &loops.ride, &loops.escalator] {
                sound.glide(now, 0.0, 1.0);
            }
            return false;
        };
        if !is_on {
            return false;
        }
        let stage = (&self.context, &*self.mixer.buses.world, &self.files);
        loops.hall.load(stage, "city/metro-hall", random);
        loops.ride.load(stage, "city/metro-ride", random);
        loops.escalator.load(stage, "city/escalator", random);
        let train = js::max(metro.ride_shake, metro.near * 0.8);
        loops.ride.glide(now, 1.3 * train, 0.62 + 0.4 * train);
        loops.hall.glide(now, 0.5 * (1.0 - metro.ride_shake) * (1.0 - 0.5 * metro.on_escalator), 1.0);
        loops.escalator.glide(now, 0.6 * metro.on_escalator, 1.0);
        let step = (metro.bob_phase / std::f64::consts::PI).floor();
        let is_time = metro.is_walking && step != loops.last_step;
        if is_time {
            loops.last_step = step;
        }
        is_time
    }

    /// Спуск и подъём: поезд пронёсся где-то внизу.
    pub(super) fn pass_metro(&mut self, random: &mut dyn Random) {
        let stage = (&self.context, &*self.mixer.buses.world, &self.files);
        self.metro.ride.load(stage, "city/metro-ride", random);
        self.metro.ride.glide(self.context.now(), 0.9, 0.8);
        self.later(1150.0, Later::MetroGone);
    }

    pub(super) fn leave_metro(&self) {
        self.metro.ride.glide(self.context.now(), 0.0, 0.6);
    }
}
