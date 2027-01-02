//! Звук: город вокруг игрока, его машина, удары, выстрелы и музыка. Всё сводит пульт `sound::city::CitySound`.
//!
//! Образец: `client/src/engine/page/player/surroundings.ts`, `client/src/car/voice.ts` и `client/src/music/index.ts`.

mod events;
mod fight;
mod place;

use crate::input::InputEvent;
use crate::part::{Part, Setup};
use crate::parts::car;
use crate::platform::{Speakers, Storage};
use crate::screen::command::Command;
use crate::screen::shown::Volume;
use crate::world::World;
use play::car::CrashEvent;
use render::stage::Stage;
use shared::random::SeededRandom;
use sound::car::{CarVoice, CrashNoise, Driving, Listener};
use sound::city::{CitySound, VolumeMemory};
use sound::engines::{EngineKind, EngineVoice, Mix};
use sound::files::Files;
use sound::graph::Context;
use sound::gun::{GunPlay, GunStep, GunVoice};
use sound::music::{BattleFacts, Music};
use sound::slide::{SlideSound, Sliding};
use std::rc::Rc;
use world::physics::surroundings::Ear;

/// Под этим именем громкость лежит и у старой игры.
const VOLUME_KEY: &str = "spbvol";

struct KeptVolume(Rc<dyn Storage>);

impl VolumeMemory for KeptVolume {
    fn read(&self) -> Option<String> {
        self.0.get(VOLUME_KEY)
    }

    fn write(&mut self, text: &str) {
        self.0.set(VOLUME_KEY, text);
    }
}

/// Чего ждёт музыка от остальной игры. Пишут розыск и бой, до своего шага каждый кадр.
#[derive(Clone, Copy, Debug, Default)]
pub struct MusicMood {
    /// За игроком гонятся: в городе играет музыка.
    pub is_wanted: bool,
    /// Круг и этап боя; пусто, когда связи с сервером нет.
    pub battle: Option<BattleFacts>,
    /// Место игрока, когда бой для него кончился.
    pub place: Option<u32>,
}

/// Моторы и ветер, которых ведут сеть и бой. Пишут их каждый кадр.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hum {
    /// Самолёт боя.
    pub plane: Option<Mix>,
    /// Ветер под куполом.
    pub wind: Option<Mix>,
    pub own_scooter: Option<Mix>,
    /// Ближайший чужой самокат.
    pub other_scooter: Option<Mix>,
    /// Ближайший истребитель.
    pub jet: Option<Mix>,
}

/// Всё, что слышно.
pub struct Sound {
    /// Пульт города: удары, взрывы, свист пуль, крики, сирена.
    pub city: CitySound,
    pub mood: MusicMood,
    pub hum: Hum,
    engines: [EngineVoice; 5],
    /// Что слышно вокруг: вода, деревья и дорога от 0 до 1.
    pub ear: Ear,
    random: SeededRandom,
    /// ещё не открытые колонки
    speakers: Option<Rc<dyn Speakers>>,
    is_asleep: bool,
    guns: GunVoice,
    car: CarVoice,
    crash: CrashNoise,
    slides: SlideSound,
    slide: Option<Sliding>,
    music: Music,
    /// который шаг ноги прозвучал
    foot: i64,
    was_flooding: bool,
    was_underground: bool,
}

impl Sound {
    pub fn new(setup: &mut Setup) -> Self {
        let (platform, launch) = (setup.platform, setup.launch);
        let seed = launch.seed.unwrap_or_else(|| platform.clock.date() as u64 as u32);
        let is_silent = launch.is_muted || launch.is_bench;
        Self {
            city: CitySound::new(KeptVolume(Rc::clone(&platform.storage)), SeededRandom::new(seed ^ 0x50D)),
            mood: MusicMood::default(),
            hum: Hum::default(),
            engines: [EngineKind::Plane, EngineKind::Wind, EngineKind::Scooter, EngineKind::Scooter, EngineKind::Jet].map(EngineVoice::new),
            ear: Ear::default(),
            random: SeededRandom::new(seed ^ 0xEA2),
            speakers: platform.speakers.clone().filter(|_| !is_silent),
            is_asleep: false,
            guns: GunVoice::default(),
            car: CarVoice::default(),
            crash: CrashNoise::default(),
            slides: SlideSound::default(),
            slide: None,
            music: Music::new(launch.is_battle),
            foot: 0,
            was_flooding: false,
            was_underground: false,
        }
    }

    /// Первое нажатие открывает колонки: до него браузер звук не даёт.
    pub(crate) fn wake_by(&mut self, event: &InputEvent) {
        if self.is_asleep || !matches!(event, InputEvent::KeyDown { .. } | InputEvent::MouseDown(_) | InputEvent::TouchDown { .. }) {
            return;
        }
        let Some(speakers) = self.speakers.take() else { return self.city.wake() };
        match speakers.open() {
            Ok((context, files)) => self.start(context, files),
            Err(reason) => eprintln!("Колонки не открылись: {reason}"),
        }
    }

