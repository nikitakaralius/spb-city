//! Что случилось за кадр и как это звучит.

use super::Sound;
use super::place::listener;
use crate::parts::player::News;
use crate::world::World;
use play::car::DriveEvent;
use play::health::HealthEvent;
use play::health::feet::FeetEvent;
use shared::js;
use shared::motion::PlayerMode;
use sound::city::{Hit, Surface};
use world::physics::loose::StreetEvent;
use world::player::PlayerEvent;

/// Сигналит водитель машины, в которую врезались.
const HORN: f64 = 0.8;
/// Сбитый прохожий.
const KNOCK: f64 = 0.8;
/// Пушка крепости при наводнении.
const FLOOD_CANNON: f64 = 500.;
/// Под землёй сирены не слышно.
const UNHEARD: f64 = 1e9;

fn hear_player(sound: &mut Sound, news: &News) {
    match news {
        News::Moved(PlayerEvent::Hit { hit, strength }) => sound.city.hit(*hit, *strength, 0.),
        News::Moved(PlayerEvent::Bump(strength)) => sound.city.bump(*strength),
        News::Moved(PlayerEvent::Step) => sound.city.step(Surface::Stone),
        News::Moved(PlayerEvent::MetroTrain) => sound.city.pass_metro(),
        News::Feet(FeetEvent::SlideStarted) => sound.start_slide(),
        News::Feet(FeetEvent::SlideEnded) => sound.end_slide(),
        News::Health(HealthEvent::Thud { loudness }) => sound.city.hit(Hit::Box, *loudness, 0.),
        News::Moved(_) | News::Feet(_) | News::Health(_) => {}
    }
}

fn hear_car(world: &mut World) {
    let World { sound, car, .. } = world;
    for event in &car.events {
        match event {
            DriveEvent::Bump { volume, .. } => sound.city.bump(*volume),
            DriveEvent::Honk => sound.city.hit(Hit::Horn, HORN, 0.),
            // в старой игре эти звуки написаны, но молчат
            DriveEvent::RailThud(_) | DriveEvent::StuckChanged(_) => {}
        }
    }
    for _ in 0..car.people_hit {
        sound.city.hit(Hit::Melon, KNOCK, 0.);
    }
}

fn hear_streets(world: &mut World) {
    let ear = listener(world);
    let World { sound, streets, player, props, .. } = world;
    for bell in &streets.bells {
        sound.city.ring_tram(bell.distance, ear.pan(bell.at));
    }
    if let Some(siren) = &streets.siren {
        let distance = if player.mode == PlayerMode::Sub { UNHEARD } else { js::hypot(&[siren.distance, player.eye_height - 2.]) };
        sound.city.siren(distance, siren.at.map_or(0., |at| ear.pan(at)));
    }
    for event in &props.events {
        match event {
            StreetEvent::Sound { sound: thing, volume, at } => {
                if let Some(hit) = thing.hit() {
                    sound.city.hit(hit, *volume, ear.pan(*at));
                }
            }
            StreetEvent::Cheer(pitch) => sound.city.ouch(*pitch),
            _ => {}
        }
    }
}

fn hear_weather(world: &mut World) {
    let World { sound, outdoors, .. } = world;
    if let Some(distance) = outdoors.thunder {
        sound.city.thunder(distance);
    }
    let is_flooding = outdoors.flood.is_flooding();
    if outdoors.flood_news.fires_cannon || (is_flooding && !sound.was_flooding) {
        sound.city.cannon(FLOOD_CANNON);
    }
    sound.was_flooding = is_flooding;
}

pub fn step(world: &mut World) {
    let World { sound, player, .. } = world;
    for news in &player.news {
        hear_player(sound, news);
    }
    hear_car(world);
    hear_streets(world);
    hear_weather(world);
}
