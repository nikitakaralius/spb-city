use std::collections::HashMap;

use shared::js::hypot;

use crate::net::peers::Mark;
use crate::net::protocol::{Mode, PlayerId};

const LINGER: f64 = 1500.0;

/// Чужое место, в котором едет камера игрока.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RideSpot {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub yaw: f64,
    /// Насколько камера позади и выше.
    pub distance: f64,
    pub up: f64,
    /// С этого места можно прыгнуть. `None`: решает высота.
    pub can_jump: Option<bool>,
}

/// Кого видели последним.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Seen {
    place: [f64; 2],
    yaw: Option<f64>,
    height: Option<f64>,
    mode: Option<Mode>,
}

/// Кто сейчас в бою.
pub struct Crowd<'a> {
    pub marks: &'a [Mark],
    pub is_out: &'a dyn Fn(PlayerId) -> bool,
}

impl Crowd<'_> {
    fn alive(&self) -> Vec<Mark> {
        let mut alive: Vec<Mark> = self.marks.iter().filter(|mark| !(self.is_out)(mark.id)).copied().collect();
        alive.sort_by_key(|mark| mark.id);
        alive
    }

    pub fn count(&self) -> usize {
        self.alive().len()
    }
}

/// Наблюдение за живыми: сначала за тем, кого назвали, потом за его победителем или ближайшим.
#[derive(Clone, Debug, Default)]
pub struct Watch {
    /// Кто кого выбил.
    killers: HashMap<PlayerId, PlayerId>,
    target: Option<PlayerId>,
    seen: Option<Seen>,
    lost_at: Option<f64>,
}

impl Watch {
    pub const fn target(&self) -> Option<PlayerId> {
        self.target
    }

    pub fn note(&mut self, id: PlayerId, by: Option<PlayerId>) {
        match by {
            Some(by) => self.killers.insert(id, by),
            None => self.killers.remove(&id),
        };
    }

    fn nearest(&self, alive: &[Mark]) -> Option<Mark> {
        let Some(seen) = self.seen else { return alive.first().copied() };
        let away = |mark: &Mark| hypot(&[mark.x - seen.place[0], mark.y - seen.place[1]]);
        alive.iter().min_by(|a, b| away(a).total_cmp(&away(b))).copied()
    }

    fn follow(&mut self, mark: &Mark) {
        let known = self.seen.filter(|_| self.target == Some(mark.id)).unwrap_or_default();
        (self.target, self.lost_at) = (Some(mark.id), None);
        self.seen =
            Some(Seen { place: [mark.x, mark.y], yaw: mark.yaw.or(known.yaw), height: mark.height.or(known.height), mode: mark.mode });
    }

    pub fn begin(&mut self, killer: Option<PlayerId>, from: [f64; 2], crowd: &Crowd) {
        (self.target, self.seen) = (None, Some(Seen { place: from, ..Seen::default() }));
        let alive = crowd.alive();
        let first = alive.iter().find(|mark| Some(mark.id) == killer).copied().or_else(|| self.nearest(&alive));
        if let Some(first) = first {
            self.follow(&first);
        }
    }

    pub fn forget(&mut self) {
        *self = Self { lost_at: self.lost_at, ..Self::default() };
    }

    /// Следующий или предыдущий.
    pub fn turn(&mut self, side: isize, crowd: &Crowd) {
        let alive = crowd.alive();
        if alive.is_empty() {
            return;
        }
        let index = alive.iter().position(|mark| Some(mark.id) == self.target).map_or(-1, |index| index as isize);
        self.follow(&alive[(index + side).rem_euclid(alive.len() as isize) as usize]);
    }

    /// `now`: часы игры, мс.
    pub fn step(&mut self, now: f64, crowd: &Crowd) {
        let alive = crowd.alive();
        if let Some(mark) = alive.iter().find(|mark| Some(mark.id) == self.target) {
            return self.follow(mark);
        }
        let lost_at = *self.lost_at.get_or_insert(now);
        if self.target.is_some() && now - lost_at < LINGER {
            return;
        }
        let killer = self.target.and_then(|target| self.killers.get(&target));
        let heir = alive.iter().find(|mark| Some(&mark.id) == killer).copied().or_else(|| self.nearest(&alive));
        if let Some(heir) = heir {
            self.follow(&heir);
        }
    }

    /// Место для камеры: за спиной того, за кем смотрим, а пока никого нет, там, откуда начали.
    pub fn place(&self, ground: &dyn Fn(f64, f64) -> Option<f64>) -> Option<RideSpot> {
        let Seen { place: [x, y], yaw, height, mode } = self.seen?;
        let (distance, up) = match mode {
            Some(Mode::Car) => (9.0, 3.6),
            Some(Mode::Glide) => (13.0, 5.0),
            Some(Mode::Plane) => (26.0, 7.0),
            _ => (4.5, 2.3),
        };
        let height = height.or_else(|| ground(x, y)).unwrap_or(0.0);
        Some(RideSpot { x, y, height, yaw: yaw.unwrap_or(0.0), distance, up, can_jump: Some(false) })
    }
}
