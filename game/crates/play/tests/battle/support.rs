use std::sync::LazyLock;

use play::net::Movement;
use play::net::gait::Walking;
use play::net::peers::{Mark, Peer};
use play::net::protocol::{Circle, Flight, Mode, Phase, Placed, PlayerId, Round, ServerMessage, Welcome, Zone};
use serde_json::Value;
use shared::digest::{Dice, Digest};

pub static REFERENCE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("reference.json")).expect("эталон читается"));

/// Сверяет отпечатки группы со старой игрой.
pub fn matches_reference(group: &str, names: &[&str], take: impl Fn(&str, &mut Digest, &mut Dice)) {
    let expected = REFERENCE[group].as_object().expect("такая группа записана");
    assert_eq!(names.len(), expected.len(), "{group}: проверено не всё");
    let differs = |(seed, name): (usize, &&str)| {
        let mut digest = Digest::new();
        take(name, &mut digest, &mut Dice::new(seed as u32 + 1));
        (expected[*name] != digest.hex()).then(|| (*name).to_owned())
    };
    let wrong: Vec<String> = names.iter().enumerate().filter_map(differs).collect();
    assert!(wrong.is_empty(), "{group}: не сошлись {wrong:?}");
}

pub const OWN: PlayerId = 5;
pub const RIVAL: PlayerId = 7;

pub fn welcome(id: PlayerId, back: bool) -> ServerMessage {
    ServerMessage::Welcome(Welcome { id, time: 0.0, tick: 50, back, people: Vec::new(), city: Vec::new(), crates: Vec::new() })
}

pub fn placed(id: PlayerId, place: u8, kills: u8) -> ServerMessage {
    ServerMessage::Placed(Placed { id, place, kills })
}

pub const fn ring(x: f32, y: f32, radius: f32) -> Circle {
    Circle { x, y, radius }
}

/// Бой на этом этапе: самолёт вылетает во время 0, круг начнёт сжиматься нескоро.
pub fn round_at(phase: Phase) -> Round {
    Round {
        phase,
        until: 40_000.0,
        place: "Сенная".to_owned(),
        camp: ring(100.0, 200.0, 20.0),
        flight: Flight { x: 0.0, y: 0.0, height: 300.0, vx: 50.0, vy: 0.0, since: 0.0, until: 10_000.0 },
        zone: Zone { stage: 1, from: ring(0.0, 0.0, 600.0), to: ring(0.0, 0.0, 300.0), since: 9e4, until: 2e5, harm: 1 },
        fighters: 20,
        left: 20,
        waiting: 2,
    }
}

pub const fn mark(id: PlayerId, x: f64, mode: Mode) -> Mark {
    Mark { id, x, y: 0.0, mode: Some(mode), yaw: None, height: None, is_loud: false }
}

pub fn peer(id: PlayerId, health: u8, place: Movement) -> Peer {
    Peer { id, name: format!("Игрок {id}"), place, walking: Walking::new(health, None) }
}
