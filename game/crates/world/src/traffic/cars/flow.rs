//! Поток: кто рядом, какую держать дистанцию, когда перестраиваться и хватит ли места за перекрёстком.

use std::collections::HashMap;

use shared::js::{self, cos, max, min, sin};
use shared::random::Random;

use super::bodies::{Body, BodyOwner};
use super::car::{LaneChange, TrafficCar};
use super::junctions::Junction;
use super::{Others, split};
use crate::traffic::streets::{CarPath, PathId, PathPoint, Streets};

const CELL: f64 = 48.0;
const REAR_RANGE: f64 = 85.0;

fn cell(axis: f64) -> i32 {
    (axis / CELL).floor() as i32
}

/// Сколько машин нужно: `limit` это предел, `demand` спрос улиц. Пока треть машин стоит в заторе, новых нет.
pub(super) fn target_count(limit: f64, demand: f64, cars: &[TrafficCar]) -> f64 {
    let queued = cars.iter().filter(|car| car.stopped_time > 4.0 && car.speed < 0.4 && !car.is_waiting_light).count();
    if queued >= 8 && queued * 3 >= cars.len() {
        return min(min(limit, demand), cars.len() as f64).floor();
    }
    (min(limit, demand) * 115.0 / 100.0).floor()
}

/// Тела этого шага по клеткам.
#[derive(Default)]
pub(super) struct BodyIndex {
    bodies: Vec<Body>,
    cells: HashMap<[i32; 2], Vec<u32>>,
    /// Как далеко сзади смотреть перед перестроением: быстрая машина игрока видна издалека.
    rear_range: f64,
}

impl BodyIndex {
    pub fn new(bodies: Vec<Body>) -> Self {
        let mut cells: HashMap<_, Vec<_>> = HashMap::new();
        let mut rear_range = REAR_RANGE;
        for (i, body) in bodies.iter().enumerate() {
            if body.is_player() {
                rear_range = max(rear_range, min(200.0, 8.0 + 3.75 * body.speed));
            }
            cells.entry([cell(body.x), cell(body.y)]).or_default().push(i as u32);
        }
        Self { bodies, cells, rear_range }
    }

    pub fn near(&self, x: f64, y: f64, radius: f64) -> impl Iterator<Item = &Body> {
        let (bottom, top) = (cell(y - radius), cell(y + radius));
        (cell(x - radius)..=cell(x + radius))
            .flat_map(move |column| (bottom..=top).map(move |row| [column, row]))
            .filter_map(|cell| self.cells.get(&cell))
            .flatten()
            .map(|&i| &self.bodies[i as usize])
    }

    /// Занят ли путь стоящим телом на первых `distance` метрах.
    fn is_occupied(&self, car: &TrafficCar, path: &CarPath, distance: f64, is_exit: bool) -> bool {
        let width = car.half_width + 0.15;
        let last = path.samples.len() as f64 - 1.0;
        let end = min(last, (distance / path.length * last).ceil()) as usize;
        let start = path.samples[0];
        self.near(start.x, start.y, min(distance, path.length) + 10.0).any(|body| {
            let is_other_kind = matches!(body.owner, BodyOwner::Tram(_)) || (matches!(body.owner, BodyOwner::Car(_)) && !is_exit);
            if body.is_car(car.id) || body.speed > 1.0 || body.is_ghost || is_other_kind {
                return false;
            }
            let limit = (width + body.radius) * (width + body.radius);
            path.samples[..=end].iter().filter(|point| (body.z - point.height).abs() <= 2.4).any(|point| {
                body.circles().iter().any(|circle| {
                    let (dx, dy) = (circle[0] - point.x, circle[1] - point.y);
                    dx * dx + dy * dy < limit
                })
            })
        })
    }

