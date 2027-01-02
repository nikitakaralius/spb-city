//! Подъезд к перекрёстку: что впереди, горит ли красный, кто старше, и разрешения на проезд.

use std::collections::HashMap;
use std::sync::Arc;

use shared::js::{max, min};
use shared::math::length2;

use super::planner::{RouteContext, extend_route};
use super::{Others, TrafficCar, split};
use crate::traffic::lights::{Light, light_at};
use crate::traffic::streets::{ClusterId, PathId, Streets};

/// Разрешение на проезд перекрёстка.
#[derive(Clone, Debug)]
pub(in crate::traffic) struct Grant {
    pub cluster: ClusterId,
    /// Пути через перекрёсток, общие у разрешений, выданных на один проезд.
    pub crossing: Arc<[PathId]>,
    pub approach: Option<PathId>,
    pub exit: Option<PathId>,
}

/// Ближайший перекрёсток на маршруте машины.
#[derive(Clone, Debug)]
pub(in crate::traffic) struct Junction {
    /// Номер первого пути перекрёстка в маршруте.
    pub entry: usize,
    pub cluster: ClusterId,
    pub clusters: Vec<ClusterId>,
    pub distance: f64,
    pub crossing: Arc<[PathId]>,
    /// Полоса за перекрёстком.
    pub exit: Option<PathId>,
    pub turn: f64,
    pub is_red: bool,
    /// Расстояние до стоп-линии.
    pub line: f64,
    /// В какой доле цикла загорится зелёный, нет: светофора нет.
    pub green_phase: Option<f64>,
    pub priority: f64,
    /// За перекрёстком нет места.
    pub is_full: bool,
}

/// Какие машины получили разрешение на каждый перекрёсток, по порядку выдачи.
#[derive(Default)]
pub(in crate::traffic) struct Crossers {
    inside: HashMap<ClusterId, Vec<u32>>,
}

impl Crossers {
    pub fn clear(&mut self) {
        self.inside.clear();
    }

    pub fn at(&self, cluster: ClusterId) -> &[u32] {
        self.inside.get(&cluster).map_or(&[], Vec::as_slice)
    }

    pub fn add(&mut self, cluster: ClusterId, car: u32) {
        let inside = self.inside.entry(cluster).or_default();
        if !inside.contains(&car) {
            inside.push(car);
        }
    }

    pub fn remove(&mut self, cluster: ClusterId, car: u32) {
        if let Some(inside) = self.inside.get_mut(&cluster) {
            inside.retain(|&other| other != car);
        }
    }

    /// Отзывает разрешение вместе с выданными на тот же проезд.
    pub fn revoke(&mut self, car: &mut TrafficCar, crossing: &Arc<[PathId]>) {
        let id = car.id;
        car.grants.retain(|grant| {
            let stays = !Arc::ptr_eq(&grant.crossing, crossing);
            if !stays {
                self.remove(grant.cluster, id);
            }
            stays
        });
    }

    pub fn release_all(&mut self, car: &mut TrafficCar) {
        for grant in std::mem::take(&mut car.grants) {
            self.remove(grant.cluster, car.id);
        }
    }
}

/// Очередь к каждому перекрёстку: номера машин в потоке.
pub(super) type Queues = HashMap<ClusterId, Vec<usize>>;

/// Передняя машина стоит, не доехав до перекрёстка, и разрешения не имеет: ехать за ней некуда.
pub(super) fn is_leader_short_of_exit(car: &TrafficCar, others: &Others<'_>, clusters: &[ClusterId], distance: f64) -> bool {
    car.blocker.and_then(|body| others.get(body.car_id()?)).is_some_and(|leader| {
        leader.speed < 1.5
            && !leader.grants.iter().any(|grant| clusters.contains(&grant.cluster))
            && length2(leader.x - car.x, leader.y - car.y) < distance + car.half_length + leader.half_length
    })
}

