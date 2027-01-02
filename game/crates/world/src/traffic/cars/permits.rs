//! Разрешения на проезд перекрёстков: по старшинству и только тем, кто никому не помешает.

use std::sync::Arc;

use shared::js::{cos, max, min};
use shared::math::length2;

use super::conflicts::{Applicant, PathConflicts, Rival, is_car_on_paths};
use super::flow::BodyIndex;
use super::junctions::{Crossers, Grant, Junction, Queues, is_leader_short_of_exit};
use super::tram_crossing::find_crossing_tram;
use super::{Others, TrafficCar, Waiting, find, split};
use crate::traffic::streets::{PathId, Streets};
use crate::traffic::trams::StreetTram;

/// Улица в момент раздачи разрешений.
pub(super) struct Yard<'a> {
    pub streets: &'a Streets,
    pub index: &'a BodyIndex,
    pub trams: &'a [StreetTram],
    pub sim_time: f64,
}

/// Стоит ли машина в очереди за `target`: тогда ждать её самой нельзя, иначе встанут обе.
fn is_queued_behind(cars: &[TrafficCar], departed: &[TrafficCar], car: &TrafficCar, target: u32) -> bool {
    let mut current = Some(car);
    for _ in 0..8 {
        let Some(car) = current.filter(|car| car.speed < 0.3 && car.stopped_time > 1.5) else { return false };
        let Some(blocker) = car.blocker.and_then(|body| body.car_id()) else { return false };
        if blocker == target {
            return true;
        }
        current = find(cars, blocker).or_else(|| find(departed, blocker));
    }
    false
}

/// Какие пути перекрёстка машине ещё предстоит проехать.
fn remaining_paths<'a>(car: &TrafficCar, grant: &'a Grant) -> &'a [PathId] {
    let in_route = grant.crossing.iter().position(|path| car.route.contains(path)).unwrap_or(grant.crossing.len());
    let current = grant.crossing.iter().position(|path| *path == car.path).unwrap_or(0);
    &grant.crossing[in_route.max(current)..]
}

/// Хватит ли машине места за перекрёстком, чтобы не встать на нём.
fn has_room_after(streets: &Streets, car: &TrafficCar, exit: PathId, cars: &[TrafficCar]) -> bool {
    let mut free = streets.path(exit).length;
    let mut claimed = 0.0;
    for other in cars.iter().filter(|other| other.id != car.id) {
        if other.path == exit {
            free = min(free, other.at - other.half_length + min(14.0, other.speed * 1.6));
        } else {
            for _ in other.grants.iter().filter(|grant| grant.exit == Some(exit)) {
                claimed += other.half_length * 2.0 + 2.0;
            }
        }
    }
    free - claimed >= car.half_length * 2.0 + 1.6
}

/// Стоящая машина поперёк пути через перекрёсток.
fn find_body_in_the_way(streets: &Streets, car: &TrafficCar, junction: &Junction, cars: &[TrafficCar]) -> Option<u32> {
    let [x, y] = streets.graph.cluster(junction.cluster).at;
    let is_in_the_way = |other: &&TrafficCar| {
        let waits_for_us =
            car.stopped_time > 7.0 && other.blocker.is_some_and(|blocker| blocker.is_car(car.id)) && other.stopped_time > 5.0;
        let width = car.half_width + other.half_width;
        other.id != car.id
            && other.speed <= 1.0
            && length2(other.x - x, other.y - y) <= 60.0
            && cos(other.yaw - car.yaw) <= 0.5
            && !waits_for_us
            && is_car_on_paths(streets, &junction.crossing, other, width * width)
    };
    cars.iter().find(is_in_the_way).map(|other| other.id)
}

