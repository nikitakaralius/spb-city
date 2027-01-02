//! Трамвай и машины: кто кого пропускает.

use shared::js::{cos, max, min, sin};
use shared::math::length2;

use super::junctions::Junction;
use super::{TrafficCar, route_point};
use crate::traffic::streets::{PathId, PathPoint, Streets};
use crate::traffic::trams::{StreetTram, TramPlace};

const NOTHING_AHEAD: f64 = 1e9;
/// Путь трамвая проверяется от 26 метров позади через столько метров.
const LOOK_STEP: f64 = 2.2;
const LOOK_FROM: f64 = -26.0;
const LOOK_TO: f64 = 700.0;

/// Место посадки у стоящего трамвая: точка у дверей и направление вагона.
#[derive(Clone, Copy, Debug)]
pub(super) struct TramDoorZone {
    pub x: f64,
    pub y: f64,
    pub heading: [f64; 2],
}

pub(super) fn open_door_zones(trams: &[StreetTram]) -> Vec<TramDoorZone> {
    let zone = |tram: &StreetTram| {
        let place = tram.place.filter(|place| place.distance < 260.0)?;
        let is_boarding = tram.door_openness > 0.02 || (tram.wait > 0.0 && tram.speed < 2.0 && !tram.has_no_stop);
        let section = place.sections[1];
        let heading = [sin(section.yaw), cos(section.yaw)];
        is_boarding.then(|| TramDoorZone { x: section.x - heading[0] * 7.0, y: section.y - heading[1] * 7.0, heading })
    };
    trams.iter().filter_map(zone).collect()
}

fn is_along_tram(place: &TramPlace, end: Option<PathPoint>, min_cos: f64) -> bool {
    end.is_some_and(|end| end.dx * place.heading[0] + end.dy * place.heading[1] > min_cos)
}

/// Отметки впереди и немного позади трамвая, накопленные сложением, как считала старая игра.
fn look_steps() -> impl Iterator<Item = f64> {
    std::iter::successors(Some(LOOK_FROM), |step| Some(step + LOOK_STEP)).take_while(|step| *step < LOOK_TO)
}

/// Не пересечёт ли машина на перекрёстке путь трамвая раньше, чем он проедет.
fn will_meet(
    streets: &Streets,
    car: &TrafficCar,
    junction: &Junction,
    approach: Option<PathPoint>,
    tram: &StreetTram,
    place: &TramPlace,
) -> bool {
    let crossing_speed = max(4.0, min(7.0, car.speed + 2.0));
    let reach = max(0.0, junction.distance) + car.half_length * 2.0;
    let crossing_time = junction.crossing.iter().fold(reach, |sum, &path| sum + streets.path(path).length) / crossing_speed;
    let is_standing = tram.speed < 0.4
        && (tram.block_distance < 9.0
            || tram.wait > crossing_time + 1.0
            || (tram.is_waiting_light && !is_along_tram(place, approach, 0.5)));
    let tram_speed = max(3.0, tram.speed);
    let look = if is_standing { 0.0 } else { tram_speed * 9.0 + 7.0 };
    let track: Vec<(f64, [f64; 2])> =
        look_steps().take_while(|step| *step <= look).map(|step| (step, tram.point_at(max(0.0, tram.path_distance + step)))).collect();
    if let Some(end) = approach
        && is_along_tram(place, approach, 0.8)
        && junction.turn.abs() < 0.5
        && track.iter().any(|(_, point)| length2(point[0] - end.x, point[1] - end.y) < 1.6)
    {
        return false;
    }
    let mut base = max(0.0, junction.distance);
    for &path in junction.crossing.iter() {
        let path = streets.path(path);
        for (i, sample) in path.samples.iter().enumerate() {
            let arrival = (base + path.sample_distance(i) + car.half_length * 2.0) / crossing_speed + 1.0;
            let is_met = track.iter().take_while(|(step, _)| *step <= 7.0 + tram_speed * arrival).any(|(_, point)| {
                let (dx, dy) = (sample.x - point[0], sample.y - point[1]);
                dx * dx + dy * dy < 7.3 + car.bus_bonus() && (sample.height - tram.height.unwrap_or(0.0)).abs() < 2.5
            });
            if is_met {
                return true;
            }
        }
        base += path.length;
    }
    false
}

