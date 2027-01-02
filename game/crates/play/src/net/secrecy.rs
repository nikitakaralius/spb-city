use indexmap::IndexMap;
use shared::js::hypot;

use super::peers::{Mark, Peers};
use super::protocol::{Mode, Phase, PlayerId, ServerMessage};

const LOUD: f64 = 2000.0;
const HEARD: f64 = 150.0;

/// Что игроку можно знать о чужих. В городе всех видно на карте и по никам,
/// а в бою место выдаёт только недавний выстрел рядом. Кто выбыл, видит всех.
#[derive(Clone, Debug)]
pub struct Secrecy {
    is_battle: bool,
    shots: IndexMap<PlayerId, f64>,
    phase: Option<Phase>,
    is_watching: bool,
}

impl Secrecy {
    pub fn new(is_battle: bool) -> Self {
        Self { is_battle, shots: IndexMap::new(), phase: None, is_watching: false }
    }

    /// `own`: номер самого игрока.
    pub fn receive(&mut self, message: &ServerMessage, own: Option<PlayerId>) {
        match message {
            ServerMessage::Welcome(_) => {
                (self.phase, self.is_watching) = (None, false);
                self.shots.clear();
            }
            ServerMessage::Round(round) => self.phase = Some(round.phase),
            ServerMessage::Placed(placed) if Some(placed.id) == own => self.is_watching = true,
            _ => {}
        }
    }

    /// Игрок выстрелил во время `now`.
    pub fn heard(&mut self, id: PlayerId, now: f64) {
        self.shots.insert(id, now);
    }

    /// Видны ли ники.
    pub fn is_open(&self) -> bool {
        !self.is_battle || self.is_watching || !matches!(self.phase, Some(Phase::Flight | Phase::Fight))
    }

    /// Кого поставить на миникарту.
    pub fn marks(&self, peers: &Peers, [x, y]: [f64; 2], now: f64) -> Vec<Mark> {
        if self.is_open() {
            return peers.marks().into_iter().filter(|mark| mark.mode != Some(Mode::Plane)).collect();
        }
        let loud = |(&id, &at): (&PlayerId, &f64)| {
            let place = peers.place(id).filter(|_| now - at <= LOUD)?;
            let is_near = hypot(&[place.x - x, place.y - y]) <= HEARD;
            is_near.then_some(Mark { id, x: place.x, y: place.y, mode: None, yaw: None, height: None, is_loud: true })
        };
        self.shots.iter().filter_map(loud).collect()
    }
}