/// Кортеж отбирает разрешение у машины, которая ещё не въехала и успеет остановиться.
fn can_take_over(streets: &Streets, other: &TrafficCar, grant: &Grant) -> bool {
    if grant.crossing.contains(&other.path) {
        return false;
    }
    let start = other.route_index().unwrap_or(0);
    let Some(ahead) = other.route[start..].iter().position(|path| *path == grant.crossing[0]) else { return false };
    if start + ahead == 0 {
        return false;
    }
    let to_path = -other.at - other.half_length;
    let gap = other.route[start..start + ahead].iter().fold(to_path, |gap, &path| gap + streets.path(path).length);
    other.speed * other.speed < 8.0 * max(0.2, gap)
}

#[derive(Default)]
pub(super) struct Permits {
    conflicts: PathConflicts,
}

impl Permits {
    /// Машина, которая уже получила разрешение и ещё мешает.
    fn find_rival_inside(
        &mut self,
        yard: &Yard<'_>,
        cars: &mut [TrafficCar],
        departed: &[TrafficCar],
        crossers: &mut Crossers,
        applicant: &Request,
    ) -> Option<u32> {
        let &Request { index, ref junction, approach } = applicant;
        let id = cars[index].id;
        let (is_motorcade, is_jammed) = (cars[index].is_in_motorcade(), cars[index].is_jammed);
        for &cluster in &junction.clusters {
            for other_id in crossers.at(cluster).to_vec() {
                let other_index = cars.binary_search_by_key(&other_id, |car| car.id).ok();
                let Some(other_index) = other_index.filter(|&index| cars[index].counted_at == yard.sim_time) else {
                    crossers.remove(cluster, other_id);
                    continue;
                };
                if other_id == id {
                    continue;
                }
                let other = &cars[other_index];
                let Some(grant) = other.grants.iter().find(|grant| grant.cluster == cluster) else { continue };
                if is_jammed && other.is_in_motorcade() {
                    continue;
                }
                if is_motorcade && can_take_over(yard.streets, other, grant) {
                    let crossing = grant.crossing.clone();
                    crossers.revoke(&mut cars[other_index], &crossing);
                    continue;
                }
                let is_pushed_aside =
                    (is_motorcade || is_jammed) && (other.is_in_motorcade() || (other.speed < 0.3 && other.stopped_time > 1.2));
                if is_pushed_aside || is_queued_behind(cars, departed, other, id) {
                    continue;
                }
                let rival = Rival { car: other, paths: remaining_paths(other, grant), approach: grant.approach };
                let applicant = Applicant { car: &cars[index], junction, approach };
                if self.conflicts.has_conflict(yard.streets, applicant, rival) {
                    return Some(other_id);
                }
            }
        }
        None
    }

    /// Ждущая машина, у которой старшинство выше и которая вот-вот поедет наперерез.
    fn find_senior(&mut self, yard: &Yard<'_>, cars: &[TrafficCar], request: &Request, queues: &Queues) -> Option<u32> {
        let &Request { index, ref junction, approach } = request;
        let car = &cars[index];
        let crossing_length = junction.crossing.iter().fold(0.0, |sum, &path| sum + yard.streets.path(path).length);
        let crossing_time = (max(0.0, junction.distance) + crossing_length + car.half_length * 2.0) / max(4.0, car.speed);
        let mut senior = None;
        for cluster in &junction.clusters {
            for &rival_index in queues.get(cluster).into_iter().flatten() {
                let rival = &cars[rival_index];
                let Some(theirs) = rival.next_junction.as_ref().filter(|_| rival_index != index) else { continue };
                if theirs.is_red
                    || theirs.is_full
                    || theirs.priority <= junction.priority
                    || rival.grants.iter().any(|grant| grant.cluster == *cluster)
                    || max(0.0, theirs.distance) / max(3.5, rival.speed) > crossing_time + 0.7
                    || (rival.speed < 1.0 && rival.waiting.is_waiting())
                {
                    continue;
                }
                let their_approach = theirs.entry.checked_sub(1).map(|index| rival.route[index]);
                let other = Rival { car: rival, paths: &theirs.crossing, approach: their_approach };
                if self.conflicts.has_conflict(yard.streets, Applicant { car, junction, approach }, other) {
                    senior = Some(rival.id);
                    break;
                }
            }
        }
        senior
    }

