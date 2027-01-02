use play::net::Movement;
use play::net::body::{Body, Held, Lowness, Stand, body_pose, death_pose};
use play::net::clock::Clock;
use play::net::gait::Walking;
use play::net::peers::{Peers, Rival};
use play::net::protocol::{Mode, Stance, Weapon};
use play::net::track::{Push, Track};
use shared::digest::Digest;
use shared::people::{Grip, Pose};

use crate::support::{Wanderer, matches_reference, put_movement};

#[test]
fn track_random_ways_matches_old_game() {
    matches_reference("tracks", &["walk", "car", "jet", "air", "all"], |name, digest, dice| {
        let (modes, behind): (&[Mode], f64) = match name {
            "walk" => (&[Mode::Walk], 120.0),
            "car" => (&[Mode::Car], 120.0),
            "jet" => (&[Mode::Jet], 120.0),
            "air" => (&[Mode::Glide, Mode::Fall], 120.0),
            _ => (&[Mode::Walk, Mode::Car, Mode::Glide], 220.0),
        };
        let mut wanderer = Wanderer::new(modes);
        let mut track = Track::behind(wanderer.go(dice), behind);
        let mut now = 1000.0;
        for _ in 0..400 {
            if dice.below(3) == 0 {
                track.push(wanderer.go(dice));
            }
            if dice.below(20) == 0 {
                track.nudge(Push { x: dice.between(-6.0, 6.0), y: dice.between(-6.0, 6.0), spin: dice.between(-2.0, 2.0) });
            }
            let dt = dice.between(0.0, 0.04);
            now += dt * 1000.0;
            put_movement(digest, &track.show(now, dt));
        }
    });
}

#[test]
fn clock_random_answers_matches_old_game() {
    matches_reference("clocks", &["clock"], |_, digest, dice| {
        let mut local = 5.0;
        let mut clock = Clock::default();
        clock.start(90000.0, local);
        for _ in 0..60 {
            let stamp = local;
            local += dice.between(5.0, 200.0);
            clock.learn(stamp, 90000.0 + local - dice.between(0.0, 90.0), local);
            digest.numbers(&[clock.now(local), clock.trip().unwrap()]);
        }
    });
}

fn put_grip(digest: &mut Digest, grip: Option<Grip>) {
    match grip {
        Some(grip) => {
            for part in [grip.hand_point, grip.finger_direction, grip.palm_normal, grip.elbow_direction.unwrap()] {
                digest.numbers(&part);
            }
        }
        None => (0..4).for_each(|_| {
            digest.numbers::<f64>(&[]);
        }),
    }
}

fn put_pose(digest: &mut Digest, pose: &Pose) {
    let one = |value: Option<f64>| value.into_iter().collect::<Vec<f64>>();
    let three = |value: Option<[f64; 3]>| value.into_iter().flatten().collect::<Vec<f64>>();
    let two = |value: Option<[f64; 2]>| value.into_iter().flatten().collect::<Vec<f64>>();
    let parts = [
        one(pose.tilt),
        one(pose.roll),
        one(pose.dy),
        three(pose.torso),
        three(pose.head),
        three(pose.left_arm),
        three(pose.right_arm),
        one(pose.left_elbow),
        one(pose.right_elbow),
        two(pose.left_leg),
        two(pose.right_leg),
        one(pose.left_knee),
        one(pose.right_knee),
        one(pose.left_foot),
        one(pose.right_foot),
        one(pose.pelvis_yaw),
        one(pose.pelvis_roll),
        one(pose.pelvis_shift),
    ];
    for part in parts {
        digest.numbers(&part);
    }
    put_grip(digest, pose.left_grip);
    put_grip(digest, pose.right_grip);
}

fn put_held(digest: &mut Digest, held: Option<Held>) {
    let numbers: Vec<f64> = held.into_iter().flat_map(|Held { at: [x, y, z], turn, lift }| [x, y, z, turn, lift]).collect();
    digest.numbers(&numbers);
}

fn put_body(digest: &mut Digest, body: &Body) {
    digest.numbers(&[
        body.vx,
        body.vy,
        body.pace,
        body.phase,
        body.cadence,
        body.going,
        body.running,
        body.turn,
        f64::from(u8::from(body.backing)),
        body.shuffling,
        body.lean_ahead,
        body.lean_aside,
        body.air,
        body.dip,
        body.dipping,
        body.sinking,
        body.ready,
        body.calm,
        body.hurt,
        body.health,
        body.time,
        body.yaw,
        body.falls,
    ]);
}