    /// Играет сюда. Колонки открываются сами, это для звука в память.
    pub fn start(&mut self, context: Context, files: Files) {
        self.city.start(context, files);
    }

    /// Выстрел, перезарядка и всё, что звучит в руках: своих и чужих.
    pub fn play_gun(&mut self, step: GunStep, weapon: Option<&str>, play: GunPlay) {
        self.guns.play(&self.city, step, weapon, play, &mut self.random);
    }

    /// Шарканье подката чужого игрока.
    pub fn play_slide(&mut self, loudness: f64, pan: f64) {
        let _ = self.slides.play(&self.city, loudness, pan, &mut self.random);
    }

    /// Из города в бой или обратно: музыка звучит по другим правилам.
    pub fn retune(&mut self, is_battle: bool) {
        (self.mood, self.hum) = (MusicMood::default(), Hum::default());
        self.music.retune(is_battle);
    }

    fn start_slide(&mut self) {
        self.slide = Some(self.slides.play(&self.city, 1., 0., &mut self.random));
    }

    fn end_slide(&mut self) {
        if let Some(slide) = self.slide.take() {
            slide.cut(&self.city);
        }
    }
}

/// Кнопка звука и ползунок.
fn step_volume(world: &mut World) {
    let World { sound, screen, .. } = world;
    while let Some(level) = screen.take(|command| if let Command::Volume(level) = command { Some(*level) } else { None }) {
        sound.city.set_volume(level);
    }
    while screen.take(|command| matches!(command, Command::KeepVolume).then_some(())).is_some() {
        sound.city.keep_volume();
    }
    while screen.take(|command| matches!(command, Command::ToggleSound).then_some(())).is_some() {
        sound.city.toggle();
    }
    screen.shown.volume = Some(Volume { level: sound.city.volume().level(), is_on: sound.city.is_on() });
}

/// Мотор, шины и ветер своей машины.
fn step_car(world: &mut World, stage: &Stage, dt: f64) {
    let World { sound, car, input, .. } = world;
    let (is_at_wheel, inside) = (car.is_at_wheel(), car.is_inside());
    let vehicle = &mut car.vehicle;
    let shifts = vehicle.car.drive.state.events.drain(..).map(|shift| shift.is_up).collect();
    let (state, drive) = (&vehicle.state, &vehicle.car.drive.state);
    let driving = Driving {
        on: vehicle.own.is_driving,
        rpm: state.rpm,
        throttle: state.throttle,
        speed: state.speed,
        side_speed: state.side_speed,
        braking: state.is_braking,
        slip_front: drive.slip_front,
        slip_rear: drive.slip_rear,
        spin: drive.spin,
        wet: stage.scene.shared.wet.number(),
        honk: is_at_wheel && input.is_any_down(&["KeyC", "Horn"]),
        inside,
        shifts,
    };
    let Sound { city, car: voice, random, .. } = sound;
    voice.hold_handbrake(driving.on && vehicle.state.is_handbrake_on, random);
    voice.play(city, &driving, dt, random);
}

/// Удары и визг битых машин.
fn step_crashes(world: &mut World, stage: &Stage) {
    let bodies = car::sliding(world);
    let World { sound, car, player, moment, .. } = world;
    let listener = Listener { x: player.x, y: player.y, yaw: player.yaw };
    let Sound { city, crash, random, .. } = sound;
    for event in &car.crunches {
        if let CrashEvent::Crunch { at: [x, y], strength } = *event {
            crash.crunch(city, &listener, (x, y), strength, moment.now, random);
        }
    }
    crash.squeal(city, &listener, &bodies, stage.scene.shared.winter.number());
}

fn step_engines(world: &mut World, dt: f64) {
    let Sound { city, hum, engines, random, .. } = &mut world.sound;
    let mixes = [hum.plane, hum.wind, hum.own_scooter, hum.other_scooter, hum.jet];
    for (voice, mix) in engines.iter_mut().zip(mixes) {
        voice.step(city, mix, dt, random);
    }
}

fn step_music(world: &mut World) {
    let Sound { city, music, mood, random, .. } = &mut world.sound;
    let now = world.moment.now;
    if world.launch.is_battle {
        music.step_battle(city, now, mood.battle.as_ref(), mood.place, random);
    } else {
        music.step_city(city, now, mood.is_wanted, random);
    }
}

impl Part for Sound {
    fn step(world: &mut World, stage: &mut Stage, dt: f64) {
        let sound = &mut world.sound;
        sound.city.tick(world.moment.now);
        sound.guns.prepare(&sound.city);
        sound.slides.prepare(&sound.city);
        step_volume(world);
        if !world.is_veiled {
            events::step(world);
            fight::hear(world);
            place::step(world, dt);
            step_crashes(world, stage);
        }
        step_car(world, stage, dt);
        step_engines(world, dt);
        step_music(world);
    }

    fn sleep(world: &mut World, is_asleep: bool) {
        let sound = &mut world.sound;
        sound.is_asleep = is_asleep;
        if is_asleep { sound.city.sleep() } else { sound.city.wake() }
    }
}
