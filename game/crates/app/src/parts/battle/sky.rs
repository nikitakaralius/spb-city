//! Небо города: парапланы всех, кто рядом, и истребитель.

use crate::parts::commons::Commons;
use crate::parts::field::{Field, fork};
use crate::parts::net::view_of;
use crate::parts::player::act;
use crate::screen::pages::Page;
use crate::world::World;
use play::battle::air::gliders::Flyer;
use play::battle::air::{Air, AirLayers};
use play::jet::{BurstLayer, Flight, Jet, JetEvent, JetLayers, Stick};
use play::net::peers::Peer;
use play::net::pilot::{Pilot, PilotWatch};
use play::net::protocol::PlayerId;
use render::camera::Camera;
use render::stage::Stage;
use shared::motion::PlayerMode;
use std::cell::RefCell;
use world::player::{FlightStart, Input, Place};

#[derive(Default)]
pub struct Sky {
    pub jet: Jet,
    air: Air,
    /// Следит за игроком, пока сети нет.
    alone: PilotWatch,
    pilot: Option<Pilot>,
    pub layers: AirLayers,
    jets: JetLayers,
    bursts: BurstLayer,
}

/// Открыто меню или карта, игрок погиб или выбыл.
fn is_covered(world: &World) -> bool {
    world.screen.page() != Page::Game || world.is_map_open
}

fn peers(world: &World) -> Vec<Peer> {
    world.net.session.as_ref().map_or_else(Vec::new, |session| session.around().to_vec())
}

