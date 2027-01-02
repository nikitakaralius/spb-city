//! Весь звук города: пульт, фон места, машины, шаги, погода, метро и удары.

mod ambience;
mod echo;
mod explosions;
mod impacts;
mod impulse;
mod limiter;
mod metro;
mod mixer;
pub mod scape;
mod signals;
pub mod space;
mod steps;
mod synth;
mod traffic;
mod volume;

use indexmap::IndexMap;
use shared::random::Random;

pub use self::ambience::Surroundings;
pub use self::impacts::Hit;
pub use self::impulse::{Echo, ImpulseShape, make_impulse};
pub use self::limiter::limit;
pub use self::metro::MetroNoise;
pub use self::mixer::{Buses, Level, Mixer};
use self::scape::{Scape, SoundPlace};
use self::space::Space;
pub use self::steps::{Surface, step_force};
pub use self::traffic::{CarMotion, CarTone, HeardCar, HeardTraffic, HeardTram, car_tone};
pub use self::volume::{Volume, VolumeMemory};
use crate::clip::{LoopedClip, Play, Takes};
use crate::files::{Files, Pending};
use crate::graph::{Buffer, Context, Node};

/// Сколько записей в каждом наборе, файлы `sounds/city/<набор>-<номер>.m4a`.
const SETS: [(&str, usize); 13] = [
    ("thunder-near", 2),
    ("thunder-far", 2),
    ("firework", 3),
    ("cannon", 1),
    ("splash", 1),
    ("horn", 1),
    ("ouch", 2),
    ("whizz", 4),
    ("hit-metal", 2),
    ("hit-wood", 2),
    ("hit-body", 2),
    ("hit-glass", 2),
    ("metro-doors", 1),
];

/// То, что прозвучит чуть позже.
#[derive(Clone, Copy, Debug)]
enum Later {
    Bell { level: f64, rate: f64 },
    WingFlap { level: f64 },
    LowChime,
    MetroGone,
}

/// Звук, который уже запущен: узлы и записи.
struct Stage {
    context: Context,
    files: Files,
    mixer: Mixer,
    noise: Buffer,
    sets: IndexMap<&'static str, Takes>,
    scape: Scape,
    traffic: traffic::TrafficVoices,
    steps: steps::Steps,
    siren: Option<signals::Siren>,
    tram_bell: Pending<Buffer>,
    church_bell: Pending<Buffer>,
    metro: metro::Metro,
    boat: (Option<Pending<Buffer>>, Option<LoopedClip>),
    last_quarter: Option<u32>,
    clock: f64,
    later: Vec<(f64, Later)>,
}

impl Stage {
    fn new(context: Context, files: Files, gain: f64, random: &mut dyn Random) -> Self {
        let noise = synth::make_noise(&context, 4.0, random);
        let mixer = Mixer::new(&context, gain, random);
        Self {
            sets: SETS.iter().map(|&(name, count)| (name, Takes::load(&files, &format!("city/{name}"), count))).collect(),
            scape: Scape::new(random),
            traffic: traffic::TrafficVoices::new(&context, &mixer.buses.city, &files),
            steps: steps::Steps::new(&files),
            siren: None,
            tram_bell: files.clip("city/tram-bell"),
            church_bell: files.clip("city/bell"),
            metro: metro::Metro::default(),
            boat: (None, None),
            last_quarter: None,
            clock: 0.0,
            later: Vec::new(),
            context,
            files,
            mixer,
            noise,
        }
    }

    fn pick(&mut self, set: &str, random: &mut dyn Random) -> Option<Buffer> {
        self.sets.get_mut(set)?.pick(random)
    }

    /// Через сколько миллисекунд.
    fn later(&mut self, wait: f64, what: Later) {
        self.later.push((self.clock + wait, what));
    }

    fn step(&mut self, surface: Surface, random: &mut dyn Random) {
        self.steps.step(&self.context, &self.mixer.buses.world, surface, random);
    }

