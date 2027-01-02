//! Появление и исчезновение машин вокруг игрока.

use shared::city::{City, Road};
use shared::js::{clamp, cos, max, min, sin};
use shared::math::length2;
use shared::random::Random;

use super::car::{CRUISE_SPEED, CarOptions};
use super::flow::{random_direction, target_count};
use super::{CarTraffic, StreetSurroundings, TrafficCar, Viewer};
use crate::traffic::density::{Crowd, MAX_CARS, SpawnSampler, StreetActivity, crowd_factor};
use crate::traffic::models::VehicleKind;
use crate::traffic::streets::{CarPath, PathId, PathPoint, Streets};

const CAR_RADIUS: f64 = 430.0;
/// Сколько миллисекунд за шаг можно расставлять машины.
const SPAWN_BUDGET: f64 = 1.5;

pub(super) struct Spawner {
    sampler: SpawnSampler,
    activity: StreetActivity,
    pub wanted: f64,
    pub is_warm: bool,
    reset_time: f64,
}

impl Spawner {
    pub fn new(city: &City) -> Self {
        Self {
            sampler: SpawnSampler::new(CAR_RADIUS - 20.0, Some(190.0)),
            activity: StreetActivity::new(city),
            wanted: 0.0,
            is_warm: false,
            reset_time: 0.0,
        }
    }

    pub fn has_field(&self) -> bool {
        self.sampler.field().is_some()
    }

    pub fn reset(&mut self, sim_time: f64) {
        self.is_warm = false;
        self.sampler.reset();
        self.reset_time = sim_time;
    }
}

/// Видит ли игрок место: оно впереди него либо он высоко над улицей.
fn is_visible(viewer: &Viewer, x: f64, y: f64, distance: f64) -> bool {
    let (dx, dy) = (x - viewer.x, y - viewer.y);
    dx * sin(viewer.yaw) + dy * cos(viewer.yaw) > distance * 0.4 || (viewer.eye_height > 60.0 && distance < 260.0)
}

/// Ближайшая к точке отметка полосы, не у самых её краёв.
fn nearest_position(path: &CarPath, x: f64, y: f64) -> f64 {
    let (mut best, mut at) = (1e9, 0.0);
    let last = path.samples.len() as f64 - 1.0;
    for (i, sample) in path.samples.iter().enumerate() {
        let distance = length2(sample.x - x, sample.y - y);
        if distance < best {
            (best, at) = (distance, (i as f64 / last) * path.length);
        }
    }
    clamp(at, 2.5, path.length - 3.0)
}

/// Модель и цвет новой машины: изредка маршрутка или редкая модель.
fn choose_options(road: &Road, is_bus: bool, random: &mut dyn Random) -> CarOptions {
    let color_seed = random.unit();
    let plain = CarOptions { kind: None, color_seed: Some(color_seed), is_bus };
    if is_bus {
        return plain;
    }
    let special = |kind, color_seed| CarOptions { kind: Some(kind), color_seed: Some(color_seed), is_bus };
    let roll = random.unit();
    if (1..3).contains(&road.class) && roll < 0.035 {
        special(VehicleKind::Minibus, if color_seed < 0.6 { 0.05 } else { 0.97 })
    } else if (1..4).contains(&road.class) && roll < 0.05 {
        special(VehicleKind::UtilityTruck, 0.7 + color_seed * 0.2)
    } else if roll > 0.985 {
        let police = [VehicleKind::PoliceSedan, VehicleKind::PoliceVan, VehicleKind::PoliceCrossover];
        special(police[(random.unit() * 3.0) as usize], 0.3 * color_seed)
    } else {
        plain
    }
}

