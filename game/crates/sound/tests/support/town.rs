use std::collections::{BTreeMap, HashSet};
use std::rc::Rc;

use serde::Deserialize;
use serde_json::Value;
use sound::car::{CarSound, CrashSound, Earshot, HeardDrive, Rolling};
use sound::city::scape::SoundPlace;
use sound::city::space::Space;
use sound::city::{CitySound, HeardCar, HeardTraffic, HeardTram, Hit, MetroNoise, Surface, Surroundings};
use sound::engines::{EngineKind, EngineVoice, Mix};
use sound::files::Files;
use sound::graph::Context;
use sound::gun::{GunOuts, GunPlay, GunSound, GunStep};
use sound::music::{BattleFacts, BattlePhase, Circle, MusicOut, Player, choose_for_battle, pieces_ahead};

use super::{Dice, NoMemory, RATE, STEP};

const MOTOR_SEED: f64 = 77.0;

#[derive(Deserialize)]
pub struct Scene {
    steps: usize,
    events: Vec<Vec<Value>>,
    #[serde(default)]
    every: Vec<Vec<Value>>,
}

pub fn scenes() -> BTreeMap<String, Scene> {
    serde_json::from_str(include_str!("../scenes.json")).unwrap()
}

fn index(value: &Value) -> usize {
    value.as_u64().unwrap() as usize
}

impl Scene {
    fn calls(&self) -> Vec<Vec<Vec<Value>>> {
        let mut calls = vec![Vec::new(); self.steps];
        for event in &self.events {
            calls[index(&event[0])].push(event[1..].to_vec());
        }
        for event in &self.every {
            for step in (index(&event[0])..index(&event[1])).step_by(index(&event[2])) {
                calls[step].push(event[3..].to_vec());
            }
        }
        calls
    }
}

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap_or(0.0)
}

fn field(value: &Value, name: &str) -> f64 {
    number(&value[name])
}

fn flag(value: &Value, name: &str) -> bool {
    value[name].as_bool().unwrap_or(false)
}

fn space(value: &Value) -> Space {
    Space { yard: field(value, "yard"), street: field(value, "street"), open: field(value, "open"), hall: field(value, "hall") }
}

fn mix(value: &Value) -> Option<Mix> {
    value.is_object().then(|| Mix {
        level: field(value, "level"),
        tone: field(value, "tone"),
        pan: field(value, "pan"),
        flap: field(value, "flap"),
    })
}

fn traffic(value: &Value) -> HeardTraffic {
    let car = |car: &Value| HeardCar {
        car: index(&car["car"]) as u64,
        distance: field(car, "distance"),
        speed: field(car, "speed"),
        pan: field(car, "pan"),
        is_big: flag(car, "isBig"),
    };
    let tram = value["tram"].is_object().then(|| &value["tram"]).map(|tram| HeardTram {
        distance: field(tram, "distance"),
        speed: field(tram, "speed"),
        pan: field(tram, "pan"),
    });
    HeardTraffic { cars: value["cars"].as_array().unwrap().iter().map(car).collect(), tram, wetness: field(value, "wetness") }
}

fn hit(name: &str) -> Hit {
    match name {
        "metal" => Hit::Metal,
        "glass" => Hit::Glass,
        "melon" => Hit::Melon,
        "box" => Hit::Box,
        "splash" => Hit::Splash,
        "horn" => Hit::Horn,
        "ball" => Hit::Ball,
        "snow" => Hit::Snow,
        "alarm0" => Hit::AlarmLow,
        "alarm1" => Hit::AlarmHigh,
        "quack" => Hit::Quack,
        "wing" => Hit::Wing,
        "flap" => Hit::Flap,
        _ => panic!("удар {name}"),
    }
}

fn surface(name: &str) -> Surface {
    match name {
        "grass" => Surface::Grass,
        "snow" => Surface::Snow,
        "roof" => Surface::Roof,
        _ => Surface::Stone,
    }
}

fn gun_step(name: &str) -> GunStep {
    use GunStep::{Bolt, Casing, Dry, Kill, MagazineIn, MagazineOut, Pickup, Pump, Quiet, Raise, Shell, Shot};
    [Shot, Quiet, MagazineOut, MagazineIn, Bolt, Raise, Casing, Shell, Pump, Dry, Pickup, Kill]
        .into_iter()
        .find(|step| step.name() == name)
        .unwrap()
}

