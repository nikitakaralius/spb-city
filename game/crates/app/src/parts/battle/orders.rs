//! О чём бой просит игру.

use super::{JUMP_LESSON, SCOOTER_LESSON, spot_of};
use crate::parts::player::act;
use crate::parts::weapon::with_gun;
use crate::world::{Request, World};
use play::battle::orders::{KeptPlace, Leap};
use play::battle::{Order, story::passage::invite_link};
use world::player::{Arrival, FlightStart, Input, Locomotion, Place};
use world::town::KeptPlace as Kept;

fn move_body(world: &mut World, work: impl FnOnce(&mut Locomotion, &mut world::player::Moment<'_>)) {
    act(world, 0., Input::default(), work);
}

pub fn obey(world: &mut World, order: Order) {
    let now = world.moment.now;
    match order {
        Order::Send(message) => {
            if let Some(session) = &mut world.net.session {
                session.send(&message);
            }
        }
        Order::Say(words) => world.screen.say(words, now),
        Order::Refresh => {
            with_gun(world, |gun, moment| gun.reset(moment));
            world.player.health.life.reset();
        }
        Order::Gather { place, yaw } => {
            world.battle.is_gathering = true;
            world.player.body.jump_to(Arrival::Walk { at: place, yaw_degrees: yaw });
        }
        Order::Ride => {
            let spot = spot_of(world);
            move_body(world, |body, moment| body.start_ride(moment, spot.as_ref()));
        }
        Order::Leap(Leap { x, y, height, yaw }) => {
            world.input.release(&["Space"]);
            let start = FlightStart { is_open: false, ..FlightStart::new(Place { x, y, height }, yaw) };
            move_body(world, |body, moment| body.start_glide(moment, start));
        }
        Order::ToggleGlider => world.player.body.toggle_glider(),
        Order::OpenGlider => move_body(world, |body, moment| {
            body.open_glider(moment);
        }),
        Order::KeepPlaces(places) => {
            let keep = |KeptPlace { x, y, height }| Kept { x, y, height };
            world.town.around.streaming.kept = places.into_iter().map(keep).collect();
        }
        Order::Salute(seconds) => {
            world.outdoors.play_salute(seconds);
            world.screen.say("Салют над Невой", now);
        }
        Order::Again => {
            if let Some(session) = &mut world.net.session {
                session.again(now);
            }
        }
        Order::LockCursor => world.screen.capture(true),
        Order::FreeCursor => world.screen.free_cursor(),
        Order::Invite => world.platform.home.copy(&invite_link(&world.platform.home.address())),
        Order::CrossOver => world.ask(Request::CrossOver),
        // новую версию ждёт сам игрок: на экране кнопка «Обновить»
        Order::AwaitUpdate => {}
        Order::Reload => {
            if !world.platform.home.reload() {
                world.screen.say("Скачай новую версию игры", now);
            }
        }
        Order::LearnJump => {
            world.battle.lessons.knows_jump = true;
            world.platform.storage.set(JUMP_LESSON, "1");
        }
        Order::LearnScooter => {
            world.battle.lessons.knows_scooter = true;
            world.platform.storage.set(SCOOTER_LESSON, "1");
        }
        Order::FillCrates(list) => {
            with_gun(world, |gun, _| gun.crates.fill(list));
        }
        Order::Lifted { number, pack, is_own, left } => {
            with_gun(world, |gun, moment| gun.lift_things(moment, number, &pack, is_own, left));
        }
    }
}