/// Трамвай, которого надо пропустить на перекрёстке.
pub(super) fn find_crossing_tram(
    streets: &Streets,
    car: &TrafficCar,
    junction: &Junction,
    approach: Option<PathId>,
    trams: &[StreetTram],
) -> Option<u32> {
    let [x, y] = streets.graph.cluster(junction.cluster).at;
    let end = approach.map(|approach| streets.path(approach).end());
    let crosses = |tram: &&StreetTram| {
        tram.place
            .filter(|place| length2(place.x - x, place.y - y) <= 75.0)
            .is_some_and(|place| will_meet(streets, car, junction, end, tram, &place))
    };
    trams.iter().find(crosses).map(|tram| tram.id)
}

/// Где будет кортеж на ближайших метрах маршрута.
fn motorcade_points(streets: &Streets, cars: &[TrafficCar], place: &TramPlace, range: f64) -> Vec<PathPoint> {
    let mut points = vec![];
    for car in cars.iter().filter(|car| car.is_in_motorcade() && length2(car.x - place.x, car.y - place.y) < 110.0) {
        let mut reach = -car.half_length;
        while reach < 30.0 + car.speed * 2.2 {
            let point = route_point(streets, &car.route, max(0.0, car.route_distance + reach));
            if length2(point.x - place.x, point.y - place.y) < range + 9.0 {
                points.push(point);
            }
            reach += 2.5;
        }
    }
    points
}

/// Где окажутся едущие машины через полторы секунды, не дальше своего перекрёстка.
fn future_points(streets: &Streets, cars: &[&TrafficCar]) -> Vec<PathPoint> {
    let mut points = vec![];
    for car in cars.iter().filter(|car| car.speed > 1.0) {
        let limit = car.next_junction.as_ref().map_or(f64::INFINITY, |junction| junction.distance + car.half_length);
        let reaches = [0.5, 1.0, 1.6].map(|seconds| car.half_length + car.speed * seconds);
        points.extend(reaches.into_iter().take_while(|reach| *reach <= limit).map(|reach| car.point_ahead(streets, reach)));
    }
    points
}

/// Сколько метров до машины, которая мешает трамваю.
pub(super) fn block_distance(streets: &Streets, cars: &[TrafficCar], tram: &StreetTram) -> f64 {
    let Some(place) = tram.place else { return NOTHING_AHEAD };
    let range = min(46.0, 9.0 + tram.speed * 1.2 + (tram.speed * tram.speed) / 2.6);
    let height = tram.height.unwrap_or(0.0);
    let is_near =
        |car: &&TrafficCar| length2(car.x - place.x, car.y - place.y) < range + 9.0 && car.body.is_some() && (car.z - height).abs() < 2.4;
    let near: Vec<&TrafficCar> = cars.iter().filter(is_near).collect();
    let convoy = motorcade_points(streets, cars, &place, range);
    if near.is_empty() && convoy.is_empty() {
        return NOTHING_AHEAD;
    }
    let future = future_points(streets, &near);
    let mut distance = 1.0;
    while distance < range {
        let at = tram.point_at(tram.path_distance + distance);
        let is_within = |x: f64, y: f64, limit: f64| {
            let (dx, dy) = (x - at[0], y - at[1]);
            dx * dx + dy * dy < limit
        };
        if future.iter().any(|point| is_within(point.x, point.y, 4.4)) {
            return distance - 3.0;
        }
        let crosses = |point: &PathPoint| {
            is_within(point.x, point.y, 6.2) && (point.dx * place.heading[0] + point.dy * place.heading[1]).abs() < 0.85
        };
        if distance > 4.0 + (tram.speed * tram.speed) / 5.0 && convoy.iter().any(crosses) {
            return distance - 1.5;
        }
        let blocks = |car: &&&TrafficCar| {
            let reach = 1.48 + car.half_width;
            car.body.is_some_and(|body| body.circles().iter().any(|circle| is_within(circle[0], circle[1], reach * reach)))
        };
        if let Some(car) = near.iter().find(blocks) {
            return distance - car.half_width;
        }
        distance += 1.6;
    }
    NOTHING_AHEAD
}
