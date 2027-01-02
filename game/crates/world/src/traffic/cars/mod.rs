//! Поток машин: полосы, перекрёстки, светофоры, обгоны, появление и исчезновение.

mod bodies;
mod braking;
mod car;
mod conflicts;
mod crosswalks;
mod detour;
mod driver;
mod flow;
mod junctions;
mod obstacles;
mod permits;
mod planner;
mod spawner;
#[cfg(test)]
mod tests;
mod tram_crossing;
mod walkers;

use std::collections::HashMap;
use std::sync::Arc;

use render::time_of_day::Sky;
use shared::city::{City, Road};
use shared::js::min;
use shared::math::length2;
use shared::random::Random;
use shared::traffic::TrafficSignals;

pub use self::bodies::{Body, BodyOwner};
pub use self::car::{
    BodyScale, CRUISE_SPEED, CarOptions, ConvoyRole, LaneChange, Navigation, NextArc, PlannedStop, SirenYield, StopKey, TrafficCar,
    Waiting, route_point,
};
use self::crosswalks::CrosswalkIndex;
use self::driver::Scene;
use self::flow::{BodyIndex, LaneChanges};
use self::junctions::{Crossers, approach_junctions, coast_to_junctions};
use self::permits::Permits;
pub(in crate::traffic) use self::planner::RouteContext;
use self::spawner::Spawner;
pub use self::walkers::StreetPerson;
use self::walkers::collect_walkers;
use super::models::VehicleKind;
use super::motorcade::{ConvoyGuide, Motorcade, MotorcadeNews};
use super::streets::{ArcId, PathId, Streets};
use super::trams::StreetTram;

/// Шаг потока не длиннее этого, большой кадр делится на несколько.
const LONGEST_STEP: f64 = 0.034;

/// Машина, которая стоит: на стоянке, в бою, после аварии, у другого игрока.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StandingCar {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub kind: VehicleKind,
    pub color_seed: f64,
    pub has_lights_on: bool,
    /// Нет: не рисуется и не мешает.
    pub is_present: bool,
    /// Общая машина боя: авария её не уносит.
    pub is_anchored: bool,
    pub number: Option<u32>,
    pub is_body_hidden: bool,
    pub speed: f64,
    pub scale: Option<BodyScale>,
}

/// Машина игрока.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerCar {
    pub x: f64,
    pub y: f64,
    /// Высота земли под ней.
    pub ground: f64,
    pub yaw: f64,
    pub speed: f64,
    pub side_speed: f64,
}

/// Откуда смотрит игрок.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Viewer {
    pub x: f64,
    pub y: f64,
    pub ground: f64,
    pub yaw: f64,
    pub eye_height: f64,
    /// Идёт по улице, и машинам надо его пропускать.
    pub is_walking: bool,
}

/// Город и люди вокруг потока в этот шаг.
pub struct StreetSurroundings<'a> {
    pub viewer: Viewer,
    pub player_car: Option<PlayerCar>,
    pub people: &'a [StreetPerson],
    /// Пассажиры, которые идут к трамваю или от него: x, y, z.
    pub tram_passengers: &'a [[f64; 3]],
    pub standing_cars: &'a [StandingCar],
    pub trams: &'a [StreetTram],
    /// Дороги рядом с игроком, где ездят машины.
    pub roads: &'a Arc<[usize]>,
    pub is_road_shut: &'a dyn Fn(&Road) -> bool,
    /// Доля от обычного числа машин: настройки и слабое железо.
    pub density: f64,
    /// Можно ли сейчас начаться кортежу.
    pub allows_motorcade: bool,
    pub sky: &'a Sky,
    /// Время светофоров.
    pub time: f64,
    /// Часы в миллисекундах: на появление машин в кадре отведено немного.
    pub clock: &'a mut dyn FnMut() -> f64,
    pub random: &'a mut dyn Random,
}

/// Остальные машины глазами одной из них.
pub(in crate::traffic) struct Others<'a> {
    before: &'a [TrafficCar],
    after: &'a [TrafficCar],
    /// Машины, которых уже нет, но кто-то ещё помнит их помехой.
    departed: &'a [TrafficCar],
}

impl<'a> Others<'a> {
    pub fn iter(&self) -> impl Iterator<Item = &'a TrafficCar> + use<'a> {
        self.before.iter().chain(self.after)
    }

    pub fn get(&self, id: u32) -> Option<&'a TrafficCar> {
        find(self.before, id).or_else(|| find(self.after, id)).or_else(|| find(self.departed, id))
    }

    /// Где запомненное тело сейчас: машины с тех пор проехали дальше.
    pub fn current(&self, body: &Body) -> Body {
        body.car_id().and_then(|id| self.get(id)?.body).unwrap_or(*body)
    }
}