/// Свободно ли место: машина не появится в другой машине, трамвае, стоящей машине или перед носом у едущей.
fn is_spot_clear(around: &StreetSurroundings<'_>, cars: &[TrafficCar], spot: PathPoint, is_bus: bool) -> bool {
    let to_spot = |x: f64, y: f64| length2(x - spot.x, y - spot.y);
    let is_by_player = around.player_car.is_some_and(|car| {
        (car.ground - spot.height).abs() < 3.0 && to_spot(car.x, car.y) < 18.0 + length2(car.speed, car.side_speed) * 1.5
    });
    let is_by_car = |other: &TrafficCar| {
        let room = match (is_bus, other.is_bus) {
            (true, true) => 19.0,
            (false, false) => 9.0,
            _ => 15.0,
        };
        to_spot(other.x, other.y) < room && (other.z - spot.height).abs() < 3.0
    };
    let relative = |x: f64, y: f64| {
        let (dx, dy) = (x - spot.x, y - spot.y);
        (dx * spot.dx + dy * spot.dy, (dx * spot.dy - dy * spot.dx).abs())
    };
    let is_by_tram = || {
        around.trams.iter().filter_map(|tram| tram.place).flat_map(|place| place.sections).any(|section| {
            let (ahead, side) = relative(section.x, section.y);
            to_spot(section.x, section.y) < 13.0 || (ahead > 0.0 && ahead < 45.0 && side < 3.0)
        })
    };
    let ahead_in_lane = |x: f64, y: f64| {
        let (ahead, side) = relative(x, y);
        if side < 3.0 { ahead } else { 1000.0 }
    };
    let is_by_standing = || around.standing_cars.iter().any(|(_, car)| car.is_shown && (ahead_in_lane(car.x, car.y) - 14.0).abs() < 22.0);
    let comes_from_behind = |other: &TrafficCar| {
        let gap = ahead_in_lane(other.x, other.y);
        gap < 0.0 && gap > -(10.0 + other.half_length + other.speed * 2.6) && sin(other.yaw) * spot.dx + cos(other.yaw) * spot.dy > 0.6
    };
    !is_by_player && !cars.iter().any(is_by_car) && !is_by_tram() && !is_by_standing() && !cars.iter().any(comes_from_behind)
}

/// Скорость, с которой новая машина успеет остановиться перед концом полосы, стоп-линией и соседом.
fn safe_start_speed(streets: &Streets, cars: &[TrafficCar], car: &TrafficCar, path_id: PathId) -> f64 {
    let path = streets.path(path_id);
    let at = car.route_distance;
    let to_stop = |room: f64| (4.0 * max(0.0, room)).sqrt();
    let class = streets.path_road(path_id).class;
    let mut speed = min(CRUISE_SPEED[usize::from(class)] * 0.75, to_stop(path.length - at - 4.0));
    for line in path.stop_lines.iter().filter(|line| line.at > at) {
        speed = min(speed, to_stop(line.at - at - car.half_length - 1.0));
    }
    for other in cars.iter().filter(|other| other.path == path_id && other.at > at) {
        let room = max(0.0, other.at - at - other.half_length - car.half_length - 2.0);
        speed = min(speed, (other.speed * other.speed + 4.0 * room).sqrt());
    }
    speed
}

impl CarTraffic {
    /// Пересчитывает, сколько машин нужно вокруг игрока.
    pub(super) fn update_demand(&mut self, dt: f64, around: &mut StreetSurroundings<'_>) {
        let city = &self.streets.graph.city;
        let Spawner { sampler, activity, wanted, .. } = &mut self.spawner;
        let center = [around.viewer.x, around.viewer.y];
        sampler.step(dt, city, around.roads, center, around.clock, |road| activity.car_weight(city, road));
        *wanted = sampler
            .field()
            .map_or(0.0, |field| target_count(MAX_CARS, field.total * crowd_factor(Crowd::Cars, around.sky) * around.density, &self.cars));
    }

    /// Добавляет недостающие машины, пока хватает отведённого времени.
    pub(super) fn spawn_missing_cars(&mut self, around: &mut StreetSurroundings<'_>) {
        let wanted = self.spawner.wanted;
        let since_reset = self.sim_time - self.spawner.reset_time;
        let started = (around.clock)();
        let attempts = if self.spawner.is_warm { 4 } else { 60 };
        if since_reset > 0.3 || self.streets.graph.city.tram.is_empty() {
            for _ in 0..attempts {
                if self.cars.len() as f64 >= wanted || (around.clock)() - started >= SPAWN_BUDGET {
                    break;
                }
                if let Some(car) = self.try_build_car(around) {
                    self.push(car);
                }
            }
        }
        if self.cars.len() as f64 >= wanted * 0.8 || since_reset > 3.0 {
            self.spawner.is_warm = true;
        }
        if self.cars.is_empty() && wanted > 0.0 {
            self.spawner.is_warm = false;
        }
    }