    /// Стоит ли кто-то на пути через перекрёсток или сразу за ним.
    pub fn is_blocked(&self, streets: &Streets, car: &TrafficCar, junction: &Junction) -> bool {
        let is_exit = |path: &PathId| Some(*path) == junction.exit;
        junction.crossing.iter().any(|path| {
            let is_exit = is_exit(path);
            let path = streets.path(*path);
            self.is_occupied(car, path, path.length, is_exit)
        }) || junction.exit.is_some_and(|exit| self.is_occupied(car, streets.path(exit), 2.0 * car.half_length + 2.3, true))
    }

    /// Свободны ли обе полосы на время перестроения: и впереди, и сзади.
    fn is_clear(&self, car: &TrafficCar, others: &Others<'_>, point: PathPoint, length: f64) -> bool {
        let PathPoint { dx, dy, .. } = point;
        self.near(car.x, car.y, self.rear_range).all(|body| {
            if body.is_car(car.id) || (body.z - car.z).abs() > 2.4 {
                return true;
            }
            let (x, y) = (body.x - point.x, body.y - point.y);
            let side = x * dy - y * dx;
            let cross = sin(body.yaw) * dy - cos(body.yaw) * dx;
            let along = cos(body.yaw) * dy + sin(body.yaw) * dx;
            let owner = body.car_id().and_then(|id| others.get(id));
            let change = owner.and_then(|owner| owner.lane_change);
            let drift = match (body.owner, owner) {
                (BodyOwner::Player { speed, side_speed }, _) => (cross * speed + along * side_speed) * 2.0,
                (_, Some(owner)) if change.is_some() => -owner.side_shift,
                _ => 0.0,
            };
            let target = side + drift;
            let source = change.map_or(side, |change| target + change.offset);
            let margin = car.half_width + body.radius + 0.45 + cross.abs() * (body.half_length - body.radius);
            if min(source, target) > margin || max(source, target) < -margin {
                return true;
            }
            let ahead = x * dx + y * dy;
            let gap = ahead.abs() - car.half_length - body.half_length;
            let speed = body.speed_along(dx, dy);
            if ahead < 0.0 {
                gap >= 3.0 + speed * 1.25 + max(0.0, speed - car.speed) * 2.5
            } else {
                gap >= max(length, 3.0 + car.speed * 1.45 + max(0.0, car.speed - speed) * 2.5)
            }
        })
    }
}

/// Ускорение за едущим впереди. Если полосы сходятся, а передний уходит вперёд, разрыв считается с запасом.
pub(super) fn follow_acceleration(car: &TrafficCar, free: f64, strongest: f64, mut gap: f64, leader_speed: f64, is_merging: bool) -> f64 {
    let v = car.speed;
    let headway = if car.is_bus { 1.65 } else { 1.35 } / car.speed_factor;
    let desired = 2.3 + max(0.0, v * headway + v * (v - leader_speed) / (2.0 * (strongest * 2.25).sqrt()));
    if is_merging && gap > 0.0 {
        gap += 0.8 * max(0.0, leader_speed - v);
    }
    let closeness = desired / max(0.35, gap);
    let factor = 1.0 - closeness * closeness;
    min(free, if factor < 0.0 { strongest * factor } else { free * factor })
}