/// Даёт истребителю город и исполняет, о чём он просит.
fn in_flight<T>(world: &mut World, work: impl FnOnce(&mut Jet, &mut Flight<'_>) -> (T, Vec<JetEvent>)) -> T {
    let mut jet = std::mem::take(&mut world.battle.sky.jet);
    let (mut body, mut random, peers) = (world.player.as_body(), fork(&mut world.random), peers(world));
    let riders: Vec<i32> = world.car.crew.rows.iter().map(|row| row.id).collect();
    let (is_dead, is_covered) = (!world.player.health.life.has_control(), is_covered(world));
    let (wants_fire, now) = (world.input.is_down("Space"), world.moment.now);
    let (answer, events) = {
        let field = RefCell::new(Field::new(world));
        let mut town = Commons(&field);
        let mut flight = Flight {
            town: &mut town,
            player: &mut body,
            random: &mut random,
            peers: &peers,
            is_seated: &|id: PlayerId| riders.contains(&id.into()),
            is_dead,
            is_covered,
            wants_fire,
            now,
        };
        work(&mut jet, &mut flight)
    };
    world.battle.sky.jet = jet;
    world.player.take(&body);
    for event in events {
        obey(world, event);
    }
    answer
}

fn obey(world: &mut World, event: JetEvent) {
    match event {
        JetEvent::Mode(mode) => {
            let (height, pitch) = (world.player.eye_height, world.player.pitch);
            act(world, 0., Input::default(), |body, moment| body.set_mode(moment, mode));
            if mode == PlayerMode::Fly {
                let player = &mut world.player;
                (player.eye_height, player.camera_height, player.pitch) = (height, height, pitch);
            }
        }
        JetEvent::Eject { x, y, height, yaw, speed } => {
            let start = FlightStart { speed, ..FlightStart::new(Place { x, y, height }, yaw) };
            act(world, 0., Input::default(), |body, moment| body.start_glide(moment, start));
        }
        JetEvent::Say(words) => world.screen.say(words, world.moment.now),
        JetEvent::Crash { damage, cause } => {
            world.player.change(|body, health, scene| health.hurt(body, scene, damage, cause));
        }
        JetEvent::Blast { rays, is_quiet } => {
            if let Some(session) = &mut world.net.session {
                session.blast(rays, is_quiet);
            }
        }
    }
}

/// Z сажает в самолёт или катапультирует, I меняет вид.
pub fn press(world: &mut World, code: &str) -> bool {
    if world.input.is_any_down(&["ControlLeft", "ControlRight", "AltLeft", "AltRight", "MetaLeft", "MetaRight"]) {
        return false;
    }
    match code {
        "KeyZ" => in_flight(world, |jet, flight| (true, jet.press(flight, true))),
        "KeyI" => {
            let (body, is_blocked) = (world.player.as_body(), is_covered(world) || !world.player.health.life.has_control());
            world.battle.sky.jet.press_view(&body, is_blocked)
        }
        _ => false,
    }
}

/// Гашетка. true: нажатие потрачено.
pub fn hold(world: &mut World, is_held: bool) -> bool {
    let (body, is_blocked) = (world.player.as_body(), is_covered(world) || !world.player.health.life.has_control());
    world.battle.sky.jet.hold(is_held, &body, is_blocked);
    is_held && world.player.is_jet
}

pub fn fly(world: &mut World, dt: f64) {
    if !world.player.is_jet {
        return;
    }
    let held = crate::parts::player::held(&world.input);
    let stick = Stick { throttle: held.forward, turn: held.side, is_boosted: held.is_fast };
    let is_flown = in_flight(world, |jet, flight| {
        let events = jet.fly(flight, stick, dt);
        (events.is_some(), events.unwrap_or_default())
    });
    world.player.is_moved |= is_flown;
}

pub fn adjust_camera(world: &World, camera: &mut Camera) {
    let shift = world.battle.sky.jet.camera(&world.player.as_body(), world.moment.now);
    if shift != shared::math::Mat4::IDENTITY {
        camera.move_by(shift);
    }
}

/// Шаг неба: ветер под куполом, гул истребителей, их приборы.
pub fn step(world: &mut World, dt: f64) {
    let messages = std::mem::take(&mut world.net.messages);
    for message in &messages {
        let shooter = world.net.session.as_ref().and_then(|session| {
            let play::net::protocol::ServerMessage::Fired(fired) = message else { return None };
            session.peers.place(fired.id).copied()
        });
        in_flight(world, |jet, flight| {
            jet.receive(message, shooter.as_ref(), flight);
            ((), vec![])
        });
    }
    let roar = in_flight(world, |jet, flight| jet.step(flight, dt));
    let (view, peers) = (view_of(world), peers(world));
    let World { battle, net, sound, screen, player, moment, .. } = world;
    let sky = &mut battle.sky;
    let pilot = net.session.as_ref().and_then(|session| session.pilot()).copied();
    let pilot = pilot.unwrap_or_else(|| sky.alone.step(&view, None, dt));
    let flyers: Vec<Flyer> = std::iter::once((&pilot).into()).chain(peers.iter().map(Flyer::from)).collect();
    let air = sky.air.step(&view, None, &flyers, dt);
    sky.pilot = Some(pilot);
    (sound.hum.plane, sound.hum.wind, sound.hum.jet) = (None, air.wind, roar.engine);
    (sound.hum.own_scooter, sound.hum.other_scooter) = (None, None);
    let is_blocked = screen.page() != Page::Game || !player.health.life.has_control();
    screen.shown.jet = sky.jet.panel(&player.as_body(), screen.camera(), is_blocked, moment.now);
}

pub fn show(world: &mut World, stage: &mut Stage) {
    let (body, peers, now) = (world.player.as_body(), peers(world), world.moment.now);
    let view = view_of(world);
    let World { battle, net, .. } = world;
    let sky = &mut battle.sky;
    let poses = if battle.fight.is_some() { vec![] } else { sky.jet.poses(&body, &peers) };
    sky.jets.show(&mut stage.scene, &poses);
    let instances = sky.jet.bursts().instances(now);
    sky.bursts.show(&mut stage.scene, &instances);
    if battle.fight.is_some() {
        return;
    }
    let pilot = net.session.as_ref().and_then(|session| session.pilot()).copied();
    let mut pilot = pilot.or(sky.pilot);
    if let Some(pilot) = pilot.as_mut().filter(|pilot| pilot.place.mode.is_in_air()) {
        pilot.catch_up(&view);
    }
    let wings = pilot.map_or_else(Vec::new, |pilot| sky.air.wings(&Flyer::from(&pilot)));
    sky.layers.show_canopies(&mut stage.scene, &wings, net.session.is_none());
}