    fn catch_up(&mut self, now: f64, is_on: bool, random: &mut dyn Random) {
        self.clock = now;
        let (mut due, waiting): (Vec<_>, Vec<_>) = std::mem::take(&mut self.later).into_iter().partition(|(at, _)| *at <= now);
        self.later = waiting;
        due.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, what) in due {
            match what {
                Later::Bell { level, rate } if is_on => {
                    if let Some(bell) = self.church_bell.get() {
                        self.play(bell, Play { level, rate, air: 3500.0, ..Play::default() });
                    }
                }
                Later::WingFlap { level } if is_on => self.wing_flap(level, random),
                Later::Bell { .. } | Later::WingFlap { .. } => {}
                Later::LowChime => self.chime(587.0, 0.7),
                Later::MetroGone => self.leave_metro(),
            }
        }
    }
}

/// Звук города. До `start` молчит и ничего не теряет, кроме самих звуков.
pub struct CitySound {
    volume: Volume,
    random: Box<dyn Random>,
    stage: Option<Stage>,
}

impl CitySound {
    pub fn new(memory: impl VolumeMemory + 'static, random: impl Random + 'static) -> Self {
        Self { volume: Volume::new(memory), random: Box::new(random), stage: None }
    }

    /// Включает звук. В браузере это можно сделать только в ответ на действие игрока.
    pub fn start(&mut self, context: Context, files: Files) {
        if self.stage.is_some() {
            return self.wake();
        }
        if !context.is_running() {
            context.resume();
        }
        self.stage = Some(Stage::new(context, files, self.volume.gain(), &mut *self.random));
    }

    /// Звать каждый кадр: доигрывает отложенное. Время в миллисекундах.
    pub fn tick(&mut self, now: f64) {
        let is_on = self.is_on();
        if let Some(stage) = &mut self.stage {
            stage.catch_up(now, is_on, &mut *self.random);
        }
    }

    pub const fn is_on(&self) -> bool {
        self.volume.is_on()
    }

    /// Готов ли звук к чужим голосам: включён, запущен и не спит.
    pub fn is_heard(&self) -> bool {
        self.is_on() && self.context().is_some_and(Context::is_running)
    }

    pub fn context(&self) -> Option<&Context> {
        self.stage.as_ref().map(|stage| &stage.context)
    }

    pub fn files(&self) -> Option<&Files> {
        self.stage.as_ref().map(|stage| &stage.files)
    }

    /// Дорожки пульта для оружия, машины игрока и музыки.
    pub fn buses(&self) -> Option<&Buses> {
        self.stage.as_ref().map(|stage| &stage.mixer.buses)
    }

    /// Дорожка мира: сюда играет всё, что происходит вокруг.
    pub fn world(&self) -> Option<&Node> {
        self.buses().map(|buses| &*buses.world)
    }

    pub fn level(&self) -> Option<Level> {
        self.stage.as_ref().map(|stage| stage.mixer.level())
    }

    /// Пульту: на что похоже место вокруг.
    pub fn place(&mut self, space: &Space) {
        if let Some(stage) = &mut self.stage {
            stage.mixer.place(space);
        }
    }

    /// Фон ненадолго уступает выстрелу.
    pub fn duck(&self, loudness: f64) {
        if let Some(stage) = &self.stage {
            stage.mixer.duck(loudness);
        }
    }

    pub const fn volume(&self) -> &Volume {
        &self.volume
    }

    fn apply_volume(&self) {
        if let Some(stage) = &self.stage {
            stage.mixer.turn(self.volume.gain());
        }
    }

    pub fn set_volume(&mut self, level: f64) {
        self.volume.set(level);
        self.apply_volume();
    }

    /// Игрок отпустил ползунок: эту громкость и запомнить.
    pub fn keep_volume(&mut self) {
        self.volume.keep();
    }

    pub fn toggle(&mut self) -> bool {
        self.volume.toggle();
        self.apply_volume();
        self.is_on()
    }

    /// Игра снова на виду.
    pub fn wake(&self) {
        if let Some(context) = self.context().filter(|context| !context.is_running()) {
            context.resume();
        }
    }

    /// Игру спрятали.
    pub fn sleep(&self) {
        if let Some(context) = self.context().filter(|context| context.is_running()) {
            context.suspend();
        }
    }