/// Две полосы сходятся в одну без перекрёстка: пропускает того, кто ближе к общему выезду, ещё до сближения.
pub(super) fn merge_acceleration(
    streets: &Streets,
    car: &TrafficCar,
    others: &Others<'_>,
    link: Option<PathId>,
    bodies: &[&Body],
    mut free: f64,
) -> f64 {
    let Some(link) = link.map(|link| (link, streets.path(link))).filter(|(_, path)| path.cluster.is_none() && path.is_connector()) else {
        return free;
    };
    let current = streets.path(car.path);
    if current.is_connector() {
        return free;
    }
    let remaining = current.length - car.at + link.1.length;
    if remaining > 18.0 + car.speed * 3.0 {
        return free;
    }
    for body in bodies {
        let Some(other) = body.car_id().and_then(|id| others.get(id)).filter(|other| other.path != car.path) else { continue };
        let other_path = streets.path(other.path);
        let next_id = if other_path.is_connector() { Some(other.path) } else { other.following_path() };
        let Some(next_id) = next_id.filter(|&next| next != link.0) else { continue };
        let next = streets.path(next_id);
        if next.arc != link.1.arc || next.lane != link.1.lane {
            continue;
        }
        let extra = if other_path.is_connector() { 0.0 } else { next.length };
        let ahead = remaining - (other_path.length - other.at + extra);
        if ahead < if other.id < car.id { -2.0 } else { 2.0 } {
            continue;
        }
        let deficit = car.half_length + body.half_length + 2.3 + car.speed * 1.3 - ahead;
        if deficit <= 0.0 {
            continue;
        }
        let time = max(1.5, remaining / max(1.0, car.speed));
        free = min(free, max(-3.0, (max(0.0, body.speed - deficit / time) - car.speed) * 0.8));
    }
    free
}

/// Идёт ли путь прямо `length` метров от точки `point`, которая лежит на нём на отметке `at`.
fn is_straight(path: &CarPath, at: f64, point: PathPoint, length: f64) -> bool {
    let end = path.at(at + length);
    js::hypot(&[end.x - point.x - length * point.dx, end.y - point.y - length * point.dy]) < 0.15
}

/// Есть ли на пути стоп-линия ближе `room` метров после отметки `at`.
fn has_stop_line_within(path: &CarPath, at: f64, room: f64) -> bool {
    path.stop_lines.iter().any(|line| line.at > at && line.at - at < room)
}

/// Смена полосы: новый путь вместо нынешнего.
struct LaneSwitch {
    path: PathId,
    change: LaneChange,
}

/// По очереди, по четыре машины за шаг, решает, кому перестроиться.
#[derive(Default)]
pub(super) struct LaneChanges {
    cursor: usize,
}

impl LaneChanges {
    pub fn plan(&mut self, streets: &mut Streets, cars: &mut [TrafficCar], departed: &[TrafficCar], index: &BodyIndex, time: f64) {
        for _ in 0..cars.len().min(4) {
            if self.cursor >= cars.len() {
                self.cursor = 0;
            }
            let (car, others) = split(cars, departed, self.cursor);
            self.cursor += 1;
            if let Some(switch) = find_lane_switch(streets, car, &others, index, time) {
                switch.apply(streets, car, time);
            }
        }
    }
}

impl LaneSwitch {
    fn apply(self, streets: &mut Streets, car: &mut TrafficCar, time: f64) {
        let Self { path, change } = self;
        car.route[0] = path;
        car.path = path;
        if let Some(&out) = car.route.get(2) {
            car.route[1] = streets.connect(path, out);
        }
        (car.route_distance, car.at) = (change.start, change.start);
        car.side_shift = change.offset;
        car.lane_change = Some(change);
        car.change_allowed_at = time + 8.0;
        car.decided_acceleration = None;
    }
}