/// Забывает разрешения на уже пройденные перекрёстки.
fn drop_passed_grants(streets: &Streets, car: &mut TrafficCar) {
    let mut grants = std::mem::take(&mut car.grants);
    grants.retain(|grant| {
        let Some(last) = car.index_of(grant.crossing[grant.crossing.len() - 1]) else { return false };
        let to_exit = -car.route_distance + car.half_length + 0.4;
        car.route[..=last].iter().fold(to_exit, |to_exit, &path| to_exit + streets.path(path).length) > 0.0
    });
    car.grants = grants;
}

/// Ближайший перекрёсток, разрешения на который ещё нет.
fn find_junction(streets: &Streets, car: &TrafficCar) -> Option<Junction> {
    let mut distance = -car.route_distance - car.half_length;
    for (entry, &path_id) in car.route.iter().enumerate() {
        let path = streets.path(path_id);
        let cluster =
            path.cluster.filter(|cluster| distance + path.length > 0.0 && !car.grants.iter().any(|grant| grant.cluster == *cluster));
        if let Some(cluster) = cluster {
            let (crossing, clusters) = collect_crossing(streets, car, entry);
            return Some(Junction {
                entry,
                cluster,
                clusters,
                distance,
                exit: car.route.get(entry + crossing.len()).copied(),
                crossing: crossing.into(),
                turn: path.turn(),
                is_red: false,
                line: distance,
                green_phase: None,
                priority: 0.0,
                is_full: false,
            });
        }
        distance += path.length;
    }
    None
}

/// Пути от въезда до полосы, где машина уже поместится целиком.
fn collect_crossing(streets: &Streets, car: &TrafficCar, entry: usize) -> (Vec<PathId>, Vec<ClusterId>) {
    let (mut crossing, mut clusters) = (vec![], vec![]);
    for (j, &piece_id) in car.route.iter().enumerate().skip(entry) {
        let piece = streets.path(piece_id);
        if let Some(cluster) = piece.cluster {
            if !clusters.contains(&cluster) {
                clusters.push(cluster);
            }
        } else if !piece.is_connector() {
            let Some(&next) = car.route.get(j + 1) else { break };
            let leads_back = || streets.path(next).cluster.is_some_and(|cluster| clusters.contains(&cluster));
            let is_short =
                piece.length < car.half_length * 2.0 + 2.5 || (piece.length < 25.0 && piece.stop_lines.is_empty() && leads_back());
            if !is_short {
                break;
            }
        }
        crossing.push(piece_id);
    }
    (crossing, clusters)
}

/// Возвращает разрешения, если машина застряла перед въездом, чтобы не держать остальных.
fn give_up_stalled_grants(streets: &Streets, car: &mut TrafficCar, others: &Others<'_>, crossers: &mut Crossers) {
    let is_entry = |path: &PathId| car.grants.iter().any(|grant| grant.crossing[0] == *path);
    let to_entry = -car.route_distance - car.half_length;
    let ahead = car.route.iter().take_while(|path| !is_entry(path));
    let to_entry = ahead.fold(to_entry, |to_entry, &path| to_entry + streets.path(path).length);
    let clusters: Vec<_> = car.grants.iter().map(|grant| grant.cluster).collect();
    if to_entry > -0.5 && (car.stopped_time > 2.5 || is_leader_short_of_exit(car, others, &clusters, to_entry)) {
        crossers.release_all(car);
    }
}

