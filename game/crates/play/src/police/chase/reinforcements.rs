use shared::js::{atan2, cos, hypot, max, min, sin};

use super::fleet::{Fleet, Role};
use super::navigator::{Navigator, Quarry};
use super::obstacles::is_free;
use crate::police::Beat;
use crate::police::wanted::Wanted;
use crate::road::Roads;
use crate::road::route::Route;

const CARS: [usize; 6] = [0, 2, 2, 3, 4, 5];
const FIRST: f64 = 1.5;
const REPLACEMENT: f64 = 7.0;
const CALLED: f64 = 9.0;
const TRIES: usize = 10;
const PICKY_TRIES: usize = 7;
const NEAR: f64 = 75.0;
const FAR: f64 = 190.0;
const HIDDEN: f64 = 55.0;
const VISIBLE: f64 = 170.0;
const BLOCKERS: f64 = 0.55;

/// Столько секунд после потери из виду к погоне ещё присоединяются машины.
pub const HOT: f64 = 4.0;

/// Подмога: решает, когда прислать следующую машину, и ищет ей место вне поля зрения.
#[derive(Clone, Debug)]
pub struct Reinforcements {
    waiting: f64,
    /// Следующая машина встанет впереди игрока.
    is_front: bool,
}

impl Default for Reinforcements {
    fn default() -> Self {
        Self { waiting: FIRST, is_front: false }
    }
}

/// Место на своей полосе рядом с этой точкой, носом к цели.
fn place_in_lane(roads: &Roads, route: &Route, [x, y]: [f64; 2]) -> Option<([f64; 2], f64)> {
    let from = roads.nearest(x, y, 1)?;
    let path = roads.path(route, &from, None, 30.0);
    let next = path.iter().find(|point| hypot(&[point.place[0] - from.place[0], point.place[1] - from.place[1]]) > 1.0)?;
    let yaw = atan2(next.place[0] - from.place[0], next.place[1] - from.place[1]);
    let part = &roads.parts[from.part];
    let side = min(part.clean, part.width / 4.0);
    Some(([from.place[0] + cos(yaw) * side, from.place[1] - sin(yaw) * side], yaw))
}

impl Reinforcements {
    pub fn restart(&mut self) {
        self.waiting = FIRST;
    }

    pub fn replace(&mut self, wanted: &Wanted) {
        self.waiting = max(self.waiting, REPLACEMENT - wanted.level as f64 * 0.8);
    }

    fn spawn(&mut self, beat: &mut Beat, fleet: &mut Fleet, roads: &Roads, route: &Route) -> bool {
        let me = Quarry::from(beat.player);
        let is_moving = hypot(&[me.vx, me.vy]) > 3.0;
        for i in 0..TRIES {
            let Some(point) = roads.sample(route, NEAR, FAR, beat.random) else { return false };
            let Some(([x, y], yaw)) = place_in_lane(roads, route, point) else { continue };
            let (dx, dy) = (x - me.x, y - me.y);
            let away = hypot(&[dx, dy]);
            let is_ahead = is_moving && dx * me.vx + dy * me.vy > 0.0;
            let is_wrong_side = is_moving && i < PICKY_TRIES && is_ahead != self.is_front;
            if away < HIDDEN || is_wrong_side || !is_free(beat.world, x, y) {
                continue;
            }
            if away < VISIBLE && beat.world.is_on_screen(beat.player, [x, y], 0.0) {
                continue;
            }
            let role = if is_ahead && beat.random.unit() < BLOCKERS { Role::Block } else { Role::Ram };
            if fleet.enlist(beat, [x, y], yaw, role) {
                self.is_front = !self.is_front;
                return true;
            }
        }
        false
    }

    pub fn step(&mut self, beat: &mut Beat, wanted: &Wanted, fleet: &mut Fleet, navigator: &Navigator, dt: f64) {
        if !wanted.is_on() || !beat.player.is_driving() {
            self.waiting = max(self.waiting, FIRST);
            return;
        }
        self.waiting -= dt;
        let (Some(roads), Some(route)) = (&navigator.roads, &navigator.route) else { return };
        let patience = if fleet.units.is_empty() { CALLED } else { HOT };
        if self.waiting > 0.0 || wanted.unseen > patience || fleet.units.len() >= CARS[wanted.level] {
            return;
        }
        self.waiting = if self.spawn(beat, fleet, roads, route) { beat.random.between(1.0, 2.2) } else { 0.3 };
    }
}
