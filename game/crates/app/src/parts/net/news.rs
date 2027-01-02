//! Новости в обе стороны: что игрок сделал и что случилось у других.

use super::Session;
use crate::parts::car::seats;
use crate::parts::field::{Field, fork};
use crate::parts::player::News;
use crate::parts::weapon::{Plea, with_gun};
use crate::world::World;
use play::battle::loot::lift;
use play::health::HealthEvent;
use play::health::feet::FeetEvent;
use play::net::fight::FightEvent;
use play::net::session::NetEvent;
use play::net::slides::Scrape;
use play::net::troupe::Actor;
use play::police::wanted::Crime;
use play::shots::Spill;
use shared::js::{cos, sin};

/// Рассказывает серверу о просьбах оружия, ранах и крюке.
pub fn tell(world: &mut World, session: &mut Session) {
    for plea in std::mem::take(&mut world.weapon.pleas) {
        match plea {
            Plea::Crate(cell) => {
                session.take_crate(cell);
            }
            Plea::Things { number, pack, left } => {
                session.send(&lift(number, &pack, left));
            }
        }
    }
    for news in &world.player.news {
        match news {
            News::Health(HealthEvent::Hurt { left }) => session.harm(*left),
            News::Feet(FeetEvent::Hooked(anchor)) => session.rope(*anchor),
            _ => {}
        }
    }
}

/// Лужа под упавшим.
const PUDDLE: f64 = 1.1;

fn bleed(world: &mut World, Actor { x, y, height, yaw, .. }: Actor) {
    let World { people, random, moment, .. } = world;
    let spill =
        Spill { x: x - sin(yaw) * PUDDLE, y: height, z: cos(yaw).mul_add(PUDDLE, -y), size: PUDDLE, grow: 5., normal: None, delay: 0. };
    people.pools.add(spill, moment.seconds, random);
}

fn accuse(world: &mut World, crime: Crime) {
    let mut random = fork(&mut world.random);
    Field::new(world).with_police(&mut random, |police, beat| police.accuse(beat, crime));
}

fn take_fight(world: &mut World, event: FightEvent) {
    let now = world.moment.now;
    match event {
        // отправлено ещё внутри шага сети
        FightEvent::Send(_) => {}
        FightEvent::Tracers(tracers) => world.weapon.add_tracers(tracers),
        FightEvent::Kill(kill) => world.weapon.show_kill(&kill, now),
        FightEvent::Accuse(crime) => accuse(world, crime),
        FightEvent::Struck { left, cause, is_soft, from } => {
            world.player.change(|body, health, _| health.struck(body, left.into(), &cause, is_soft));
            if let Some(from) = from {
                world.police.arrow.struck(from);
            }
        }
        FightEvent::HitByPolice { from } => world.police.arrow.struck(from),
        FightEvent::OfficerWounded { number, damage, from } => {
            let mut random = fork(&mut world.random);
            let mut field = Field::new(world);
            field.with_police(&mut random, |police, beat| police.patrol.struck(beat, number, damage.into(), from));
        }
    }
}

pub fn take(world: &mut World, event: NetEvent) {
    match event {
        NetEvent::Message(message) => world.net.messages.push(message),
        NetEvent::OpenCrate { cell, wait, is_own } => {
            with_gun(world, |gun, moment| gun.open_crate(moment, cell, wait, is_own));
        }
        NetEvent::Fight(event) => take_fight(world, event),
        NetEvent::Say(words) => world.screen.say(words, world.moment.now),
        NetEvent::Shove { car, push } => seats::shoved(world, car, push),
        NetEvent::Scrape(Scrape { loudness, pan }) => world.sound.play_slide(loudness, pan),
        NetEvent::Bleed(actor) => bleed(world, actor),
        NetEvent::Siren(siren) => world.police.siren = Some(siren),
    }
}
