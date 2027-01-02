use std::collections::HashSet;

use shared::js::{atan2, hypot, pow, sin};
use shared::math::clamp;

use super::peers::Peer;
use super::protocol::{PlayerId, Stance};

const HEARD: f64 = 40.0;
const NEAR: f64 = 7.0;
const SIDE: f64 = 0.8;

/// Как слышно чужой подкат: громкость и сторона.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scrape {
    pub loudness: f64,
    pub pan: f64,
}

/// Чужие подкаты слышно рядом, один раз в начале каждого.
#[derive(Clone, Debug, Default)]
pub struct Slides {
    sliding: HashSet<PlayerId>,
}

impl Slides {
    /// Какие подкаты начались. Слушатель стоит в `[x, y]` и смотрит по `yaw`.
    pub fn step(&mut self, peers: &[Peer], [x, y]: [f64; 2], yaw: f64) -> Vec<Scrape> {
        let now: Vec<&Peer> = peers.iter().filter(|peer| peer.place.stance == Stance::Slide && peer.walking.dead == 0.0).collect();
        let sound = |peer: &&Peer| {
            let (dx, dy) = (peer.place.x - x, peer.place.y - y);
            let distance = hypot(&[dx, dy]);
            (distance <= HEARD)
                .then(|| Scrape { loudness: 1.0 / (1.0 + pow(distance / NEAR, 2.0)), pan: clamp(sin(atan2(dx, dy) - yaw), -SIDE, SIDE) })
        };
        let begun = now.iter().filter(|peer| !self.sliding.contains(&peer.id)).filter_map(sound).collect();
        self.sliding = now.iter().map(|peer| peer.id).collect();
        begun
    }
}
