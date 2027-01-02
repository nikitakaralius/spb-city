use shared::js::{cos, max, min, sin};
use shared::math::{clamp, length2};
use std::f64::consts::PI;

use super::flight::{Flight, FlightWorld};
use crate::physics::ground::SurfaceKind;
use crate::player::ride::Place;

/// На такой край крыши купол ещё вытягивает.
const STEP_UP: f64 = 1.2;
const BODY: f64 = 1.6;
const AROUND: u32 = 12;
const LOOK_AHEAD: f64 = 1.7;
const PROBE: f64 = 3.0;
const SIDES: [f64; 3] = [0.4, 0.8, 1.3];
const WAYS: u32 = 16;
const FARTHEST_EDGE: f64 = 160.0;
const CLIMB_COST: f64 = 3.0;

/// Сдвиг вдоль стены.
#[derive(Clone, Copy, Debug)]
pub(super) struct Slide {
    pub at: [f64; 2],
    pub has_touched: bool,
    /// Направление от стен, если они касаются тела.
    pub away: Option<[f64; 2]>,
}

/// Дом, собор или шпиль на пути: их верх выше ног.
fn is_wall(world: &dyn FlightWorld, x: f64, y: f64, height: f64) -> bool {
    world.surface(x, y, height).height > height + STEP_UP
}

/// Высота через столько метров пути.
fn height_after(flight: &Flight, distance: f64) -> f64 {
    flight.place.height - flight.sink * distance / max(flight.speed, 1.0)
}

/// Сколько метров вперёд свободно по этому курсу.
fn free_distance(world: &dyn FlightWorld, flight: &Flight, course: f64, reach: f64) -> f64 {
    let Place { x, y, .. } = flight.place;
    let mut distance = PROBE;
    while distance <= reach {
        if is_wall(world, x + sin(course) * distance, y + cos(course) * distance, height_after(flight, distance)) {
            return distance - PROBE;
        }
        distance += PROBE;
    }
    reach
}

/// Впереди просто земля, на которую снижаемся: отворачивать не от чего.
fn is_ground_ahead(world: &dyn FlightWorld, flight: &Flight, distance: f64) -> bool {
    let there = distance + PROBE;
    let (x, y) = (flight.place.x + sin(flight.course) * there, flight.place.y + cos(flight.course) * there);
    matches!(world.surface(x, y, height_after(flight, there)).kind, SurfaceKind::Ground | SurfaceKind::Water)
}

/// Куда и насколько сильно отвернуть от стены впереди: от -1 до 1, 0 если путь свободен.
pub(super) fn turn_from_walls(world: &dyn FlightWorld, flight: &Flight, previous: f64) -> f64 {
    let reach = max(10.0, flight.speed * LOOK_AHEAD);
    let ahead = free_distance(world, flight, flight.course, reach);
    if ahead >= reach || is_ground_ahead(world, flight, ahead) {
        return 0.0;
    }
    let openness = |side: f64| {
        let start = if previous * side > 0.0 { PROBE * 2.0 } else { 0.0 };
        SIDES.iter().fold(start, |sum, turn| sum + free_distance(world, flight, flight.course + side * turn, reach))
    };
    let side = if openness(1.0) >= openness(-1.0) { 1.0 } else { -1.0 };
    side * clamp(1.15 - ahead / reach, 0.3, 1.0)
}

fn away_from_walls(world: &dyn FlightWorld, x: f64, y: f64, height: f64) -> Option<[f64; 2]> {
    let mut away = [0.0; 2];
    for i in 0..AROUND {
        let angle = f64::from(i) / f64::from(AROUND) * PI * 2.0;
        if is_wall(world, x + sin(angle) * BODY, y + cos(angle) * BODY, height) {
            away = [away[0] - sin(angle), away[1] - cos(angle)];
        }
    }
    let length = length2(away[0], away[1]);
    (length > 0.3).then(|| away.map(|part| part / length))
}

/// Сдвиг, который не заводит в стену: вдоль неё или никуда.
pub(super) fn slide_along_walls(world: &dyn FlightWorld, Place { x, y, height }: Place, [move_x, move_y]: [f64; 2]) -> Slide {
    let to = [x + move_x, y + move_y];
    let Some(away) = away_from_walls(world, to[0], to[1], height) else {
        let is_stuck = is_wall(world, to[0], to[1], height);
        return Slide { at: if is_stuck { [x, y] } else { to }, has_touched: is_stuck, away: None };
    };
    let into = min(0.0, move_x * away[0] + move_y * away[1]);
    let gap = length2(move_x, move_y) * 0.25;
    let next = [to[0] - away[0] * into + away[0] * gap, to[1] - away[1] * into + away[1] * gap];
    let is_free = !is_wall(world, next[0], next[1], height);
    Slide { at: if is_free { next } else { [x, y] }, has_touched: into < 0.0 || !is_free, away: Some(away) }
}

/// Курс, которым с памятника ближе всего и ниже всего уйти, если купол над ним застрял.
pub(super) fn way_off_sight(world: &dyn FlightWorld, Place { x, y, height }: Place) -> f64 {
    let mut best = (f64::INFINITY, 0.0);
    for way in 0..WAYS {
        let course = f64::from(way) / f64::from(WAYS) * PI * 2.0;
        let mut top = height;
        let mut distance = PROBE;
        while distance < FARTHEST_EDGE {
            let surface = world.surface(x + sin(course) * distance, y + cos(course) * distance, height);
            if surface.kind != SurfaceKind::Sight && surface.height <= height {
                break;
            }
            top = max(top, surface.height);
            distance += PROBE;
        }
        let cost = distance + (top - height) * CLIMB_COST;
        best = if cost < best.0 { (cost, course) } else { best };
    }
    best.1
}
