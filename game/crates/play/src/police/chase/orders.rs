//! Что делать машине в этом кадре: таранить, перекрыть дорогу или ехать по маршруту.

use std::f64::consts::PI;
use std::rc::Rc;

use shared::js::{atan2, cos, hypot, max, min, sin};
use shared::math::clamp;

use super::Chase;
use super::fleet::{Role, Unit};
use super::navigator::{IN_SIGHT, Quarry, SEARCH_AFTER};
use super::obstacles::obstacles_around;
use super::targets;
use crate::police::Beat;
use crate::police::wanted::Wanted;
use crate::police::world::PoliceCar;
use crate::road::Roads;
use crate::road::dodge::{Lane, dodge};
use crate::road::driver::{Driven, Order};
use crate::road::nearby::RoadSpot;
use crate::road::route::{PathPoint, Route};

const ENGAGE: f64 = 38.0;
const PAUSE: f64 = 1.3;
const CONTACT: f64 = 5.2;
const BLOCK: f64 = 36.0;
const STAND: f64 = 13.0;
const OFF_ROAD: f64 = 1.5;
const RESCAN: f64 = 0.15;
const PATH_LENGTH: f64 = 90.0;

/// За кем едет машина, путь к нему и сколько до него метров.
struct Pursuit {
    target: Quarry,
    route: Option<Rc<Route>>,
    /// Знает ли, где он сейчас.
    is_chasing: bool,
    away: f64,
}

/// Таран: целится туда, где игрок скоро окажется, а после удара ненадолго отстаёт.
fn ram(roads: &Roads, unit: &Unit, body: &Driven, me: &Quarry, yaw: f64, away: f64) -> Option<Order> {
    let chase = hypot(&[me.vx, me.vy]);
    let (along, _) = body.speeds();
    let lead = clamp(away / max(8.0, along.abs()), 0.0, 0.9);
    let flank = if unit.rest > 0.0 { -7.0 } else { 0.6 };
    let aim = [me.x + me.vx * lead + sin(yaw) * flank, me.y + me.vy * lead + cos(yaw) * flank];
    if !roads.is_straight([body.x, body.y], aim) {
        return None;
    }
    let is_coming = along * (sin(body.yaw) * me.vx + cos(body.yaw) * me.vy) < 0.0;
    let speed = if unit.rest > 0.0 {
        max(0.0, chase - 3.0)
    } else if is_coming {
        16.0
    } else {
        chase + 7.0 + away * 0.25
    };
    Some(Order { aim, speed, ..Order::default() })
}

/// Перекрытие: встаёт поперёк улицы перед игроком. Кого объехали, тот идёт на таран.
fn block(roads: &Roads, unit: &mut Unit, body: &Driven, me: &Quarry, away: f64) -> Option<Order> {
    let chase = hypot(&[me.vx, me.vy]);
    let is_ahead = (body.x - me.x) * me.vx + (body.y - me.y) * me.vy > 0.0;
    if !is_ahead || chase < 4.0 {
        if away < BLOCK {
            unit.role = Role::Ram;
        }
        return None;
    }
    if away > BLOCK + chase * 1.3 {
        return None;
    }
    let way = roads.parts[roads.nearest(body.x, body.y, 1)?.part].along;
    let across = atan2(way[1], -way[0]);
    let yaw = if cos(across - body.yaw) < 0.0 { across + PI } else { across };
    let is_turned = sin(yaw - body.yaw).abs() < 0.2;
    Some(Order { aim: [me.x, me.y], speed: if is_turned { 0.0 } else { 5.0 }, yaw: Some(yaw), ..Order::default() })
}

fn choose_lane(beat: &Beat, roads: &Roads, unit: &mut Unit, body: &Driven, points: &[PathPoint], from: &RoadSpot, dt: f64) {
    unit.scan -= dt;
    if unit.scan <= 0.0 {
        unit.scan = RESCAN;
        let reach = 14.0 + body.speeds().0.abs() * 1.3;
        let part = &roads.parts[from.part];
        let lane = Lane { room: part.clean, wish: min(part.clean, part.width / 4.0), current: unit.offset };
        unit.lane = dodge(points, &obstacles_around(beat.world, unit.car, [body.x, body.y]), reach, lane);
    }
    unit.offset += clamp(unit.lane - unit.offset, -dt * 4.0, dt * 4.0);
}

