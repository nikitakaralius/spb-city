use indexmap::IndexMap;
use shared::js;
use shared::random::Random;

use crate::clip::{LoopedClip, loop_clip};
use crate::files::{Files, Pending};
use crate::graph::{Buffer, Context, FilterKind, Node, Param};

const SOUND_SPEED: f64 = 340.0;
const CRUISE: f64 = 13.0;
const NEAR: f64 = 9.0;
const TURN: f64 = 0.12;
const FORGET: f64 = 0.6;

/// Машина рядом с игроком.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HeardCar {
    /// По этому номеру голос узнаёт свою машину в следующем кадре.
    pub car: u64,
    pub distance: f64,
    pub speed: f64,
    pub pan: f64,
    pub is_big: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeardTram {
    pub distance: f64,
    pub speed: f64,
    pub pan: f64,
}

/// Что едет вокруг игрока.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HeardTraffic {
    pub cars: Vec<HeardCar>,
    pub tram: Option<HeardTram>,
    pub wetness: f64,
}

/// Как движется машина для слушателя.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CarMotion {
    pub distance: f64,
    pub speed: f64,
    /// С какой скоростью приближается: на подъезде тон выше, вслед ниже.
    pub approach: f64,
    pub is_big: bool,
    /// Чем эта машина отличается от других, от 0 до 1.
    pub seed: f64,
}

/// Громкость шин и мотора, их высота и сколько верха долетает.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarTone {
    pub roll: f64,
    pub motor: f64,
    pub roll_rate: f64,
    pub motor_rate: f64,
    pub air: f64,
}

pub fn car_tone(CarMotion { distance, speed, approach, is_big, seed }: CarMotion) -> CarTone {
    let near = 1.0 / (1.0 + js::pow(distance / NEAR, 1.35));
    let pace = js::min(1.5, speed / CRUISE);
    let gear = (pace * 3.0) % 1.0;
    let doppler = SOUND_SPEED / (SOUND_SPEED - approach);
    let pull = js::min(1.0, pace * 4.0);
    CarTone {
        roll: 1.5 * near * pace * if is_big { 1.3 } else { 1.0 },
        motor: near * (0.35 + 0.3 * gear * pull) * if is_big { 1.7 } else { 1.0 },
        roll_rate: (0.7 + 0.45 * pace) * doppler,
        motor_rate: (0.92 + 0.16 * seed) * (1.0 + 0.35 * pace + 0.55 * gear * pull) * if is_big { 0.58 } else { 1.0 } * doppler,
        air: 18000.0 / (1.0 + distance / 30.0),
    }
}

struct Voice {
    air: Param,
    pan: Param,
    dry: LoopedClip,
    wet: LoopedClip,
    motor: LoopedClip,
    seed: f64,
    distance: Option<f64>,
    approach: f64,
}

struct TramVoice {
    sound: LoopedClip,
    pan: Param,
}

/// Голоса ближайших машин и трамвая: у каждой машины свой, он едет вместе с ней, пока её слышно.
pub(super) struct TrafficVoices {
    context: Context,
    output: Node,
    roll: Pending<Buffer>,
    wet: Pending<Buffer>,
    idle: Pending<Buffer>,
    tram: Pending<Buffer>,
    voices: IndexMap<u64, Voice>,
    tram_voice: Option<TramVoice>,
}

impl TrafficVoices {
    pub fn new(context: &Context, output: &Node, files: &Files) -> Self {
        let clip = |name: &str| files.clip(&format!("city/{name}"));
        Self {
            context: context.clone(),
            output: output.clone(),
            roll: clip("car-roll"),
            wet: clip("car-wet"),
            idle: clip("car-idle"),
            tram: clip("tram"),
            voices: IndexMap::new(),
            tram_voice: None,
        }
    }

    fn create_voice(&self, [roll, wet, idle]: [&Buffer; 3], random: &mut dyn Random) -> Voice {
        let air = self.context.filter(FilterKind::Lowpass, 350.0);
        let panner = self.context.panner(0.0);
        air.connect(&panner);
        panner.connect(&self.output);
        let mut play = |clip| loop_clip(&self.context, clip, &air, random);
        let (dry, wet, motor) = (play(roll), play(wet), play(idle));
        Voice { air: air.frequency.clone(), pan: panner.pan.clone(), dry, wet, motor, seed: random.unit(), distance: None, approach: 0.0 }
    }

    fn release(&self, voice: &Voice) {
        let now = self.context.now();
        for LoopedClip { source, gain, .. } in [&voice.dry, &voice.wet, &voice.motor] {
            gain.glide(0.0, now, TURN);
            source.stop(now + FORGET);
        }
    }

    fn drive_tram(&mut self, tram: Option<HeardTram>, random: &mut dyn Random) {
        let Some(clip) = self.tram.get() else { return };
        if tram.is_none() && self.tram_voice.is_none() {
            return;
        }
        let context = &self.context;
        let output = &self.output;
        let voice = self.tram_voice.get_or_insert_with(|| {
            let panner = context.panner(0.0);
            panner.connect(output);
            TramVoice { sound: loop_clip(context, clip, &panner, random), pan: panner.pan.clone() }
        });
        let glide = |param: &Param, value: f64| param.glide(value, context.now(), TURN * 2.0);
        let pace = tram.map_or(0.0, |tram| js::min(1.3, tram.speed / 9.0));
        glide(&voice.sound.gain, tram.map_or(0.0, |tram| (1.5 * js::pow(pace, 1.2)) / (1.0 + js::pow(tram.distance / 14.0, 1.6))));
        glide(&voice.sound.rate, 0.72 + 0.32 * pace);
        if let Some(tram) = tram {
            glide(&voice.pan, tram.pan);
        }
    }

    pub fn update(&mut self, traffic: &HeardTraffic, dt: f64, random: &mut dyn Random) {
        self.drive_tram(traffic.tram, random);
        let (roll, wet, idle) = (self.roll.clone(), self.wet.clone(), self.idle.clone());
        let (Some(roll), Some(wet), Some(idle)) = (roll.get(), wet.get(), idle.get()) else { return };
        let gone: Vec<u64> = self.voices.keys().copied().filter(|key| !traffic.cars.iter().any(|heard| heard.car == *key)).collect();
        for car in gone {
            if let Some(voice) = self.voices.shift_remove(&car) {
                self.release(&voice);
            }
        }
        let now = self.context.now();
        for &HeardCar { car, distance, speed, pan, is_big } in &traffic.cars {
            if !self.voices.contains_key(&car) {
                let voice = self.create_voice([roll, wet, idle], random);
                self.voices.insert(car, voice);
            }
            let voice = &mut self.voices[&car];
            if let Some(before) = voice.distance
                && dt > 0.0
            {
                let approach = js::clamp((before - distance) / dt, -30.0, 30.0);
                voice.approach += (approach - voice.approach) * 0.5;
            }
            voice.distance = Some(distance);
            let tone = car_tone(CarMotion { distance, speed, approach: voice.approach, is_big, seed: voice.seed });
            let glide = |param: &Param, value: f64| param.glide(value, now, TURN);
            glide(&voice.dry.gain, tone.roll * (1.0 - 0.8 * traffic.wetness));
            glide(&voice.wet.gain, tone.roll * 1.2 * traffic.wetness);
            glide(&voice.motor.gain, tone.motor);
            glide(&voice.dry.rate, tone.roll_rate);
            glide(&voice.wet.rate, tone.roll_rate);
            glide(&voice.motor.rate, tone.motor_rate);
            glide(&voice.air, tone.air);
            glide(&voice.pan, pan);
        }
    }
}