/// Машины лежат по возрастанию номеров.
fn find(cars: &[TrafficCar], id: u32) -> Option<&TrafficCar> {
    cars.binary_search_by_key(&id, |car| car.id).ok().map(|index| &cars[index])
}

pub(in crate::traffic) fn split<'a>(
    cars: &'a mut [TrafficCar],
    departed: &'a [TrafficCar],
    index: usize,
) -> (&'a mut TrafficCar, Others<'a>) {
    let (before, rest) = cars.split_at_mut(index);
    let (car, after) = rest.split_first_mut().expect("номер машины в потоке");
    (car, Others { before, after, departed })
}

/// Поток машин вокруг игрока и кортеж в нём.
pub struct CarTraffic {
    pub streets: Streets,
    cars: Vec<TrafficCar>,
    departed: Vec<TrafficCar>,
    pub(in crate::traffic) crossers: Crossers,
    permits: Permits,
    lane_changes: LaneChanges,
    spawner: Spawner,
    crosswalks: CrosswalkIndex,
    motorcade: Motorcade,
    pub(in crate::traffic) guide: ConvoyGuide,
    arc_load: HashMap<ArcId, f64>,
    choose_model: fn(f64) -> VehicleKind,
    sim_time: f64,
    step_count: u64,
    last_count: usize,
}

impl CarTraffic {
    /// `choose_model` превращает случайное число в модель машины, в игре это `random_car_model`.
    pub fn new(city: Arc<City>, signals: &TrafficSignals, choose_model: fn(f64) -> VehicleKind) -> Self {
        Self {
            cars: vec![],
            departed: vec![],
            crossers: Crossers::default(),
            permits: Permits::default(),
            lane_changes: LaneChanges::default(),
            spawner: Spawner::new(&city),
            crosswalks: CrosswalkIndex::new(&city),
            motorcade: Motorcade::default(),
            guide: ConvoyGuide::new(&city),
            arc_load: HashMap::new(),
            choose_model,
            sim_time: 0.0,
            step_count: 0,
            last_count: 0,
            streets: Streets::new(city, signals),
        }
    }

    pub fn cars(&self) -> &[TrafficCar] {
        &self.cars
    }

    pub fn cars_mut(&mut self) -> &mut [TrafficCar] {
        &mut self.cars
    }

    pub fn car(&self, id: u32) -> Option<&TrafficCar> {
        find(&self.cars, id)
    }

    pub(in crate::traffic) fn car_mut(&mut self, id: u32) -> Option<&mut TrafficCar> {
        let index = self.cars.binary_search_by_key(&id, |car| car.id).ok()?;
        Some(&mut self.cars[index])
    }

    /// Машина, даже если её уже убрали, но кто-то ещё помнит её помехой.
    pub(in crate::traffic) fn car_or_departed(&self, id: u32) -> Option<&TrafficCar> {
        find(&self.cars, id).or_else(|| find(&self.departed, id))
    }

    pub(in crate::traffic) fn streets_and_cars(&mut self) -> (&Streets, &mut [TrafficCar]) {
        (&self.streets, &mut self.cars)
    }

    /// Сколько машин нужно вокруг игрока.
    pub fn wanted_count(&self) -> f64 {
        self.spawner.wanted
    }

    /// Улицы уже заполнены, новые машины появляются вдали.
    pub fn is_warm(&self) -> bool {
        self.spawner.is_warm
    }

    pub fn sim_time(&self) -> f64 {
        self.sim_time
    }

    pub fn motorcade(&self) -> &Motorcade {
        &self.motorcade
    }

    pub fn motorcade_mut(&mut self) -> &mut Motorcade {
        &mut self.motorcade
    }

    /// Новая машина на полосе, в поток её ставит [`Self::push`].
    pub fn build_car(&mut self, path: PathId, at: f64, options: CarOptions, random: &mut dyn Random) -> TrafficCar {
        TrafficCar::new(&mut self.streets, random, self.choose_model, path, at, options)
    }

    /// Ставит машину в поток и отвечает её номером.
    pub fn push(&mut self, car: TrafficCar) -> u32 {
        let id = car.id;
        let place = self.cars.partition_point(|other| other.id < id);
        self.cars.insert(place, car);
        id
    }

    pub fn remove(&mut self, index: usize) {
        let car = self.cars.remove(index);
        for grant in &car.grants {
            self.crossers.remove(grant.cluster, car.id);
        }
        let place = self.departed.partition_point(|other| other.id < car.id);
        self.departed.insert(place, car);
    }