fn choose_pace(wanted: &Wanted, pursuit: &Pursuit) -> f64 {
    let top = 23.0 + wanted.level.max(1) as f64 * 2.5;
    let calm = if wanted.is_on() || pursuit.is_chasing { top } else { 9.0 };
    let me = &pursuit.target;
    if pursuit.is_chasing && me.yaw.is_some() {
        return max(calm, min(44.0, hypot(&[me.vx, me.vy]) * 1.12 + 2.0));
    }
    if wanted.unseen > SEARCH_AFTER { min(calm, 13.0) } else { calm }
}

impl Chase {
    /// Приказ против едущего игрока. Пусто, если атаковать рано и надо ехать по маршруту.
    fn attack(beat: &mut Beat, roads: &Roads, unit: &mut Unit, body: &Driven, me: &Quarry, away: f64) -> Option<Order> {
        let yaw = me.yaw?;
        if away < CONTACT && unit.rest < -0.6 {
            unit.rest = PAUSE * beat.random.between(0.7, 1.4);
        }
        match unit.role {
            Role::Block => block(roads, unit, body, me, away),
            Role::Ram if away < ENGAGE => ram(roads, unit, body, me, yaw, away),
            Role::Ram => None,
        }
    }

    fn cars_ahead(&self, beat: &Beat, roads: &Roads, unit: &Unit, route: &Route, from: &RoadSpot, left: f64) -> usize {
        let is_ahead = |other: &&Unit| {
            let place = beat.world.car(other.car).map(|car| car.place());
            let spot = place.and_then(|[x, y]| roads.nearest(x, y, 2)).unwrap_or(*from);
            other.number != unit.number && roads.distance(route, &spot) < left
        };
        self.fleet.units.iter().filter(is_ahead).count()
    }

    /// Сколько метров ехать до остановки: у пешего игрока или гуськом у съезда, если он ушёл с дороги.
    fn room_to_stop(&self, beat: &Beat, roads: &Roads, unit: &Unit, from: &RoadSpot, route: &Route, pursuit: &Pursuit) -> f64 {
        let me = &pursuit.target;
        if !pursuit.is_chasing {
            return f64::INFINITY;
        }
        let left = roads.distance(route, from);
        if me.yaw.is_none() {
            return max(0.0, min(left, pursuit.away) - STAND);
        }
        if roads.outside(me.x, me.y, 1) <= OFF_ROAD {
            return f64::INFINITY;
        }
        max(0.0, left - 2.0 - self.cars_ahead(beat, roads, unit, route, from, left) as f64 * 7.0)
    }

    /// Езда по маршруту к цели: объезд препятствий, скорость и место, где встать.
    fn cruise(&self, beat: &Beat, wanted: &Wanted, unit: &mut Unit, body: &Driven, pursuit: &Pursuit, dt: f64) -> Option<Order> {
        let (roads, route) = (self.navigator.roads.as_deref()?, pursuit.route.as_deref()?);
        let from = roads.nearest(body.x, body.y, 2)?;
        let points = roads.path(route, &from, Some([sin(body.yaw), cos(body.yaw)]), PATH_LENGTH);
        choose_lane(beat, roads, unit, body, &points, &from, dt);
        let stop = self.room_to_stop(beat, roads, unit, &from, route, pursuit);
        let pace = min(choose_pace(wanted, pursuit), (2.0 * 6.0 * stop).sqrt());
        Some(body.follow(&points, unit.offset, pace))
    }

    pub(super) fn decide(&mut self, beat: &mut Beat, wanted: &Wanted, unit: &mut Unit, car: &PoliceCar, dt: f64) -> Option<Order> {
        let rival = targets::pick(beat, wanted, &self.fleet.units, unit, car, dt);
        let (target, route, is_chasing) = match &rival {
            Some(rival) => (Quarry::from(rival), self.navigator.route_to(rival), true),
            None => (Quarry::from(beat.player), self.navigator.route.clone(), wanted.is_on() && wanted.unseen < IN_SIGHT),
        };
        let body = &car.motion;
        let away = hypot(&[target.x - body.x, target.y - body.y]);
        unit.rest -= dt;
        let roads = self.navigator.roads.clone()?;
        let attack = is_chasing.then(|| Self::attack(beat, &roads, unit, body, &target, away)).flatten();
        attack.or_else(|| self.cruise(beat, wanted, unit, body, &Pursuit { target, route, is_chasing, away }, dt))
    }
}
