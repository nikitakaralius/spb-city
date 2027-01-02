use indexmap::IndexMap;
use shared::js::hypot;

use super::Movement;
use super::body::Body;
use super::gait::Walking;
use super::protocol::{Dot, Mode, Neighbor, PlayerId, ServerMessage};
use super::track::{Push, Track};

#[derive(Clone, Debug)]
struct NearPeer {
    track: Track,
    walking: Walking,
    /// Звёзды розыска.
    stars: u8,
}

/// Другой игрок в этом кадре.
#[derive(Clone, Debug)]
pub struct Peer {
    pub id: PlayerId,
    pub name: String,
    pub place: Movement,
    pub walking: Walking,
}

impl Peer {
    pub fn is_alive(&self) -> bool {
        self.walking.health > 0
    }
}

/// Живой игрок в розыске рядом.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rival {
    pub id: PlayerId,
    pub x: f64,
    pub y: f64,
    /// Высота его глаз.
    pub eyes: f64,
    pub mode: Mode,
    pub yaw: f64,
    pub vx: f64,
    pub vy: f64,
    pub speed: f64,
}

/// Игрок на карте.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub id: PlayerId,
    pub x: f64,
    pub y: f64,
    pub mode: Option<Mode>,
    /// Известно только у тех, кто рядом.
    pub yaw: Option<f64>,
    pub height: Option<f64>,
    /// Выдал себя выстрелом.
    pub is_loud: bool,
}

fn eyes_of(mode: Mode) -> Option<f64> {
    match mode {
        Mode::Walk => Some(1.72),
        Mode::Car => Some(1.35),
        _ => None,
    }
}

/// Другие игроки: кто в игре, кто рядом и где его рисовать.
#[derive(Clone, Debug, Default)]
pub struct Peers {
    names: IndexMap<PlayerId, String>,
    near: IndexMap<PlayerId, NearPeer>,
    own: Option<PlayerId>,
    dots: Vec<Dot>,
}

impl Peers {
    /// Сколько в игре других.
    pub fn online(&self) -> usize {
        self.names.len()
    }

    /// Номер самого игрока, когда сервер его назвал.
    pub fn own(&self) -> Option<PlayerId> {
        self.own
    }

    pub fn name(&self, id: PlayerId) -> &str {
        self.names.get(&id).map_or("", String::as_str)
    }

    pub fn clear(&mut self) {
        self.names.clear();
        self.near.clear();
        self.dots.clear();
    }

    /// Где игрока видно сейчас. Ничего, если он далеко.
    pub fn place(&self, id: PlayerId) -> Option<&Movement> {
        self.near.get(&id)?.walking.shown.as_ref()
    }

    /// Живые игроки в розыске рядом, пешком или за рулём: за ними гонится любая полиция.
    pub fn wanted(&self) -> Vec<Rival> {
        let rival = |(&id, NearPeer { walking, stars, .. }): (&PlayerId, &NearPeer)| {
            let Movement { x, y, height, yaw, mode, vx, vy, .. } = walking.shown.filter(|_| *stars > 0 && walking.health > 0)?;
            let eyes = height + eyes_of(mode)? - walking.lowered;
            Some(Rival { id, x, y, eyes, mode, yaw, vx, vy, speed: hypot(&[vx, vy]) })
        };
        self.near.iter().filter_map(rival).collect()
    }

    pub fn nudge(&mut self, id: PlayerId, push: Push) {
        if let Some(peer) = self.near.get_mut(&id) {
            peer.track.nudge(push);
        }
    }

    /// Игрок выстрелил: оружие в его руках дёрнулось.
    pub fn recoil(&mut self, id: PlayerId) {
        if let Some(peer) = self.near.get_mut(&id) {
            peer.walking.kick = 1.0;
        }
    }

    fn see(&mut self, neighbors: &[Neighbor]) {
        self.near.retain(|id, _| neighbors.iter().any(|neighbor| neighbor.id == *id));
        for &Neighbor { id, health, stars, ref motion } in neighbors {
            let motion = Movement::from(motion);
            match self.near.get_mut(&id) {
                Some(peer) => {
                    peer.track.push(motion);
                    peer.walking.health = health;
                    peer.stars = stars;
                }
                None => {
                    let walking = Walking::new(health, Some(Body::new(motion.yaw)));
                    self.near.insert(id, NearPeer { track: Track::new(motion), walking, stars });
                }
            }
        }
    }

    /// Возвращает короткую новость для игрока, если она есть.
    pub fn receive(&mut self, message: &ServerMessage) -> Option<String> {
        match message {
            ServerMessage::Welcome(welcome) => {
                self.clear();
                self.own = Some(welcome.id);
                let others = welcome.people.iter().filter(|person| person.id != welcome.id);
                self.names.extend(others.map(|person| (person.id, person.name.clone())));
            }
            ServerMessage::Joined(person) => {
                self.names.insert(person.id, person.name.clone());
                return (!person.bot).then(|| format!("{} в игре", person.name));
            }
            ServerMessage::Left(left) => {
                self.near.shift_remove(&left.id);
                self.dots.retain(|dot| dot.id != left.id);
                return self.names.shift_remove(&left.id).filter(|name| !name.is_empty()).map(|name| format!("{name} уходит"));
            }
            ServerMessage::Snapshot(snapshot) => self.see(&snapshot.neighbors),
            ServerMessage::Overview(overview) => {
                self.dots = overview.dots.iter().filter(|dot| Some(dot.id) != self.own).cloned().collect();
            }
            _ => {}
        }
        None
    }

    /// Все, кого рисовать в этом кадре. `now` по часам сервера.
    pub fn step(&mut self, now: f64, dt: f64) -> Vec<Peer> {
        let Self { near, names, .. } = self;
        let step = |(&id, peer): (&PlayerId, &mut NearPeer)| {
            let place = peer.track.show(now, dt);
            peer.walking.step(place, dt);
            Peer { id, name: names.get(&id).cloned().unwrap_or_default(), place, walking: peer.walking.clone() }
        };
        near.iter_mut().map(step).collect()
    }

    /// Для карты: рядом точно, вдали по редкой сводке.
    pub fn marks(&self) -> Vec<Mark> {
        let mark = |dot: &Dot| {
            let far = Mark { id: dot.id, x: dot.x.into(), y: dot.y.into(), mode: Some(dot.mode), yaw: None, height: None, is_loud: false };
            self.place(dot.id).map_or(far, |place| Mark {
                x: place.x,
                y: place.y,
                mode: Some(place.mode),
                yaw: Some(place.yaw),
                height: Some(place.height),
                ..far
            })
        };
        self.dots.iter().map(mark).collect()
    }
}
