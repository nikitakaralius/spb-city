//! Весь бой видит игру через `Arena`: здесь её собирают на один вызов и тут же исполняют, о чём бой попросил.

use super::orders::obey;
use crate::parts::battle::Lessons;
use crate::parts::car;
use crate::parts::commons::Commons;
use crate::parts::field::Field;
use crate::parts::net::view_of;
use crate::parts::player::act;
use crate::world::World;
use play::battle::story::Gliding;
use play::battle::{Arena, Battle, BattleTown, Order};
use play::health::Health;
use play::health::feet::Feet;
use play::net::pilot::PilotWatch;
use std::cell::RefCell;
use world::player::{Glide, Input};

/// Город глазами боя.
pub fn in_town<T>(world: &mut World, work: impl FnOnce(&dyn BattleTown) -> T) -> T {
    let field = RefCell::new(Field::new(world));
    work(&Commons(&field))
}

/// Даёт бою всю игру, потом исполняет его просьбы. Пусто в городе.
pub fn within<T>(world: &mut World, work: impl FnOnce(&mut Battle, &mut Arena<'_>, &mut Vec<Order>) -> T) -> Option<T> {
    let mut fight = world.battle.fight.take()?;
    let Some(mut gun) = world.weapon.lend() else {
        world.battle.fight = Some(fight);
        return None;
    };
    let view = view_of(world);
    let can_open_glider = act(world, 0., Input::default(), |body, moment| Glide::can_open(&body.player, moment.around));
    let can_board_car = car::can_board(world);
    let glider = world.player.body.glide.flight().map(|flight| Gliding { above: flight.above, is_open: flight.is_open });
    let (player, scene, time) = (world.player.as_body(), world.player.scene(), world.moment.now);
    let Lessons { knows_jump, knows_scooter } = world.battle.lessons;
    let is_touch = world.platform.is_mobile;
    let mut health = std::mem::replace(&mut world.player.health, Health::new(true));
    let mut feet = std::mem::replace(&mut world.player.feet, Feet::new(true));
    let session = world.net.session.take();
    let pilot = session.as_ref().and_then(|session| session.pilot()).copied();
    let pilot = pilot.unwrap_or_else(|| PilotWatch::default().step(&view, None, 0.));
    let marks = session.as_ref().map_or_else(Vec::new, |session| session.peers.marks());
    let names = |id| session.as_ref().map_or_else(String::new, |session| session.peers.name(id).to_owned());
    let mut orders = vec![];
    let answer = {
        let field = RefCell::new(Field::new(world));
        let commons = Commons(&field);
        let mut fleet = commons;
        let mut arena = Arena {
            town: &commons,
            fleet: &mut fleet,
            gun: &mut gun,
            health: &mut health,
            feet: &mut feet,
            player: &player,
            scene: &scene,
            view: &view,
            pilot: &pilot,
            peers: session.as_ref().map_or(&[], |session| session.around()),
            marks: &marks,
            names: &names,
            glider,
            can_open_glider,
            can_board_car,
            is_touch,
            knows_jump,
            knows_scooter,
            is_ready: session.as_ref().is_some_and(|session| session.is_ready()),
            now: session.as_ref().map_or(time, |session| session.time(time)),
            time,
        };
        work(&mut fight, &mut arena, &mut orders)
    };
    world.net.session = session;
    (world.player.health, world.player.feet) = (health, feet);
    world.weapon.give_back(gun);
    world.battle.fight = Some(fight);
    for order in orders {
        obey(world, order);
    }
    Some(answer)
}
