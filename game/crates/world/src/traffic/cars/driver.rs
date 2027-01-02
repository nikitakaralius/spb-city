//! Водитель: раз в два шага решает, с каким ускорением ехать.

use shared::city::hash01;
use shared::js::{clamp, cos, max, min, sin};

use super::braking::junction_braking;
use super::car::{CRUISE_SPEED, PlannedStop, StopKey};
use super::detour::plan_detour;
use super::flow::BodyIndex;
use super::junctions::Crossers;
use super::obstacles::{obstacle_acceleration, stop_acceleration};
use super::tram_crossing::TramDoorZone;
use super::walkers::StreetCrowd;
use super::{Others, TrafficCar};
use crate::traffic::lanes::lane_offset;
use crate::traffic::models::VehicleKind;
use crate::traffic::streets::Streets;
use crate::traffic::trams::StreetTram;

/// Тормозить рано.
pub(super) const NO_LIMIT: f64 = 99.0;

/// Улица в этот шаг, одинаковая для всех водителей.
pub(super) struct Scene<'a> {
    pub streets: &'a Streets,
    pub index: &'a BodyIndex,
    pub crowd: &'a StreetCrowd,
    pub tram_doors: &'a [TramDoorZone],
    pub trams: &'a [StreetTram],
    pub is_snowy: bool,
    pub time: f64,
    pub sim_time: f64,
    pub step_count: u64,
}

/// Как быстро машина хочет ехать в этот шаг и как далеко смотрит.
pub(super) struct Pace {
    pub is_motorcade: bool,
    /// Ускорение на пустой дороге.
    pub free: f64,
    pub strongest: f64,
    pub range: f64,
}

impl Pace {
    fn new(scene: &Scene<'_>, car: &TrafficCar) -> Self {
        let strongest = match car {
            _ if car.is_in_motorcade() => 3.4,
            _ if car.is_bus => 1.7,
            _ => 2.3,
        };
        let desired = match &car.convoy {
            Some(convoy) => convoy.speed * if convoy.place == 0 { 1.0 } else { 1.2 },
            None => {
                let class = scene.streets.graph.road(car.road).class;
                let hurry = if car.siren_yield.is_some_and(|siren| siren.drives_on) { 1.5 } else { 1.0 };
                min(99.0, CRUISE_SPEED[usize::from(class)] * car.speed_factor * hurry) * if scene.is_snowy { 0.82 } else { 1.0 }
            }
        };
        let share = car.speed / max(0.1, desired);
        Self {
            is_motorcade: car.is_in_motorcade(),
            free: max(-2.0, strongest * (1.0 - shared::js::pow(share, 4.0))),
            strongest,
            range: min(66.0, 8.0 + car.speed * 1.6 + (car.speed * car.speed) / 4.4),
        }
    }
}

/// Торможение перед поворотами маршрута.
fn bend_acceleration(streets: &Streets, car: &TrafficCar, range: f64) -> f64 {
    let mut accel = NO_LIMIT;
    let mut base = -car.route_distance;
    for &path in &car.route {
        let path = streets.path(path);
        let (lead, passed) = if path.is_connector() { (1.5, -3.5) } else { (3.0, -6.0) };
        for limit in &path.speed_limits {
            let gap = base + limit.at - lead;
            if gap < passed {
                continue;
            }
            if car.speed > limit.speed {
                let braking = (car.speed * car.speed - limit.speed * limit.speed) / (2.0 * max(0.5, gap));
                if gap <= 0.0 {
                    accel = min(accel, -2.6);
                } else if braking > 1.3 {
                    accel = min(accel, -braking);
                }
            } else if gap <= 0.0 {
                accel = min(accel, (limit.speed - car.speed) * 1.6);
            }
        }
        base += path.length;
        if base > range {
            break;
        }
    }
    accel
}

/// Не проезжает мимо открытых дверей трамвая.
fn tram_door_acceleration(car: &TrafficCar, pace: &Pace, zones: &[TramDoorZone]) -> f64 {
    zones.iter().fold(NO_LIMIT, |accel, zone| {
        let [hx, hy] = zone.heading;
        let (dx, dy) = (car.x - zone.x, car.y - zone.y);
        let (along, side) = (dx * hx + dy * hy, dx * hy - dy * hx);
        let is_behind = side > 1.4
            && side < 9.0
            && along < -car.half_length
            && along > -car.half_length - 26.0
            && sin(car.yaw) * hx + cos(car.yaw) * hy > 0.7;
        let gap = -along - car.half_length;
        if is_behind && (car.speed * car.speed < 2.0 * 5.5 * gap || gap < 3.0) {
            min(accel, stop_acceleration(car, pace, gap, 0.6))
        } else {
            accel
        }
    })
}

/// Торможение перед концом маршрута, который некуда продолжить.
fn route_end_acceleration(streets: &Streets, car: &TrafficCar, pace: &Pace) -> f64 {
    let remaining = car.route.iter().fold(-car.route_distance - car.half_length, |sum, &path| sum + streets.path(path).length);
    stop_acceleration(car, pace, remaining - 0.6, 0.5)
}

/// Прижимается к краю перед кортежем и стоит, если не посреди перекрёстка.
fn siren_acceleration(streets: &Streets, car: &mut TrafficCar, crossers: &mut Crossers) -> f64 {
    let Some(siren) = car.siren_yield else { return NO_LIMIT };
    let path = streets.path(car.path);
    let place = |index: Option<usize>| index.map_or(-1, |index| index as i64);
    let is_entering = path.length - car.at < car.half_length + 3.0
        && car.grants.iter().any(|grant| place(car.index_of(grant.crossing[0])) <= place(car.route_index()) + 1);
    if siren.drives_on || path.cluster.is_some() || is_entering {
        return NO_LIMIT;
    }
    crossers.release_all(car);
    if (car.target_shift - car.side_shift).abs() > 0.15 { (3.2 - car.speed) * 1.4 } else { -2.6 }
}