    fn try_build_car(&mut self, around: &mut StreetSurroundings<'_>) -> Option<TrafficCar> {
        let spot = self.spawner.sampler.field()?.pick(around.random)?;
        let city = self.streets.graph.city.clone();
        let road = &city.roads[spot.road];
        if (around.is_road_shut)(road) || road.class > 3 {
            return None;
        }
        let viewer = around.viewer;
        let distance = length2(spot.x - viewer.x, spot.y - viewer.y);
        let closest = match self.spawner.is_warm {
            true if is_visible(&viewer, spot.x, spot.y, distance) => 300.0,
            true => 75.0,
            false => 5.0,
        };
        if distance < closest {
            return None;
        }
        let graph = &mut self.streets.graph;
        let edge = graph.road_edges(spot.road).find(|&edge| {
            let edge = graph.edge(edge);
            (edge.first..edge.last).contains(&spot.segment)
        })?;
        if graph.edge(edge).length < 16.0 {
            return None;
        }
        let preferred = random_direction(around.random);
        let arcs: Vec<_> = road.directions(preferred).map(|direction| graph.arc_of(edge, direction)).collect();
        let arc = arcs.into_iter().find(|&arc| !graph.is_dead_end(arc))?;
        let mut lane = (around.random.unit() * f64::from(graph.arc(arc).lane_count)) as i32;
        let is_bus = (1..3).contains(&road.class) && road.width > 8.0 && around.random.unit() < 0.11;
        if is_bus {
            lane = 0;
        }
        let lane = graph.rules_lane(arc).allowed_lane(lane, is_bus);
        let path_id = self.streets.lane(arc, lane);
        let path = self.streets.path(path_id);
        let is_by_motorcade = |car: &TrafficCar| car.is_in_motorcade() && length2(car.x - spot.x, car.y - spot.y) < 40.0;
        if path.cluster.is_some() || path.length < 8.0 || self.cars.iter().any(is_by_motorcade) {
            return None;
        }
        let at = nearest_position(path, spot.x, spot.y);
        if !is_spot_clear(around, &self.cars, path.at(at), is_bus) {
            return None;
        }
        let options = choose_options(road, is_bus, around.random);
        let mut car = self.build_car(path_id, at, options, around.random);
        car.speed = safe_start_speed(&self.streets, &self.cars, &car, path_id);
        Some(car)
    }

    /// Убирает далёкие, застрявшие и лишние машины, пока игрок их не видит.
    pub(super) fn remove_far_cars(&mut self, dt: f64, around: &mut StreetSurroundings<'_>) {
        let spare = if self.cars.iter().any(TrafficCar::is_in_motorcade) { 10.0 } else { 3.0 };
        let mut surplus = self.cars.len() as f64 - self.spawner.wanted - spare;
        let viewer = around.viewer;
        for index in (0..self.cars.len()).rev() {
            let car = &self.cars[index];
            if car.is_in_motorcade() {
                continue;
            }
            let distance = length2(car.x - viewer.x, car.y - viewer.y);
            let is_unseen = distance > 330.0 || (distance > 45.0 && !is_visible(&viewer, car.x, car.y, distance));
            let patience = if car.is_waiting_light { 70.0 } else { 32.0 };
            let is_gone = distance > CAR_RADIUS + 45.0
                || (around.is_road_shut)(self.streets.graph.road(car.road))
                || (is_unseen && (car.has_arrived || car.stopped_time > patience || (surplus > 0.0 && around.random.unit() < dt)));
            if is_gone {
                surplus -= 1.0;
                self.remove(index);
            }
        }
    }
}