#[test]
fn walk_random_steps_matches_old_game() {
    matches_reference("walks", &["calm", "run", "hop", "strafe"], |name, digest, dice| {
        let mut peer = Walking::new(100, Some(Body::new(0.3)));
        let (mut x, mut y, mut height, mut yaw, mut vx, mut vy, mut sink) = (0.0, 0.0, 0.0, 0.3, 0.0, 0.0, 0.0);
        let mut stance = Stance::Stand;
        let fastest = match name {
            "calm" => 1.5,
            "run" => 9.0,
            _ => 5.0,
        };
        for i in 0..500 {
            let dt = if dice.below(50) > 0 { dice.between(0.004, 0.05) } else { 0.0 };
            if dice.below(15) == 0 {
                (vx, vy) = (dice.between(-fastest, fastest), dice.between(-fastest, fastest));
            }
            if dice.below(25) == 0 {
                stance = Stance::ALL[dice.below(4) as usize];
            }
            if name == "hop" && dice.below(20) == 0 {
                sink = if height > 0.5 { 6.0 } else { -4.0 };
            }
            if height <= 0.0 && sink > 0.0 {
                sink = 0.0;
            }
            yaw += dice.between(-0.2, 0.2);
            (x, y, height) = (x + vx * dt, y + vy * dt, shared::js::max(0.0, height - sink * dt));
            if dice.below(30) == 0 {
                peer.kick = 1.0;
            }
            if dice.below(80) == 0 {
                peer.health = peer.health.saturating_sub(20);
            }
            let weapon = Weapon::ALL[dice.below(Weapon::ALL.len() as u32) as usize];
            let mode = if dice.below(30) > 0 { Mode::Walk } else { Mode::Fall };
            peer.step(Movement { at: f64::from(i), mode, stance, weapon, x, y, height, yaw, vx, vy, ..Movement::STILL }, dt);
            let Walking { phase, dead, pace, prone, sink: down, crouched, sliding, lowered, kick, .. } = peer;
            digest.numbers(&[phase, dead, pace, prone, down, crouched, sliding, lowered, kick]);
            let body = peer.body.unwrap();
            put_body(digest, &body);
            let low = Lowness { crouched, sliding, riding: stance == Stance::Ride };
            let (pose, held) = body_pose(&body, Stand { weapon: weapon.name(), pitch: dice.between(-60.0, 60.0), kick, low });
            put_pose(digest, &pose);
            put_held(digest, held);
        }
    });
}

#[test]
fn death_pose_any_age_matches_old_game() {
    matches_reference("deaths", &["death"], |_, digest, dice| {
        for id in 0..200 {
            let age = dice.between(0.0, 1.5);
            put_pose(digest, &death_pose(age, id, if dice.below(2) > 0 { 1.0 } else { -1.0 }));
        }
    });
}

#[test]
fn peers_from_messages_to_frames_match_old_game() {
    use play::net::protocol::{Motion, Neighbor, Person, ServerMessage, Snapshot};
    matches_reference("neighbors", &["peers"], |_, digest, dice| {
        let mut peers = Peers::default();
        let mut people = [1, 2, 3, 4].map(|id| (id, Wanderer::new(if id == 3 { &[Mode::Car][..] } else { &[Mode::Walk, Mode::Fall][..] })));
        peers.receive(&crate::support::welcome(9, vec![crate::support::person(1, "Аня"), crate::support::person(9, "я")]));
        peers.receive(&ServerMessage::Joined(Person { id: 2, name: "Боря".to_owned(), bot: false, kills: 0 }));
        let mut now = 1000.0;
        for i in 0..200 {
            if dice.below(3) == 0 {
                let near = people.iter_mut().filter(|(id, _)| *id != 4 || i % 50 < 30);
                let neighbors = near.map(|(id, wanderer)| {
                    let health = if dice.below(20) > 0 { 80 } else { 0 };
                    let stars = dice.below(3) as u8;
                    Neighbor { id: *id, health, stars, motion: Motion::from(&wanderer.go(dice)) }
                });
                let neighbors = neighbors.collect();
                let sent = ServerMessage::Snapshot(Snapshot { time: now, neighbors }).encode();
                peers.receive(&ServerMessage::decode(&sent).unwrap());
            }
            if dice.below(15) == 0 {
                peers.recoil(1);
            }
            if dice.below(15) == 0 {
                peers.nudge(3, Push { x: 2.0, y: -3.0, spin: 0.4 });
            }
            let dt = dice.between(0.0, 0.05);
            now += dt * 1000.0;
            for peer in peers.step(now, dt) {
                let Walking { health, dead, pace, phase, kick, lowered, .. } = peer.walking;
                put_movement(digest, &peer.place);
                digest.text(&peer.name);
                digest.numbers(&[f64::from(peer.id), f64::from(health), dead, pace, phase, kick, lowered]);
            }
            for Rival { id, x, y, eyes, yaw, vx, vy, speed, .. } in peers.wanted() {
                digest.numbers(&[f64::from(id), x, y, eyes, yaw, vx, vy, speed]);
            }
        }
    });
}