/// Назначает остановку впереди: автобусу любую, маршрутке часть из них.
fn find_bus_stop(streets: &Streets, car: &mut TrafficCar) {
    let mut base = 0.0;
    for &path_id in &car.route {
        let path = streets.path(path_id);
        for &at in &path.bus_stops {
            let ahead = base + at - car.route_distance - car.half_length;
            let key = StopKey { path: path_id, at };
            if ahead > 6.0 && ahead < 70.0 && car.last_stop != Some(key) && (car.is_bus || hash01(at * 9.0, f64::from(car.id)) < 0.4) {
                let road = streets.graph.road(path.road);
                let offset = lane_offset(road, streets.graph.arc(path.arc).direction, 0.0);
                let side_shift = clamp(road.width / 2.0 - 1.55 - offset.abs(), 0.0, 2.1);
                car.bus_stop = Some(PlannedStop { distance: base + at - car.half_length, side_shift, key });
                car.dwell_time = 0.0;
                return;
            }
        }
        base += path.length;
    }
}

/// Едет ли рядом сзади машина, которую надо пропустить, отъезжая от остановки.
fn is_passed_from_behind(car: &TrafficCar, others: &Others<'_>) -> bool {
    others.iter().any(|other| {
        let (dx, dy) = (other.x - car.x, other.y - car.y);
        let ahead = dx * sin(car.yaw) + dy * cos(car.yaw);
        let side = dx * cos(car.yaw) - dy * sin(car.yaw);
        other.speed >= 1.5 && ahead < car.half_length && ahead > -22.0 && side < 1.0 && side > -3.6 && cos(other.yaw - car.yaw) > 0.7
    })
}

/// Подъезд к остановке, стоянка на ней и отъезд.
fn bus_stop_acceleration(car: &mut TrafficCar, others: &Others<'_>, stop: PlannedStop, mut accel: f64, pace: &Pace, dt: f64) -> f64 {
    let to_stop = stop.distance - car.route_distance;
    if car.dwell_time == 0.0 {
        if to_stop < 0.9 && car.speed < 0.25 {
            car.dwell_time = if car.is_bus { 7.0 + car.color_seed * 4.0 } else { 3.0 + car.color_seed * 2.0 };
        } else if to_stop > -1.0 {
            accel = min(accel, stop_acceleration(car, pace, to_stop + 0.35, 0.3));
        }
    } else if car.dwell_time > 0.0 {
        accel = -3.0;
        car.dwell_time -= dt * 2.0;
        if car.dwell_time <= 0.0 {
            car.depart_delays += 1;
            if car.depart_delays < 5 && is_passed_from_behind(car, others) {
                car.dwell_time = 1.2;
            } else {
                car.dwell_time = -1.0;
                car.depart_delays = 0;
            }
        }
    }
    if to_stop < -24.0 || (car.dwell_time == 0.0 && to_stop < -2.0) {
        car.last_stop = Some(stop.key);
        car.bus_stop = None;
    }
    accel
}

/// Доводит скорость до решения: ускорение меняется плавно, резкое торможение срабатывает сразу.
fn apply_acceleration(car: &mut TrafficCar, decided: f64, dt: f64) {
    let accel = clamp(decided, -7.5, 2.4);
    let easing = if car.acceleration < 0.0 { 14.0 } else { 4.0 };
    car.acceleration += clamp(accel - car.acceleration, -26.0 * dt, easing * dt);
    if accel < -3.0 {
        car.acceleration = min(car.acceleration, accel * 0.8);
    }
    car.speed += car.acceleration * dt;
    if car.speed < 0.02 && accel <= 0.05 {
        car.speed = 0.0;
        car.acceleration = min(0.0, car.acceleration);
    }
    car.speed = max(0.0, car.speed);
}

impl Scene<'_> {
    fn decide(&self, car: &mut TrafficCar, others: &Others<'_>, pace: &Pace, crossers: &mut Crossers, dt: f64) -> f64 {
        car.blocker = None;
        let mut accel = min(pace.free, bend_acceleration(self.streets, car, pace.range));
        accel = obstacle_acceleration(self, car, others, accel, pace);
        if !pace.is_motorcade {
            if car.lane_change.is_none() && (car.detour.is_some() || (car.blocker.is_some() && car.speed < 9.0)) {
                plan_detour(self, car, others);
            }
            accel = min(accel, tram_door_acceleration(car, pace, self.tram_doors));
        }
        car.is_waiting_light = false;
        if car.is_route_final {
            accel = min(accel, route_end_acceleration(self.streets, car, pace));
        }
        accel = min(accel, junction_braking(self, car, pace, crossers));
        if (car.is_bus || car.kind == VehicleKind::Minibus) && !pace.is_motorcade {
            if car.bus_stop.is_none() {
                find_bus_stop(self.streets, car);
            }
            if let Some(stop) = car.bus_stop {
                accel = bus_stop_acceleration(car, others, stop, accel, pace, dt);
            }
        }
        min(accel, siren_acceleration(self.streets, car, crossers))
    }

    pub fn drive(&self, car: &mut TrafficCar, others: &Others<'_>, crossers: &mut Crossers, dt: f64) {
        let pace = Pace::new(self, car);
        let is_our_turn = (self.step_count + u64::from(car.id)) & 1 == 0 || pace.is_motorcade;
        let decided = match car.decided_acceleration {
            Some(decided) if !is_our_turn => decided,
            _ => self.decide(car, others, &pace, crossers, dt),
        };
        car.decided_acceleration = Some(decided);
        apply_acceleration(car, decided, dt);
    }
}
