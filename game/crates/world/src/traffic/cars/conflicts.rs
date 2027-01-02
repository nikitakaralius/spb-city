//! Пересечения путей на перекрёстках и кто успеет проехать первым.

use std::collections::HashMap;

use shared::js::{cos, max, min, sin};

use super::TrafficCar;
use super::junctions::Junction;
use crate::traffic::streets::{CarPath, PathId, Streets};

/// Участок пути, где он близко к другому: от и до.
#[derive(Clone, Copy, Debug)]
struct Contact {
    first: f64,
    last: f64,
}

/// Сближение двух путей, в порядке их номеров.
type PathConflict = Option<[Contact; 2]>;

/// Время на `distance` метров при разгоне с `accel` до `max_speed`.
fn time_to_travel(distance: f64, speed: f64, accel: f64, max_speed: f64) -> f64 {
    let final_squared = speed * speed + 2.0 * accel * distance;
    if final_squared < max_speed * max_speed {
        (final_squared.sqrt() - speed) / accel
    } else if speed >= max_speed {
        distance / speed
    } else {
        (max_speed - speed) / accel + (distance - (max_speed * max_speed - speed * speed) / 2.0 / accel) / max_speed
    }
}

/// Где два пути сближаются, `None`: нигде.
fn find_conflict(first: &CarPath, second: &CarPath, has_bus: bool) -> PathConflict {
    let radius: f64 = if has_bus { 2.75 } else { 2.3 };
    let mut contacts: PathConflict = None;
    for (i, a) in first.samples.iter().enumerate() {
        for (j, b) in second.samples.iter().enumerate() {
            let (dx, dy) = (a.x - b.x, a.y - b.y);
            if dx * dx + dy * dy >= radius * radius || (a.height - b.height).abs() >= 2.0 {
                continue;
            }
            let nowhere = Contact { first: 1000.0, last: 0.0 };
            let contacts = contacts.get_or_insert([nowhere; 2]);
            for (contact, at) in contacts.iter_mut().zip([first.sample_distance(i), second.sample_distance(j)]) {
                contact.first = min(contact.first, at);
                contact.last = max(contact.last, at);
            }
        }
    }
    contacts
}

/// Задевает ли стоящая машина пути.
pub(super) fn is_car_on_paths(streets: &Streets, paths: &[PathId], car: &TrafficCar, radius_squared: f64) -> bool {
    let Some(body) = &car.body else { return false };
    paths.iter().flat_map(|&path| &streets.path(path).samples).filter(|sample| (sample.height - car.z).abs() < 2.0).any(|sample| {
        body.circles().iter().any(|circle| {
            let (dx, dy) = (circle[0] - sample.x, circle[1] - sample.y);
            dx * dx + dy * dy < radius_squared
        })
    })
}

/// Машина, которая хочет проехать перекрёсток.
#[derive(Clone, Copy)]
pub(super) struct Applicant<'a> {
    pub car: &'a TrafficCar,
    pub junction: &'a Junction,
    pub approach: Option<PathId>,
}

/// Машина, которая тоже едет через перекрёсток, и пути, которые ей остались.
#[derive(Clone, Copy)]
pub(super) struct Rival<'a> {
    pub car: &'a TrafficCar,
    pub paths: &'a [PathId],
    pub approach: Option<PathId>,
}

/// Пути, которые сближаются, и где именно.
struct Crossing {
    own: PathId,
    own_contact: Contact,
    other: PathId,
    other_contact: Contact,
}