/// Находит стоп-линии перед перекрёстком и решает, горит ли машине красный.
fn read_lights(streets: &Streets, car: &TrafficCar, junction: &mut Junction, time: f64) {
    let mut base = -car.route_distance - car.half_length;
    let mut lines: Vec<(f64, f64)> = vec![];
    for &path in car.route.iter().take(junction.entry + 2) {
        let path = streets.path(path);
        let distances = path.stop_lines.iter().map(|line| (base + line.at, line.phase));
        lines.extend(
            distances
                .filter(|(distance, _)| *distance > -1.4 && *distance < junction.distance + 6.0 && *distance > junction.distance - 30.0),
        );
        base += path.length;
    }
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    let Some(&(farthest, _)) = lines.last() else { return };
    lines.retain(|(distance, _)| *distance > farthest - 14.0);
    let nearest = lines[0];
    junction.green_phase = Some(1.0 - nearest.1);
    junction.line = min(junction.distance, nearest.0);
    for (distance, phase) in lines {
        if (((phase - nearest.1) % 1.0 + 1.5) % 1.0 - 0.5).abs() > 0.1 {
            continue;
        }
        let light = light_at(time, phase);
        if light != Light::Green && (car.speed < 3.0 || can_stop(car, light, max(0.05, distance))) {
            junction.is_red = true;
        }
    }
}

/// Успеет ли машина встать за `distance` метров: на красный тормозит сильнее, чем на жёлтый.
fn can_stop(car: &TrafficCar, light: Light, distance: f64) -> bool {
    car.speed * car.speed <= 2.0 * light.braking() * distance
}

impl Light {
    /// С каким замедлением машина готова встать на такой свет.
    pub(super) fn braking(self) -> f64 {
        if self == Self::Red { 7.0 } else { 4.2 }
    }
}

/// Кто проезжает первым: кортеж, главная дорога, едущий прямо, давно ждущий.
fn crossing_priority(car: &TrafficCar, junction: &Junction, road_class: u8) -> f64 {
    let maneuver = if junction.turn.abs() < 0.5 {
        1.4
    } else if junction.turn < 0.0 {
        0.9
    } else {
        0.0
    };
    car.convoy.as_ref().map_or(0.0, |convoy| 99.0 - f64::from(convoy.place))
        + (4.0 - f64::from(road_class)) * 1.2
        + maneuver
        + min(9.0, car.junction_wait_time * 0.35)
        + car.color_seed * 0.2
}

/// Подводит машину к перекрёстку: достраивает маршрут и собирает сведения о ближайшем перекрёстке.
fn approach(context: &mut RouteContext<'_>, car: &mut TrafficCar, others: &Others<'_>, crossers: &mut Crossers, time: f64) {
    extend_route(context, car, 55.0 + car.speed * 3.0);
    let streets = &*context.streets;
    drop_passed_grants(streets, car);
    if !car.grants.is_empty()
        && car.speed < 0.3
        && car.stopped_time > 1.5
        && !car.is_in_motorcade()
        && !car.grants.iter().any(|grant| grant.crossing.contains(&car.path))
    {
        give_up_stalled_grants(streets, car, others, crossers);
    }
    car.next_junction = find_junction(streets, car).map(|mut junction| {
        let approach = junction.entry.checked_sub(1).map_or(junction.crossing[0], |index| car.route[index]);
        read_lights(streets, car, &mut junction, time);
        junction.priority = crossing_priority(car, &junction, streets.path_road(approach).class);
        junction
    });
}

/// Готовит машины к ближайшим перекрёсткам и отвечает, кто у какого ждёт.
pub(super) fn approach_junctions(
    context: &mut RouteContext<'_>,
    cars: &mut [TrafficCar],
    departed: &[TrafficCar],
    crossers: &mut Crossers,
    time: f64,
) -> Queues {
    let mut queues = Queues::new();
    for i in 0..cars.len() {
        let (car, others) = split(cars, departed, i);
        approach(context, car, &others, crossers, time);
        if let Some(junction) = &car.next_junction
            && junction.distance < (car.speed * car.speed) / 3.2 + 34.0
        {
            for &cluster in &junction.clusters {
                queues.entry(cluster).or_default().push(i);
            }
        }
    }
    queues
}

/// Между пересчётами расстояние до перекрёстка убывает само.
pub(super) fn coast_to_junctions(cars: &mut [TrafficCar], dt: f64) {
    for car in cars {
        if let Some(junction) = &mut car.next_junction {
            junction.distance -= car.speed * dt;
            junction.line -= car.speed * dt;
        }
    }
}