    pub(in crate::traffic) fn remove_by_id(&mut self, id: u32) {
        if let Ok(index) = self.cars.binary_search_by_key(&id, |car| car.id) {
            self.remove(index);
        }
    }

    /// Убирает все машины, дальше улицы заполнятся заново.
    pub fn clear(&mut self) {
        self.cars.clear();
    }

    /// Забывает ушедшие машины, которых никто не помнит.
    fn forget_departed(&mut self) {
        if self.departed.is_empty() {
            return;
        }
        let remembered = |cars: &[TrafficCar], id: u32| {
            cars.iter().any(|car| [&car.blocker, &car.detour].into_iter().flatten().any(|body| body.is_car(id)))
        };
        let kept: Vec<bool> = self.departed.iter().map(|car| remembered(&self.cars, car.id)).collect();
        let mut kept = kept.into_iter();
        self.departed.retain(|_| kept.next().unwrap_or(false));
    }

    pub fn reset(&mut self) {
        self.crossers.clear();
        self.spawner.reset(self.sim_time);
    }

    /// Нет ли рядом с точкой машины: там собирается появиться трамвай.
    pub fn is_spot_free(&self, x: f64, y: f64) -> bool {
        !self.cars.iter().any(|car| length2(car.x - x, car.y - y) < 9.0 + car.bus_bonus())
    }

    /// Сколько метров трамваю до мешающей машины.
    pub fn tram_block_distance(&self, tram: &StreetTram) -> f64 {
        tram_crossing::block_distance(&self.streets, &self.cars, tram)
    }

    pub fn step(&mut self, dt: f64, around: &mut StreetSurroundings<'_>) -> MotorcadeNews {
        if self.last_count > 0 && self.cars.is_empty() {
            self.reset();
        }
        let mut news = MotorcadeNews::default();
        let mut remaining = dt;
        while remaining > 0.0001 {
            news.add(self.tick(min(remaining, LONGEST_STEP), around));
            remaining -= LONGEST_STEP;
        }
        self.last_count = self.cars.len();
        news
    }

    /// Считает, сколько машин на каждом направлении дороги.
    fn count_cars(&mut self) {
        self.arc_load.clear();
        for car in &mut self.cars {
            car.counted_at = self.sim_time;
            if let Some(arc) = car.arc {
                *self.arc_load.entry(arc).or_insert(0.0) += 1.0 + car.bus_bonus() * 0.4;
            }
        }
    }

    fn tick(&mut self, dt: f64, around: &mut StreetSurroundings<'_>) -> MotorcadeNews {
        self.sim_time += dt;
        self.step_count += 1;
        self.count_cars();
        self.update_demand(dt, around);
        let news = self.step_motorcade(dt, around);
        if self.spawner.has_field() {
            self.spawn_missing_cars(around);
        }
        let bodies = bodies::collect(&mut self.cars, around.standing_cars, around.player_car.as_ref(), around.trams);
        let index = BodyIndex::new(bodies);
        let crowd = collect_walkers(&mut self.crosswalks, around);
        let tram_doors = tram_crossing::open_door_zones(around.trams);
        if self.step_count & 1 == 1 {
            coast_to_junctions(&mut self.cars, dt);
        } else {
            self.lane_changes.plan(&mut self.streets, &mut self.cars, &self.departed, &index, self.sim_time);
            let context = &mut RouteContext {
                streets: &mut self.streets,
                arc_load: &self.arc_load,
                is_road_shut: around.is_road_shut,
                guide: &mut self.guide,
                random: around.random,
            };
            let queues = approach_junctions(context, &mut self.cars, &self.departed, &mut self.crossers, around.time);
            let yard = permits::Yard { streets: &self.streets, index: &index, trams: around.trams, sim_time: self.sim_time };
            self.permits.issue(&yard, &mut self.cars, &self.departed, &mut self.crossers, &queues);
        }
        let scene = Scene {
            streets: &self.streets,
            index: &index,
            crowd: &crowd,
            tram_doors: &tram_doors,
            trams: around.trams,
            is_snowy: around.sky.winter > 0.5,
            time: around.time,
            sim_time: self.sim_time,
            step_count: self.step_count,
        };
        for i in 0..self.cars.len() {
            let (car, others) = split(&mut self.cars, &self.departed, i);
            scene.drive(car, &others, &mut self.crossers, dt);
        }
        for car in &mut self.cars {
            car.advance(&self.streets, dt);
        }
        self.remove_far_cars(dt, around);
        self.forget_departed();
        news
    }
}