    /// Проверяет препятствия по очереди и отвечает первым найденным.
    fn find_obstacle(
        &mut self,
        yard: &Yard<'_>,
        cars: &mut [TrafficCar],
        departed: &[TrafficCar],
        crossers: &mut Crossers,
        request: &Request,
        queues: &Queues,
    ) -> Waiting {
        if let Some(rival) = self.find_rival_inside(yard, cars, departed, crossers, request) {
            return Waiting::Busy(rival);
        }
        let Request { index, junction, approach } = request;
        let car = &cars[*index];
        if car.is_in_motorcade() {
            return Waiting::No;
        }
        if !car.is_jammed {
            if yard.index.is_blocked(yard.streets, car, junction)
                || junction.exit.is_some_and(|exit| !has_room_after(yard.streets, car, exit, cars))
            {
                return Waiting::Full;
            }
            if let Some(senior) = self.find_senior(yard, cars, request, queues) {
                return Waiting::Yield(senior);
            }
        }
        if let Some(body) = find_body_in_the_way(yard.streets, car, junction, cars) {
            return Waiting::Body(body);
        }
        find_crossing_tram(yard.streets, car, junction, *approach, yard.trams).map_or(Waiting::No, Waiting::Tram)
    }

    /// Раздаёт разрешения всем, кто подъехал к перекрёсткам.
    pub fn issue(&mut self, yard: &Yard<'_>, cars: &mut [TrafficCar], departed: &[TrafficCar], crossers: &mut Crossers, queues: &Queues) {
        let priority = |car: &TrafficCar| car.next_junction.as_ref().map(|junction| junction.priority);
        let mut queued: Vec<(f64, usize)> = cars.iter().enumerate().filter_map(|(index, car)| Some((priority(car)?, index))).collect();
        queued.sort_by(|first, second| second.0.total_cmp(&first.0));
        for (_, index) in queued {
            let (car, others) = split(cars, departed, index);
            let Some(junction) = car.next_junction.clone() else { continue };
            if let Some(reason) = reason_not_to_ask(car, &others, &junction) {
                car.waiting = reason;
                continue;
            }
            let approach = junction.entry.checked_sub(1).map(|entry| car.route[entry]);
            let request = Request { index, junction, approach };
            let waiting = self.find_obstacle(yard, cars, departed, crossers, &request, queues);
            let car = &mut cars[index];
            car.waiting = waiting;
            if !waiting.is_waiting() {
                request.grant(car, crossers);
            } else if let Some(junction) = &mut car.next_junction {
                junction.is_full |= waiting == Waiting::Full;
            }
        }
    }
}

/// Машине ещё рано или незачем просить проезд.
fn reason_not_to_ask(car: &TrafficCar, others: &Others<'_>, junction: &Junction) -> Option<Waiting> {
    if car.is_in_motorcade() {
        return None;
    }
    if (junction.is_red && !car.is_jammed) || junction.line > (car.speed * car.speed) / 3.4 + 9.0 {
        return Some(Waiting::Red);
    }
    is_leader_short_of_exit(car, others, &junction.clusters, junction.distance).then_some(Waiting::BehindLeader)
}

/// Просьба проехать перекрёсток.
struct Request {
    index: usize,
    junction: Junction,
    approach: Option<PathId>,
}

impl Request {
    fn grant(self, car: &mut TrafficCar, crossers: &mut Crossers) {
        for cluster in self.junction.clusters {
            crossers.add(cluster, car.id);
            car.grants.push(Grant {
                cluster,
                crossing: Arc::clone(&self.junction.crossing),
                approach: self.approach,
                exit: self.junction.exit,
            });
        }
        car.next_junction = None;
    }
}