struct Town {
    city: CitySound,
    dice: Dice,
    gun: Option<GunSound>,
    car: Option<CarSound>,
    crash: Option<CrashSound>,
    engines: [(&'static str, EngineVoice); 4],
    player: Player,
}

impl Town {
    fn start(context: Context, files: &Files, names: &HashSet<&str>) -> Self {
        let dice = Dice::new(1);
        let mut city = CitySound::new(NoMemory, dice.clone());
        city.start(context.clone(), Rc::clone(files));
        let (buses, world) = (city.buses().unwrap(), city.world().unwrap());
        let outs = || GunOuts { shots: (*buses.shots).clone(), hands: (*buses.hands).clone(), signs: (*buses.signs).clone() };
        Self {
            gun: names.contains("gun").then(|| GunSound::new(&context, outs(), files)),
            car: names.contains("car").then(|| CarSound::new(&context, world, files)),
            crash: names.contains("crash").then(|| CrashSound::new(&context, world, files)),
            engines: [("plane", EngineKind::Plane), ("wind", EngineKind::Wind), ("scooter", EngineKind::Scooter), ("jet", EngineKind::Jet)]
                .map(|(name, kind)| (name, EngineVoice::new(kind))),
            player: Player::default(),
            city,
            dice,
        }
    }

    fn call(&mut self, call: &[Value]) {
        let (name, args) = (call[0].as_str().unwrap(), &call[1..]);
        let at = |i: usize| args.get(i).map_or(0.0, number);
        let text = |i: usize| args[i].as_str().unwrap_or_default();
        let Self { city, dice, gun, car, crash, engines, player } = self;
        match name {
            "place" => city.place(&Space { yard: at(0), street: at(1), open: at(2), hall: at(3) }),
            "hit" => city.hit(hit(text(0)), at(1), at(2)),
            "ouch" => city.ouch(at(0)),
            "bump" => city.bump(at(0)),
            "whizz" => city.whizz(at(0), at(1)),
            "boom" => city.boom(at(0)),
            "thunder" => city.thunder(at(0)),
            "cannon" => city.cannon(at(0)),
            "step" => city.step(surface(text(0))),
            "siren" => city.siren(at(0), at(1)),
            "tram" => city.ring_tram(at(0), at(1)),
            "chime" => city.metro_chime(),
            "doors" => city.metro_doors(),
            "metro" => {
                let noise = &args[0];
                let [ride_shake, near, on_escalator, bob_phase] =
                    ["rideShake", "near", "isOnEscalator", "bobPhase"].map(|name| field(noise, name));
                city.ride_metro(Some(MetroNoise { ride_shake, near, on_escalator, bob_phase, is_walking: flag(noise, "step") }));
            }
            "nometro" => city.ride_metro(None),
            "pass" => city.pass_metro(),
            "duck" => city.duck(at(0)),
            "volume" => city.set_volume(at(0)),
            "update" => {
                city.update(Surroundings { boat: args[0] == true, speed: at(1), fort: at(2), time: (at(3) as u32, at(4) as u32) });
            }
            "surround" => {
                let place = &args[0];
                let [water, green, road, rain, height, speed] =
                    ["water", "green", "road", "rain", "height", "speed"].map(|name| field(place, name));
                city.surround(
                    &SoundPlace {
                        water,
                        green,
                        road,
                        rain,
                        winter: flag(place, "winter"),
                        night: flag(place, "night"),
                        height,
                        speed,
                        space: space(&place["space"]),
                    },
                    at(1),
                );
            }
            "drive" => city.drive(&traffic(&args[0]), at(1)),
            "gun" => gun.as_mut().unwrap().play(
                gun_step(text(0)),
                args[1].as_str(),
                GunPlay { loudness: at(2), pan: at(3), tone: at(4), delay: at(5) },
                dice,
            ),
            "carStart" => {
                dice.put(MOTOR_SEED / 4_294_967_296.0);
                car.as_mut().unwrap().start(dice);
            }
            "carShift" => car.as_mut().unwrap().shift(text(0) == "up", dice),
            "handbrake" => car.as_ref().unwrap().handbrake(dice),
            "carStop" => car.as_mut().unwrap().stop(),
            "car" => {
                let heard = &args[0];
                let [rpm, load, speed, slide, spin, wet] = ["rpm", "load", "speed", "slide", "spin", "wet"].map(|name| field(heard, name));
                let rolling = Rolling { speed, slide, spin, braking: flag(heard, "braking"), wet };
                car.as_ref().unwrap().update(&HeardDrive { rolling, rpm, load, honk: flag(heard, "honk"), inside: flag(heard, "inside") });
            }
            "crash" => crash.as_mut().unwrap().hit(at(0), Earshot { nearness: at(1), side: at(2) }, dice),
            "skid" => crash.as_mut().unwrap().skid(at(0)),
            "battle" => {
                let phase = Some(if text(0) == "gathering" { BattlePhase::Gathering } else { BattlePhase::Fight });
                let zone = args[1].is_number().then(|| Circle { stage: at(1) as i32, since: at(2), until: at(3) });
                let facts = BattleFacts { phase, zone, now: at(4), out: args[5] == true };
                let choice = choose_for_battle(&facts);
                let out = MusicOut { context: city.context().unwrap(), output: &city.buses().unwrap().music, files: city.files().unwrap() };
                player.step(&out, choice.play, &pieces_ahead(&facts), choice.room > 0.0);
            }
            _ => {
                let (_, voice) = engines.iter_mut().find(|(engine, _)| *engine == name).unwrap_or_else(|| panic!("{name}"));
                voice.step(city, mix(&args[0]), at(1), dice);
            }
        }
    }
}

/// Сцена в работе: город и всё, что с ним случится по шагам.
pub struct Stage {
    calls: Vec<Vec<Vec<Value>>>,
    town: Town,
}

impl Stage {
    pub fn new(scene: &Scene, context: Context, files: &Files) -> Self {
        let calls = scene.calls();
        let names = calls.iter().flatten().filter_map(|call| call[0].as_str()).collect();
        Self { town: Town::start(context, files, &names), calls }
    }

    pub fn step(&mut self, step: usize) {
        self.town.city.tick((step * STEP * 1000) as f64 / RATE);
        for call in &self.calls[step] {
            self.town.call(call);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn render(scene: &Scene) -> super::Sides {
    let (context, mut studio) = Context::offline(RATE);
    let shelf = Rc::new(super::StepShelf::new(&context));
    let files: Files = Rc::clone(&shelf) as Files;
    let mut sides = [Vec::new(), Vec::new()];
    let mut stage = Stage::new(scene, context, &files);
    for step in 0..scene.steps {
        shelf.settle();
        stage.step(step);
        for (side, fresh) in sides.iter_mut().zip(studio.render(STEP)) {
            side.extend(fresh);
        }
    }
    sides
}
