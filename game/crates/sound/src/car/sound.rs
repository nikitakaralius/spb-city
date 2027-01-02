use serde::Deserialize;
use shared::js;
use shared::random::{Random, SeededRandom};

use super::mix::{CABIN, Rolling, STARTING_RPM, STREET, Seat, ignition_rpm, mix_road, mix_tyres};
use crate::files::{Files, Pending};
use crate::graph::{Buffer, Context, Filter, FilterKind, Gain, Motor, MotorCycles, Node, Param, Source};

/// Кусок записи, который крутится по кругу, секунды.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub(super) struct Loop {
    pub at: f64,
    pub length: f64,
}

impl Loop {
    pub fn play(self, context: &Context, recording: &Buffer) -> Source {
        context.looped(recording, self.at, self.at + self.length)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(super) struct Loops {
    horn: Loop,
    pub slide: Loop,
    handbrake_slide: Loop,
    burnout: Loop,
    road: Loop,
}

/// Описание записи рядом с ней самой; кривой файл всё равно что пропавший.
pub(super) fn parse<Value: for<'text> Deserialize<'text>>(text: &Pending<String>) -> Option<Value> {
    serde_json::from_str(text.get()?).ok()
}

/// Что машина рассказывает своему звуку.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HeardDrive {
    pub rolling: Rolling,
    pub rpm: f64,
    pub load: f64,
    pub honk: bool,
    pub inside: bool,
}

const GEARS: [&str; 4] = ["car-gear-1", "car-gear-2", "car-gear-3", "car-gear-4"];
const IGNITION_SILENCE: f64 = 0.4;
const IGNITION_FADE: f64 = 0.55;
const SHIFT_PAUSE: f64 = 0.2;
const LEVEL: f64 = 0.8;
const SHORT: f64 = 0.04;

struct Recordings {
    engine: Pending<Buffer>,
    loops: Pending<Buffer>,
    start: Pending<Buffer>,
    handbrake: Pending<Buffer>,
    gears: [Pending<Buffer>; 4],
    cycles: Pending<String>,
    places: Pending<String>,
    motor: Pending<()>,
}

/// Всё, без чего мотор не завести.
struct Kit {
    engine: Buffer,
    loops: Buffer,
    cycles: MotorCycles,
    places: Loops,
}

struct Nodes {
    master: Gain,
    engine_tone: Filter,
    engine: Gain,
    exhaust: Gain,
    intake: Gain,
    tyre_tone: Filter,
    road_tone: Filter,
    cabin: Gain,
}

impl Nodes {
    fn new(context: &Context, output: &Node) -> Self {
        let gain = |value: f64, target: &Node| {
            let node = context.gain(value);
            node.connect(target);
            node
        };
        let lowpass = |frequency: f64, target: &Node| {
            let node = context.filter(FilterKind::Lowpass, frequency);
            node.q.set(0.5);
            node.connect(target);
            node
        };
        let master = gain(0.0, output);
        let engine_tone = lowpass(CABIN.engine_tone, &master);
        let engine = gain(0.0, &engine_tone);
        let bark = context.filter(FilterKind::Highshelf, 250.0);
        bark.gain.set(5.0);
        bark.connect(&engine);
        Self {
            exhaust: gain(CABIN.exhaust, &bark),
            intake: gain(CABIN.intake, &engine),
            tyre_tone: lowpass(CABIN.tyre_tone, &master),
            road_tone: lowpass(CABIN.road_tone, &master),
            cabin: gain(CABIN.cabin, &master),
            engine_tone,
            engine,
            master,
        }
    }
}

/// Кусок записи по кругу со своей громкостью.
struct Noise {
    source: Source,
    level: Param,
}

struct Running {
    start: f64,
    motor: Motor,
    horn: Noise,
    slide: Noise,
    handbrake_slide: Noise,
    burnout: Noise,
    road: Noise,
}

impl Running {
    const fn noises(&self) -> [&Noise; 5] {
        [&self.horn, &self.slide, &self.handbrake_slide, &self.burnout, &self.road]
    }
}

/// Звук машины, в которой едет игрок.
pub struct CarSound {
    context: Context,
    recordings: Recordings,
    kit: Option<Kit>,
    nodes: Nodes,
    running: Option<Running>,
    lift_until: f64,
    last_gear: Option<usize>,
}

impl CarSound {
    pub fn new(context: &Context, output: &Node, files: &Files) -> Self {
        let recordings = Recordings {
            engine: files.clip("car-engine"),
            loops: files.clip("car-loops"),
            start: files.clip("car-start"),
            handbrake: files.clip("car-handbrake"),
            gears: GEARS.map(|name| files.clip(name)),
            cycles: files.text("car-engine.json"),
            places: files.text("car-loops.json"),
            motor: context.prepare_motor(),
        };
        Self {
            context: context.clone(),
            recordings,
            kit: None,
            nodes: Nodes::new(context, output),
            running: None,
            lift_until: 0.0,
            last_gear: None,
        }
    }

