//! Где стоит игрок и что там слышно: вода, деревья, машины, трамвай, эхо и свои шаги.

use crate::parts::streets;
use crate::world::World;
use shared::js;
use shared::motion::PlayerMode;
use std::borrow::Cow;
use std::f64::consts::PI;
use world::physics::surroundings::{Around, Ear, Listener, StreetCar, Trees};
use world::town::Town;

const VOICES: usize = 6;
const PHONE_VOICES: usize = 3;
/// Нарышкин бастион, откуда бьют в полдень.
const BASTION: [f64; 2] = [-60., 1080.];

pub fn listener(world: &World) -> Listener {
    Listener { x: world.player.x, y: world.player.y, yaw: world.player.yaw }
}

fn trees_in(town: &Town, tile: usize) -> Option<Trees<'_>> {
    let tile = town.tiles.get(&tile)?;
    let places = tile.plants.iter().flat_map(|plant| [plant.x as f32, plant.z as f32]).collect();
    Some(Trees { origin: tile.origin, places: Cow::Owned(places) })
}

/// С какой скоростью воздух шумит в ушах.
fn own_speed(world: &World) -> f64 {
    match world.player.mode {
        PlayerMode::Boat => world.player.body.boat.speed.abs(),
        PlayerMode::Fly => js::hypot(&world.player.body.fly_velocity),
        _ => 0.,
    }
}

fn step_feet(world: &mut World, is_winter: bool) {
    let World { sound, player, .. } = world;
    let foot = (player.bob_phase / PI).floor() as i64;
    if foot == sound.foot {
        return;
    }
    sound.foot = foot;
    if matches!(player.mode, PlayerMode::Roof | PlayerMode::Walk) && !player.is_in_air {
        sound.city.step(sound.ear.surface(player.mode, is_winter));
    }
}

pub fn step(world: &mut World, dt: f64) {
    let (listener, own_speed, mode) = (listener(world), own_speed(world), world.player.mode);
    let eye_height = world.player.eye_height;
    let sky = world.outdoors.day.sky();
    let (is_winter, is_night) = (sky.winter > 0.5, sky.night > 0.5);
    let mut ear = std::mem::take(&mut world.sound.ear);
    let around = Around {
        listener,
        mode,
        eye_height,
        own_speed,
        pour: world.outdoors.drawing.weather.pour(),
        is_winter,
        is_night,
        is_flooded: world.outdoors.flood.is_on_streets(),
        time: world.platform.clock.time_of_day(),
        ground: &world.ground,
        trees_in: &|tile| trees_in(&world.town.around, tile),
        cars: &|| {
            let standing = world.streets.standing.iter().filter_map(|(id, car)| StreetCar::of_standing(id, car));
            world.streets.traffic.cars().iter().map(StreetCar::from).chain(standing).collect()
        },
        trams: &world.streets.trams.trams,
        voices: if world.platform.is_mobile { PHONE_VOICES } else { VOICES },
    };
    let is_near = mode != PlayerMode::Sub && Ear::is_near_ground(mode, eye_height);
    if is_near {
        ear.measure(&around, dt);
    }
    let heard = ear.listen(&around, dt);
    let water = ear.levels.water;
    world.sound.ear = ear;
    if is_near {
        streets::step_gulls(world, dt, water);
        step_feet(world, is_winter);
    }
    let is_underground = mode == PlayerMode::Sub;
    if std::mem::replace(&mut world.sound.was_underground, is_underground) && !is_underground {
        world.sound.city.ride_metro(None);
    }
    let Some(heard) = heard else { return };
    let city = &mut world.sound.city;
    city.place(&heard.place.space);
    city.surround(&heard.place, heard.dt);
    city.drive(&heard.traffic, heard.dt);
    if heard.ambience.is_some_and(|ambience| city.update(ambience)) {
        city.cannon(js::hypot(&[world.player.x - BASTION[0], world.player.y - BASTION[1]]));
        world.screen.say("Полуденный выстрел с Нарышкина бастиона", world.moment.now);
    }
}