fn find_lane_switch(streets: &mut Streets, car: &TrafficCar, others: &Others<'_>, index: &BodyIndex, time: f64) -> Option<LaneSwitch> {
    let path = streets.path(car.path);
    let arc_id = path.arc;
    let arc = streets.graph.arc(arc_id);
    let (direction, lane_count) = (arc.direction, arc.lane_count as i32);
    let rules = streets.graph.road(path.road).rules.as_ref();
    let is_busy = car.is_in_motorcade()
        || car.is_bus
        || car.bus_stop.is_some()
        || car.siren_yield.is_some()
        || car.detour.is_some()
        || car.lane_change.is_some()
        || car.change_allowed_at > time
        || !car.grants.is_empty()
        || car.side_shift != 0.0
        || car.target_shift != 0.0
        || car.speed < 5.0;
    let is_bad_place = path.is_connector()
        || path.cluster.is_some()
        || car.route[0] != car.path
        || path.lane < 0
        || lane_count < 2
        || rules.is_none_or(|rules| rules.lanes.is_none())
        || car.at < 8.0;
    if is_busy || is_bad_place {
        return None;
    }
    let lane = path.lane;
    let length = max(20.0, car.speed * 2.7);
    let room = length + 18.0;
    if path.length - car.at < room || has_stop_line_within(path, car.at, room) {
        return None;
    }
    // задуманный поворот должен остаться тем же и разрешённым
    let (link, out) = (car.route.get(1).map(|&link| streets.path(link)), car.route.get(2).map(|&out| streets.path(out)));
    if let Some(link) = link {
        let out_arc = out?.arc;
        if !link.stop_lines.is_empty() || streets.graph.arc(out_arc).from != arc.to || !streets.graph.is_turn_allowed(arc_id, out_arc) {
            return None;
        }
    }
    let turn = link.map_or(0.0, CarPath::turn);
    let is_wrong_lane = link.is_some() && streets.graph.turn_preference(arc_id, lane, turn) < 1.0;
    let does_lane_end = link.is_some() && turn.abs() < 0.45 && out.is_some_and(|out| lane >= streets.graph.arc(out.arc).lane_count as i32);
    let overtakes = link.is_none()
        && car.blocker.is_some_and(|leader| {
            let owner = leader.car_id().and_then(|id| others.get(id));
            let leader = others.current(&leader);
            let is_at_light =
                owner.is_some_and(|owner| owner.is_waiting_light || owner.next_junction.as_ref().is_some_and(|junction| junction.is_red));
            !is_at_light
                && leader.speed < car.speed - 2.0
                && cos(leader.yaw - car.yaw) > 0.85
                && js::hypot(&[leader.x - car.x, leader.y - car.y]) > length + car.half_length + leader.half_length
        });
    if !is_wrong_lane && !does_lane_end && !overtakes {
        return None;
    }
    let here = path.at(car.at);
    if !is_straight(path, car.at, here, length) {
        return None;
    }
    let lines = rules.and_then(|rules| rules.lines.as_ref());
    let solid_lines = lines.and_then(|lines| if direction > 0 { lines.forward.as_ref() } else { lines.backward.as_ref() }).cloned();
    let deltas: &[i32] = if does_lane_end { &[-1] } else { &[1, -1] };
    for &delta in deltas {
        let to = lane + delta;
        if to < 0 || to >= lane_count || streets.graph.rules_lane(arc_id).allowed_lane(to, false) != to {
            continue;
        }
        let line = solid_lines.as_ref().and_then(|lines| lines.get(to.min(lane) as usize)).copied().unwrap_or(0);
        if line & if delta > 0 { 1 } else { 2 } != 0 || streets.graph.turn_preference(arc_id, to, turn) < 1.0 {
            continue;
        }
        let next_id = streets.lane(arc_id, to);
        let next = streets.path(next_id);
        let sample = next.at(car.at);
        let start = car.at + (here.x - sample.x) * sample.dx + (here.y - sample.y) * sample.dy;
        if start < 8.0 || next.length - start < room || has_stop_line_within(next, start, room) {
            continue;
        }
        let point = next.at(start);
        let (dx, dy) = (here.x - point.x, here.y - point.y);
        let offset = dx * point.dy - dy * point.dx;
        let is_aside = offset * f64::from(delta) >= 2.75
            && offset.abs() <= 4.8
            && (here.dx - point.dx).abs() + (here.dy - point.dy).abs() <= 0.01
            && (dx * point.dx + dy * point.dy).abs() <= 0.05;
        if is_aside && is_straight(next, start, point, length) && index.is_clear(car, others, point, length) {
            return Some(LaneSwitch { path: next_id, change: LaneChange { start, length, offset } });
        }
    }
    None
}

/// Случайное направление дороги.
pub(super) fn random_direction(random: &mut dyn Random) -> i8 {
    if random.unit() < 0.5 { 1 } else { -1 }
}
