//! Мир глазами сети: где игрок, его машина, погода и улица под пулями.

use super::{Session, own_random};
use crate::parts::commons::Commons;
use crate::parts::field::{Field, fork};
use crate::world::World;
use play::health::PlayerBody;
use play::net::cabin::OwnCar;
use play::net::pilot::{CarPlace, Glider, PlayerView};
use play::net::protocol::Weapon;
use play::net::report::ReportedOfficer;
use play::net::session::NetScene;
use std::cell::RefCell;

/// Где игрок в мире, каким его расскажут остальным.
pub fn view_of(world: &World) -> PlayerView {
    let World { player, car, .. } = world;
    let (body, car) = (player.as_body(), &car.vehicle.state);
    let glider = player.body.glide.flight().map(|flight| Glider {
        is_open: flight.is_open,
        canopy: flight.canopy,
        bank: flight.bank,
        sink: flight.sink,
        speed: flight.speed,
    });
    PlayerView {
        mode: body.mode,
        stance: body.stance,
        x: body.x,
        y: body.y,
        eye_height: body.eye_height,
        yaw: body.yaw,
        pitch: body.pitch,
        is_jet: body.is_jet,
        car: CarPlace { x: car.x, y: car.y, height: car.ground, yaw: car.heading },
        glider,
    }
}

/// Что в руках. Пусто, если сейчас из него не выстрелить.
fn held(world: &mut World) -> Weapon {
    let name = crate::parts::weapon::with_gun(world, |gun, moment| gun.name().filter(|_| gun.is_armed(moment.player)));
    Weapon::from(name.flatten())
}

fn own_force(world: &mut World) -> Vec<ReportedOfficer> {
    let mut random = own_random(world);
    Field::new(world).with_police(&mut random, |police, beat| police.report(beat.world)).unwrap_or_default()
}

/// Даёт правилам тело игрока и его машину.
pub fn with_own_car<T>(world: &mut World, work: impl FnOnce(&mut PlayerBody, &mut dyn OwnCar) -> T) -> T {
    let mut body = world.player.as_body();
    let answer = {
        let field = RefCell::new(Field::new(world));
        work(&mut body, &mut Commons(&field))
    };
    world.player.take(&body);
    answer
}

/// Даёт сети весь город на один шаг. Сама она на это время вынута из мира.
pub fn within<T>(world: &mut World, session: &mut Session, work: impl FnOnce(&mut Session, &mut NetScene<'_>) -> T) -> T {
    let (view, weapon, force) = (view_of(world), held(world), own_force(world));
    let mut random = fork(&mut world.random);
    let mut player = world.player.as_body();
    let (health, stars, now) = (world.player.health.life.value, world.police.level() as u8, world.moment.now);
    let answer = {
        let field = RefCell::new(Field::new(world));
        let commons = Commons(&field);
        let (mut car, mut town, mut city) = (commons, commons, commons);
        let mut scene = NetScene {
            player: &mut player,
            view,
            weapon,
            health,
            stars,
            car: &mut car,
            yard: &commons,
            town: &mut town,
            city: &mut city,
            random: &mut random,
            force: &force,
            own_officer: &|person| commons.own_officer(person),
            now,
        };
        work(session, &mut scene)
    };
    world.player.take(&player);
    answer
}
