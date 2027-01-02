use std::collections::HashSet;

use indexmap::IndexMap;
use shared::js::{clamp, cos, max, sin};
use shared::math::wrap_angle;
use shared::motion::{PlayerMode, approach, heading_of};

use crate::net::Movement;
use crate::net::peers::Peer;
use crate::net::pilot::Pilot;

/// Кто рядом: игрок, сосед или бот.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flyer {
    pub id: i64,
    pub mode: PlayerMode,
    pub is_dead: bool,
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub yaw: f64,
    pub velocity: [f64; 2],
    /// Крен, если он известен. Иначе берётся из скорости поворота.
    pub bank: Option<f64>,
    /// Скорость поворота.
    pub spin: f64,
    /// Насколько раскрыт купол, от 0 до 1. Без него раскрывается сам.
    pub canopy: Option<f64>,
}

/// Параплан: место плеч, курс, крен и раскрытие.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wing {
    pub id: i64,
    pub x: f64,
    pub y: f64,
    pub shoulders: f64,
    pub heading: f64,
    pub bank: f64,
    pub open: f64,
    /// Под ним летят, иначе складывается на земле.
    pub is_flying: bool,
}

/// Номер самого игрока, пока сети нет.
const ALONE: i64 = -1;
const SHOULDERS: f64 = 1.42;
const OPENING: f64 = 1.1;
const FOLDING: f64 = 1.3;
const CLOSING: f64 = 0.4;
const BEHIND: f64 = 3.5;
const TURNING: f64 = 5.0;
const LEANING: f64 = 4.0;
const STEEPEST: f64 = 0.7;
const LEAN: f64 = 0.65;

/// Крен по скорости поворота: вправо больше нуля.
pub fn bank_of(spin: f64) -> f64 {
    clamp(spin * LEAN, -STEEPEST, STEEPEST)
}

impl Flyer {
    fn new(id: i64, place: &Movement, is_dead: bool) -> Self {
        let &Movement { mode, x, y, height, yaw, vx, vy, spin, .. } = place;
        Self { id, mode: mode.into(), is_dead, x, y, height, yaw, velocity: [vx, vy], bank: None, spin, canopy: None }
    }

    fn heading(&self) -> f64 {
        heading_of(self.mode, self.velocity, self.yaw)
    }
}

impl Wing {
    /// Переносит к плечам летящего.
    pub fn hang_over(&mut self, flyer: &Flyer) {
        (self.x, self.y, self.shoulders) = (flyer.x, flyer.y, flyer.height + SHOULDERS);
    }

    fn fly(&mut self, flyer: &Flyer, dt: f64) {
        self.hang_over(flyer);
        self.is_flying = true;
        self.heading += wrap_angle(flyer.heading() - self.heading) * approach(dt, TURNING);
        self.bank += (flyer.bank.unwrap_or_else(|| bank_of(flyer.spin)) - self.bank) * approach(dt, LEANING);
        let change = if flyer.mode == PlayerMode::Fall { -dt / CLOSING } else { dt / OPENING };
        self.open = flyer.canopy.unwrap_or_else(|| clamp(self.open + change, 0.0, 1.0));
    }

    fn fold(&mut self, dt: f64) {
        let left = max(0.0, self.open - dt / FOLDING);
        let step = (self.open - left) * BEHIND;
        (self.is_flying, self.open) = (false, left);
        self.x -= sin(self.heading) * step;
        self.y -= cos(self.heading) * step;
        self.shoulders -= step * 0.8;
    }
}

/// Парапланы всех, кто летит. Раскрываются и складываются в полёте, а после посадки складываются за спиной.
#[derive(Clone, Debug, Default)]
pub struct Gliders {
    wings: IndexMap<i64, Wing>,
    aboard: HashSet<i64>,
}

impl Gliders {
    /// `flyers`: все, кто рядом. Возвращает парапланы, которые сейчас видно.
    pub fn step(&mut self, flyers: &[Flyer], dt: f64) -> Vec<Wing> {
        let gliding: IndexMap<i64, &Flyer> =
            flyers.iter().filter(|flyer| flyer.mode.is_in_air() && !flyer.is_dead).map(|flyer| (flyer.id, flyer)).collect();
        for (&id, flyer) in &gliding {
            let is_open = flyer.mode == PlayerMode::Glide && !self.aboard.contains(&id);
            let wing = self.wings.entry(id).or_insert_with(|| Wing {
                id,
                x: flyer.x,
                y: flyer.y,
                shoulders: 0.0,
                heading: flyer.heading(),
                bank: 0.0,
                open: f64::from(u8::from(is_open)),
                is_flying: true,
            });
            wing.fly(flyer, dt);
        }
        self.wings.retain(|id, wing| {
            if gliding.contains_key(id) {
                return true;
            }
            wing.fold(dt);
            wing.open != 0.0
        });
        self.aboard = flyers.iter().filter(|flyer| flyer.mode == PlayerMode::Plane).map(|flyer| flyer.id).collect();
        self.wings.values().filter(|wing| wing.open != 0.0).copied().collect()
    }
}

impl From<&Pilot> for Flyer {
    fn from(Pilot { id, place, canopy, bank, .. }: &Pilot) -> Self {
        Self { canopy: Some(*canopy), bank: *bank, ..Self::new(id.map_or(ALONE, i64::from), place, false) }
    }
}

impl From<&Peer> for Flyer {
    fn from(peer: &Peer) -> Self {
        Self::new(peer.id.into(), &peer.place, !peer.is_alive())
    }
}