    /// Мотор заводится, только когда загрузилось всё.
    fn load(&mut self) -> Option<&Kit> {
        if self.kit.is_none() {
            let Recordings { engine, loops, start, handbrake, gears, cycles, places, motor } = &self.recordings;
            let extras = [start, handbrake].into_iter().chain(gears);
            if !extras.into_iter().all(|clip| clip.get().is_some()) {
                return None;
            }
            motor.get()?;
            self.kit =
                Some(Kit { engine: engine.get()?.clone(), loops: loops.get()?.clone(), cycles: parse(cycles)?, places: parse(places)? });
        }
        self.kit.as_ref()
    }

    pub const fn is_running(&self) -> bool {
        self.running.is_some()
    }

    fn glide(&self, param: &Param, value: f64, time: f64) {
        param.glide(value, self.context.now(), time);
    }

    fn play(&self, clip: &Pending<Buffer>, level: f64, target: &Node, random: &mut dyn Random) {
        let Some(clip) = clip.get() else { return };
        let source = self.context.source(clip);
        source.rate.set(random.between(0.96, 1.04));
        let gain = self.context.gain(level);
        gain.connect(target);
        source.connect(&gain);
        source.start(self.context.now(), 0.0);
    }

    pub fn start(&mut self, random: &mut dyn Random) {
        if self.running.is_some() {
            return;
        }
        let (context, now) = (self.context.clone(), self.context.now());
        let Some(Kit { engine, loops, cycles, places }) = self.load() else { return };
        let (recording, places) = (loops.clone(), *places);
        let seed = (random.unit() * 4_294_967_296.0) as u32;
        let motor = context.motor(engine, cycles, SeededRandom::new(seed));
        motor.rpm.set(STARTING_RPM);
        let nodes = &self.nodes;
        motor.connect_output(0, &nodes.exhaust);
        motor.connect_output(1, &nodes.intake);
        let noise = |place: Loop, target: &Node| {
            let source = place.play(&context, &recording);
            let level = context.gain(0.0);
            level.connect(target);
            source.connect(&level);
            source.start(now, place.at);
            Noise { source, level: level.gain.clone() }
        };
        self.running = Some(Running {
            start: now,
            horn: noise(places.horn, &nodes.master),
            slide: noise(places.slide, &nodes.tyre_tone),
            handbrake_slide: noise(places.handbrake_slide, &nodes.tyre_tone),
            burnout: noise(places.burnout, &nodes.tyre_tone),
            road: noise(places.road, &nodes.road_tone),
            motor,
        });
        self.play(&self.recordings.start, 0.55, &nodes.engine_tone, random);
        let engine = &nodes.engine.gain;
        engine.cancel(now);
        engine.set_at(0.0, now);
        engine.glide(1.0, now + IGNITION_SILENCE, IGNITION_FADE / 3.0);
    }

