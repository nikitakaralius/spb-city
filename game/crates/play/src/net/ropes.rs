use indexmap::IndexMap;
use shared::js::{cos, sin};
use shared::math::Vec3;

use super::peers::Peer;
use super::protocol::{Mode, PlayerId, Rope, ServerMessage};

/// Дольше трос не держит. Весть о том, что его отпустили, может и не дойти.
const LONGEST: f64 = 3000.0;
const HAND_SIDE: f64 = 0.28;
const HAND_HEIGHT: f64 = 1.25;

/// Тросы крюков других игроков.
#[derive(Clone, Debug, Default)]
pub struct Ropes {
    held: IndexMap<PlayerId, (Rope, f64)>,
}

impl Ropes {
    pub fn receive(&mut self, message: &ServerMessage, now: f64) {
        match message {
            ServerMessage::Roped(roped) if roped.rope.held => {
                self.held.insert(roped.id, (roped.rope.clone(), now + LONGEST));
            }
            ServerMessage::Roped(roped) => {
                self.held.shift_remove(&roped.id);
            }
            ServerMessage::Left(left) => {
                self.held.shift_remove(&left.id);
            }
            _ => {}
        }
    }

    pub fn clear(&mut self) {
        self.held.clear();
    }

    /// Концы тросов в осях сцены: рука и то, за что зацепились.
    pub fn lines(&self, peers: &[Peer], now: f64) -> Vec<[Vec3; 2]> {
        let line = |peer: &Peer| {
            let (rope, until) = self.held.get(&peer.id)?;
            if *until < now || peer.place.mode != Mode::Walk || !peer.is_alive() {
                return None;
            }
            let place = &peer.place;
            let (right, ahead) = (place.x + cos(place.yaw) * HAND_SIDE, place.y - sin(place.yaw) * HAND_SIDE);
            let hand = Vec3::new(right, place.height + HAND_HEIGHT, -ahead);
            Some([hand, Vec3::new(rope.x.into(), rope.height.into(), -f64::from(rope.y))])
        };
        peers.iter().filter_map(line).collect()
    }
}