/// Успеет ли машина проехать точку пересечения раньше другой или вслед за ней.
fn can_pass(streets: &Streets, applicant: Applicant<'_>, other: &TrafficCar, crossing: &Crossing) -> bool {
    let Applicant { car, junction, .. } = applicant;
    if other.is_in_motorcade() || (other.waiting.is_waiting() && other.speed < 1.0) {
        return false;
    }
    let sum_length = |sum: f64, path: &PathId| sum + streets.path(*path).length;
    let own_distance = junction.crossing.iter().take_while(|path| **path != crossing.own).fold(max(0.0, junction.distance), sum_length);
    let Some(start) = other.route_index() else { return false };
    let Some(ahead) = other.route[start..].iter().position(|path| *path == crossing.other) else { return false };
    let other_distance = other.route[start..start + ahead].iter().fold(-other.at, sum_length) - other.half_length;
    let (own, theirs) = (streets.path(crossing.own), streets.path(crossing.other));
    if own.arc == theirs.arc && own.lane == theirs.lane {
        return other.speed > 2.0
            && other.speed > car.speed - 3.0
            && own_distance + own.length - other_distance - theirs.length > other.half_length * 2.0 + 7.0;
    }
    let top_speed = if junction.turn.abs() > 0.5 { 5.0 } else { 7.0 };
    let own_leaves = time_to_travel(own_distance + crossing.own_contact.last + car.half_length * 2.0 + 3.5, car.speed, 1.3, top_speed);
    let other_comes = time_to_travel(max(0.0, other_distance + crossing.other_contact.first - 2.0), other.speed, 1.9, 14.0);
    if own_leaves + 2.2 < other_comes {
        return true;
    }
    let other_exit = max(0.0, other_distance + crossing.other_contact.last + other.half_length * 2.0 + 3.5);
    let own_entry = max(0.0, own_distance + crossing.own_contact.first - 2.0);
    other.speed > 3.0
        && time_to_travel(other_exit, other.speed, 0.4, other.speed + 1.0) + 1.2 < time_to_travel(own_entry, car.speed, 2.1, 14.0)
}

/// Сближения путей, каждая пара считается один раз.
#[derive(Default)]
pub(super) struct PathConflicts {
    known: HashMap<(PathId, PathId, bool), PathConflict>,
}

impl PathConflicts {
    fn between(&mut self, streets: &Streets, own: PathId, other: PathId, has_bus: bool) -> Option<Crossing> {
        if own == other {
            return None;
        }
        let (first, second) = (own.min(other), own.max(other));
        let conflict =
            self.known.entry((first, second, has_bus)).or_insert_with(|| find_conflict(streets.path(first), streets.path(second), has_bus));
        let [first_contact, second_contact] = (*conflict)?;
        let (own_contact, other_contact) = if own == first { (first_contact, second_contact) } else { (second_contact, first_contact) };
        Some(Crossing { own, own_contact, other, other_contact })
    }

    /// Мешает ли машине проехать перекрёсток другая.
    pub fn has_conflict(&mut self, streets: &Streets, applicant: Applicant<'_>, rival: Rival<'_>) -> bool {
        let Applicant { car, junction, approach } = applicant;
        let other = rival.car;
        let shares_approach = rival.approach == approach;
        let arc_of = |path: PathId| streets.path(path).arc;
        let leaves_ahead = approach.is_some_and(|approach| rival.approach.is_some_and(|other| arc_of(other) == arc_of(approach)))
            && other.speed > 1.5
            && other.speed > car.speed - 2.0
            && cos(other.yaw - car.yaw) > 0.6
            && (other.x - car.x) * sin(car.yaw) + (other.y - car.y) * cos(car.yaw) > car.half_length + other.half_length + 4.0;
        if leaves_ahead {
            return false;
        }
        let origin = |path: PathId| streets.path(path).connector.map(|connector| connector.from);
        let has_bus = car.is_bus || other.is_bus;
        rival.paths.iter().any(|&other_path| {
            let passed = if other_path == other.path { other.at - other.half_length - 1.2 } else { -9.0 };
            junction.crossing.iter().any(|&own_path| {
                let from = origin(own_path);
                if shares_approach && from.is_some() && from == origin(other_path) {
                    return false;
                }
                self.between(streets, own_path, other_path, has_bus).is_some_and(|crossing| {
                    crossing.other_contact.last >= passed && (shares_approach || !can_pass(streets, applicant, other, &crossing))
                })
            })
        })
    }
}