    pub fn stop(&mut self) {
        let Some(running) = self.running.take() else { return };
        let now = self.context.now();
        self.glide(&running.motor.rpm, 260.0, 0.22);
        self.glide(&running.motor.load, 0.0, SHORT);
        self.nodes.engine.gain.cancel(now);
        self.nodes.engine.gain.glide(0.0, now, 0.16);
        for Noise { source, level } in running.noises() {
            self.glide(level, 0.0, 0.05);
            source.stop(now + 0.5);
        }
        running.motor.stop(now + 0.9);
    }

    /// Передача переключилась вверх или вниз: мотор на миг отпускает.
    pub fn shift(&mut self, is_up: bool, random: &mut dyn Random) {
        self.lift_until = self.context.now() + if is_up { SHIFT_PAUSE } else { SHIFT_PAUSE * 0.5 };
        let fresh: Vec<usize> = (0..GEARS.len()).filter(|&gear| Some(gear) != self.last_gear).collect();
        let gear = fresh[(random.unit() * fresh.len() as f64) as usize];
        self.last_gear = Some(gear);
        self.play(&self.recordings.gears[gear], 0.55, &self.nodes.cabin, random);
    }

    pub fn handbrake(&self, random: &mut dyn Random) {
        self.play(&self.recordings.handbrake, 0.8, &self.nodes.cabin, random);
    }

    pub fn update(&self, heard: &HeardDrive) {
        let Some(running) = &self.running else { return };
        let seat = if heard.inside { &CABIN } else { &STREET };
        self.glide(&self.nodes.master.gain, LEVEL, 0.06);
        self.glide(&self.nodes.cabin.gain, seat.cabin, SHORT);
        self.update_motor(running, heard, seat);
        self.update_tyres(running, heard.rolling, seat);
        self.update_road(running, heard.rolling, seat);
        self.glide(&running.horn.level, if heard.honk { seat.horn } else { 0.0 }, 0.012);
    }

    fn update_motor(&self, Running { motor, start, .. }: &Running, heard: &HeardDrive, seat: &Seat) {
        let now = self.context.now();
        let pull = if now < self.lift_until { 0.0 } else { js::clamp(heard.load, 0.0, 1.0) };
        self.glide(&motor.rpm, js::max(heard.rpm, ignition_rpm(now - start)), 0.025);
        self.glide(&motor.load, pull, 0.03);
        self.glide(&self.nodes.exhaust.gain, seat.exhaust, SHORT);
        self.glide(&self.nodes.intake.gain, seat.intake, SHORT);
        self.glide(&self.nodes.engine_tone.frequency, seat.engine_tone * (0.7 + 0.45 * pull), SHORT);
    }

    fn update_tyres(&self, running: &Running, rolling: Rolling, seat: &Seat) {
        let mix = mix_tyres(rolling, seat);
        self.glide(&self.nodes.tyre_tone.frequency, seat.tyre_tone, SHORT);
        self.glide(&running.slide.level, mix.slide, 0.04);
        self.glide(&running.handbrake_slide.level, mix.handbrake_slide, 0.04);
        self.glide(&running.burnout.level, mix.burnout, 0.06);
        for noise in [&running.slide, &running.handbrake_slide, &running.burnout] {
            self.glide(&noise.source.rate, mix.rate, 0.1);
        }
    }

    fn update_road(&self, Running { road, .. }: &Running, rolling: Rolling, seat: &Seat) {
        let mix = mix_road(rolling.speed, rolling.wet, seat);
        self.glide(&road.level, mix.level, 0.1);
        self.glide(&road.source.rate, mix.rate, 0.1);
        self.glide(&self.nodes.road_tone.frequency, mix.tone, 0.1);
    }

    pub fn mute(&self) {
        self.glide(&self.nodes.master.gain, 0.0, 0.08);
    }
}