    /// Запущенный и не выключенный звук.
    fn audible(&mut self) -> Option<(&mut Stage, &mut dyn Random)> {
        if !self.volume.is_on() {
            return None;
        }
        Some((self.stage.as_mut()?, &mut *self.random))
    }

    /// Удар; `strength` от 0 до 1, `pan` сторона.
    pub fn hit(&mut self, hit: Hit, strength: f64, pan: f64) {
        if let Some((stage, random)) = self.audible() {
            stage.hit(hit, strength, pan, random);
        }
    }

    /// Человек вскрикнул; до половины голос выше.
    pub fn ouch(&mut self, voice: f64) {
        if let Some((stage, random)) = self.audible() {
            stage.ouch(voice, random);
        }
    }

    pub fn bump(&mut self, strength: f64) {
        if let Some((stage, random)) = self.audible() {
            stage.bump(strength, random);
        }
    }

    /// Пуля прошла рядом; `closeness`: 1 у самого уха.
    pub fn whizz(&mut self, closeness: f64, pan: f64) {
        if let Some((stage, random)) = self.audible() {
            stage.whizz(closeness, pan, random);
        }
    }

    pub fn boom(&mut self, distance: f64) {
        if let Some((stage, random)) = self.audible() {
            stage.boom(distance, random);
        }
    }

    pub fn thunder(&mut self, distance: f64) {
        if let Some((stage, random)) = self.audible() {
            stage.thunder(distance, random);
        }
    }

    pub fn cannon(&mut self, distance: f64) {
        if let Some((stage, random)) = self.audible() {
            stage.cannon(distance, random);
        }
    }

    pub fn step(&mut self, surface: Surface) {
        if let Some((stage, random)) = self.audible() {
            stage.step(surface, random);
        }
    }

    /// Полиция рядом: звать, пока она есть, сирена затихает сама.
    pub fn siren(&mut self, distance: f64, pan: f64) {
        let is_on = self.is_on();
        if let Some(stage) = &mut self.stage {
            stage.siren(distance, pan, is_on);
        }
    }

    pub fn ring_tram(&mut self, distance: f64, pan: f64) {
        if let Some((stage, _)) = self.audible() {
            stage.ring_tram(distance, pan);
        }
    }

    /// Две ноты перед закрытием дверей метро.
    pub fn metro_chime(&mut self) {
        if let Some((stage, _)) = self.audible() {
            stage.chime(784.0, 0.5);
            stage.later(260.0, Later::LowChime);
        }
    }

    pub fn metro_doors(&mut self) {
        if let Some((stage, random)) = self.audible() {
            stage.open_metro_doors(random);
        }
    }

    /// Игрок в метро; `None`, когда вышел.
    pub fn ride_metro(&mut self, metro: Option<MetroNoise>) {
        let is_on = self.is_on();
        if let Some(stage) = &mut self.stage
            && stage.ride_metro(metro, is_on, &mut *self.random)
        {
            stage.step(Surface::Stone, &mut *self.random);
        }
    }

    /// Спуск и подъём: поезд пронёсся где-то внизу.
    pub fn pass_metro(&mut self) {
        if let Some(stage) = &mut self.stage {
            stage.pass_metro(&mut *self.random);
        }
    }

    /// Катер и куранты. Отвечает `true` ровно в полдень: пора стрелять из пушки.
    pub fn update(&mut self, surroundings: Surroundings) -> bool {
        self.audible().is_some_and(|(stage, random)| stage.surround(surroundings, random))
    }

    /// Фон места.
    pub fn surround(&mut self, place: &SoundPlace, dt: f64) {
        if let Some((stage, random)) = self.audible() {
            stage.scape.update(&stage.context, &stage.mixer.buses, &stage.files, place, dt, random);
        }
    }

    /// Ближайшие машины и трамвай.
    pub fn drive(&mut self, traffic: &HeardTraffic, dt: f64) {
        if let Some((stage, random)) = self.audible() {
            stage.traffic.update(traffic, dt, random);
        }
    }
}
