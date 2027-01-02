use std::sync::LazyLock;

use play::net::Movement;
use play::net::protocol::{Mode, Motion, Neighbor, Person, ServerMessage, Snapshot, Stance, Weapon, Welcome};
use serde_json::Value;
use shared::digest::{Dice, Digest};

static REFERENCE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("reference.json")).expect("эталон читается"));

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

pub fn put_movement(digest: &mut Digest, one: &Movement) {
    let kinds = [f64::from(one.mode as u8), f64::from(one.stance as u8), f64::from(one.weapon as u8)];
    let rest = [one.x, one.y, one.height, one.yaw, one.pitch, one.vx, one.vy, one.spin];
    let all: Vec<f64> = [one.at].into_iter().chain(kinds).chain(rest).collect();
    digest.numbers(&all);
}

/// Игрок, который едет, идёт или летит, иногда меняет способ и иногда переносится. Тот же, что в `net-reference.ts`.
pub struct Wanderer {
    modes: Vec<Mode>,
    motion: Movement,
}

impl Wanderer {
    pub fn new(modes: &[Mode]) -> Self {
        Self {
            modes: modes.to_vec(),
            motion: Movement { at: 1000.0, mode: modes[0], x: 100.0, y: -50.0, height: 3.0, yaw: 0.5, ..Movement::STILL },
        }
    }

    pub fn go(&mut self, dice: &mut Dice) -> Movement {
        let before = self.motion;
        let pass = 30.0 + dice.unit() * 60.0;
        let seconds = pass / 1000.0;
        let jumps = if dice.below(25) == 0 { 40.0 } else { 1.0 };
        let vx = before.vx + dice.between(-3.0, 3.0);
        let vy = before.vy + dice.between(-3.0, 3.0);
        let mode = if dice.below(12) > 0 { before.mode } else { self.modes[dice.below(self.modes.len() as u32) as usize] };
        let stance = Stance::ALL[dice.below(4) as usize];
        let weapon = Weapon::ALL[dice.below(Weapon::ALL.len() as u32) as usize];
        let height = before.height + dice.between(-0.2, 0.2);
        let (yaw, pitch, spin) = (dice.between(-3.1, 3.1), dice.between(-1.0, 1.0), dice.between(-2.0, 2.0));
        let (x, y) = (before.x + vx * seconds * jumps, before.y + vy * seconds * jumps);
        self.motion = Movement { at: before.at + pass, mode, stance, weapon, x, y, height, yaw, pitch, vx, vy, spin };
        self.motion
    }
}

pub fn person(id: u16, name: &str) -> Person {
    Person { id, name: name.to_owned(), bot: false, kills: 0 }
}

pub fn welcome(id: u16, people: Vec<Person>) -> ServerMessage {
    ServerMessage::Welcome(Welcome { id, time: 0.0, tick: 50, back: false, people, city: Vec::new(), crates: Vec::new() })
}

pub fn snapshot(time: f64, neighbors: &[(u16, u8, u8, Movement)]) -> ServerMessage {
    let neighbor = |&(id, health, stars, motion): &(u16, u8, u8, Movement)| Neighbor { id, health, stars, motion: Motion::from(&motion) };
    ServerMessage::Snapshot(Snapshot { time, neighbors: neighbors.iter().map(neighbor).collect() })
}
