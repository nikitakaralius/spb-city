//! Где и сколько машин и прохожих: населённость улиц и случайные места появления.

use std::collections::HashMap;
use std::sync::Arc;

use render::time_of_day::Sky;
use shared::city::{City, Road};
use shared::js::{self, max, min};
use shared::math::length2;
use shared::random::Random;
use shared::traffic::{CityUsage, TileUsage, road_mid_point};

use crate::people::crowd::person::YardPath;

use super::lanes::lanes_per_direction;

pub const MAX_CARS: f64 = 80.0;
pub const MAX_WALKERS: f64 = 110.0;

const METERS_PER_CAR: [f64; 4] = [150.0, 150.0, 190.0, 480.0];
const METERS_PER_WALKER: [f64; 5] = [400.0, 58.0, 70.0, 125.0, 42.0];

const BUSY_STREETS: [(&str, f64); 12] = [
    ("Невский проспект", 2.5),
    ("Малая Садовая улица", 2.4),
    ("Большая Конюшенная улица", 1.5),
    ("улица Рубинштейна", 1.8),
    ("Садовая улица", 1.3),
    ("Большой проспект П.С.", 1.4),
    ("Дворцовая площадь", 1.5),
    ("Владимирский проспект", 1.4),
    ("Литейный проспект", 1.3),
    ("Лиговский проспект", 1.3),
    ("Думская улица", 1.5),
    ("Каменноостровский проспект", 1.25),
];

/// Кого становится меньше ночью и в непогоду.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crowd {
    Walkers,
    Cars,
}

/// Во сколько раз меньше на улицах людей или машин при таком небе.
pub fn crowd_factor(crowd: Crowd, sky: &Sky) -> f64 {
    const NIGHT: f64 = 0.27;
    let (snow, wet) = match crowd {
        Crowd::Walkers => (0.62, 0.5),
        Crowd::Cars => (0.85, 0.9),
    };
    (1.0 - (1.0 - NIGHT) * min(1.0, sky.night))
        * (1.0 - (1.0 - snow) * min(1.0, sky.winter))
        * (1.0 - (1.0 - wet) * min(1.0, sky.wetness * 1.6))
}

#[derive(Clone, Copy, Debug)]
struct Activity {
    busyness: f64,
    boost: f64,
    embankment: f64,
    industrial: f64,
}

fn busyness(mix: &TileUsage) -> f64 {
    max(0.035, min(1.0, mix.density / 1.5)) * (0.62 + 0.38 * min(1.0, mix.center * 1.25)) * (1.0 - 0.86 * min(1.0, mix.industrial * 1.5))
}

/// Оживлённость улиц, считается один раз на дорогу.
pub struct StreetActivity {
    usage: CityUsage,
    roads: HashMap<usize, Activity>,
    yards: HashMap<u64, f64>,
}

impl StreetActivity {
    pub fn new(city: &City) -> Self {
        Self { usage: CityUsage::new(city), roads: HashMap::new(), yards: HashMap::new() }
    }

    fn of(&mut self, city: &City, road: &Road) -> Activity {
        let usage = &self.usage;
        *self.roads.entry(road.index).or_insert_with(|| {
            let [x, y] = road_mid_point(road);
            let name = road.name_index.checked_sub(1).map_or("", |index| &city.names[index]);
            let mix = usage.around(x, y);
            Activity {
                busyness: busyness(&mix),
                boost: BUSY_STREETS.iter().find(|(street, _)| *street == name).map_or(1.0, |(_, boost)| *boost),
                embankment: if name.to_lowercase().contains("набережная") { 0.42 } else { 1.0 },
                industrial: mix.industrial,
            }
        })
    }

    /// Машин на метр дороги.
    pub fn car_weight(&mut self, city: &City, road: &Road) -> f64 {
        let activity = self.of(city, road);
        let lanes = f64::from(lanes_per_direction(road)) * if road.is_one_way { 1.0 } else { 2.0 };
        (lanes / METERS_PER_CAR[usize::from(road.class)])
            * (0.55 + 0.45 * min(1.0, activity.busyness * 1.3))
            * (1.0 - 0.5 * min(1.0, activity.industrial * 1.4))
    }

    /// Прохожих на метр дорожки двора. Помнит её по номеру.
    pub fn yard_weight(&mut self, yard: &YardPath) -> f64 {
        if let Some(weight) = self.yards.get(&yard.number) {
            return *weight;
        }
        let [x, y] = road_mid_point(&yard.road);
        let mix = self.usage.around(x, y);
        let weight = (2.0 / METERS_PER_WALKER[4]) * max(0.2, min(0.34, busyness(&mix)));
        self.yards.insert(yard.number, weight);
        weight
    }

    /// Прохожих на метр дороги.
    pub fn walker_weight(&mut self, city: &City, road: &Road) -> f64 {
        if !(1..=4).contains(&road.class) {
            return 0.0;
        }
        let activity = self.of(city, road);
        let weight = 2.0 / METERS_PER_WALKER[usize::from(road.class)];
        if road.class == 4 {
            return weight * max(0.2, min(0.34, activity.busyness));
        }
        weight * max(activity.busyness, if activity.industrial < 0.35 { 0.3 } else { 0.0 }) * activity.boost * activity.embankment
    }
}

/// Кусок дороги до 16 метров, где кто-то может появиться.
#[derive(Clone, Copy, Debug)]
struct SpawnPiece {
    road: usize,
    segment: usize,
    /// Сумма весов вместе с этим куском.
    total: f64,
    along: f64,
    length: f64,
    start: [f64; 2],
    step: [f64; 2],
}

/// Выпавшее место появления.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpawnSpot {
    pub road: usize,
    pub segment: usize,
    /// Расстояние от начала отрезка.
    pub along: f64,
    pub x: f64,
    pub y: f64,
}

/// Таблица мест появления вокруг точки.
#[derive(Clone, Debug, Default)]
pub struct SpawnField {
    pub total: f64,
    pieces: Vec<SpawnPiece>,
    /// Дворы вокруг и номер первого из них: он идёт за последней дорогой города.
    yards: Vec<Arc<YardPath>>,
    first_yard: usize,
}

impl SpawnField {
    pub fn piece_count(&self) -> usize {
        self.pieces.len()
    }

    /// Дорожка двора с этим номером; пусто: это дорога города.
    pub fn yard(&self, road: usize) -> Option<&Arc<YardPath>> {
        self.yards.get(road.checked_sub(self.first_yard)?)
    }

    pub fn pick(&self, random: &mut dyn Random) -> Option<SpawnSpot> {
        let target = random.unit() * self.total;
        let last = self.pieces.len().checked_sub(1)?;
        let index = self.pieces[..last].partition_point(|piece| piece.total < target);
        let piece = &self.pieces[index];
        let u = random.unit();
        Some(SpawnSpot {
            road: piece.road,
            segment: piece.segment,
            along: piece.along + piece.length * u,
            x: piece.start[0] + piece.step[0] * u,
            y: piece.start[1] + piece.step[1] * u,
        })
    }
}

struct SpawnJob {
    roads: Arc<[usize]>,
    next: usize,
    center: [f64; 2],
    field: SpawnField,
}

/// Раз в секунду заново строит таблицу мест появления, понемногу за кадр.
pub struct SpawnSampler {
    radius: f64,
    /// Ближе этого мест больше, дальше меньше.
    near_radius: Option<f64>,
    current: Option<SpawnField>,
    job: Option<SpawnJob>,
    timer: f64,
}

/// Сколько миллисекунд за кадр можно строить таблицу.
const SAMPLER_BUDGET: f64 = 2.0;

impl SpawnSampler {
    pub fn new(radius: f64, near_radius: Option<f64>) -> Self {
        Self { radius, near_radius, current: None, job: None, timer: 0.0 }
    }

    pub fn reset(&mut self) {
        (self.current, self.job) = (None, None);
    }

    pub fn field(&self) -> Option<&SpawnField> {
        self.current.as_ref()
    }

    /// Продолжает строить таблицу. `clock` отвечает миллисекундами, `weight` весом дороги.
    pub fn step(
        &mut self,
        dt: f64,
        city: &City,
        roads: &Arc<[usize]>,
        center: [f64; 2],
        clock: &mut dyn FnMut() -> f64,
        weight: impl FnMut(&Road) -> f64,
    ) {
        self.step_with_yards(dt, city, (roads, &[]), center, clock, weight, |_| 0.0);
    }

    /// То же, где появляются и во дворах.
    #[expect(clippy::too_many_arguments, reason = "у дорог и дворов свои списки и веса")]
    pub fn step_with_yards(
        &mut self,
        dt: f64,
        city: &City,
        (roads, yards): (&Arc<[usize]>, &[Arc<YardPath>]),
        center: [f64; 2],
        clock: &mut dyn FnMut() -> f64,
        mut weight: impl FnMut(&Road) -> f64,
        mut yard_weight: impl FnMut(&YardPath) -> f64,
    ) {
        if self.job.is_none() {
            self.timer -= dt;
            if self.timer < 0.0 || self.current.is_none() {
                self.timer = 1.0;
                let field = SpawnField { yards: yards.to_vec(), first_yard: city.roads.len(), ..SpawnField::default() };
                self.job = Some(SpawnJob { roads: roads.clone(), next: 0, center, field });
            }
        }
        let started = clock();
        while let Some(job) = &mut self.job
            && clock() - started < SAMPLER_BUDGET
        {
            let next = job.next;
            job.next += 1;
            if let Some(&index) = job.roads.get(next) {
                let road = &city.roads[index];
                job.add_road(road, index, weight(road), self.radius, self.near_radius);
            } else if let Some(yard) = job.field.yards.get(next - job.roads.len()).cloned() {
                let index = city.roads.len() + next - job.roads.len();
                job.add_road(&yard.road, index, yard_weight(&yard), self.radius, self.near_radius);
            } else {
                self.current = self.job.take().map(|job| job.field);
            }
        }
    }
}

impl SpawnJob {
    fn add_road(&mut self, road: &Road, index: usize, weight: f64, radius: f64, near_radius: Option<f64>) {
        if weight == 0.0 {
            return;
        }
        let limit = if road.class == 4 { 18000.0 } else { radius * radius };
        for segment in 1..road.point_count() {
            let (a, b) = (road.point(segment - 1), road.point(segment));
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let length = length2(dx, dy);
            let pieces = js::or((length / 16.0).ceil(), 1.0);
            for k in 0..pieces as u32 {
                let k = f64::from(k);
                let t = (k + 0.5) / pieces;
                let (x, y) = (a[0] + dx * t - self.center[0], a[1] + dy * t - self.center[1]);
                let distance_squared = x * x + y * y;
                if distance_squared > limit {
                    continue;
                }
                let nearness = near_radius.map_or(1.0, |near| if distance_squared < near * near { 1.7 } else { 0.42 });
                self.field.total += (length / pieces) * weight * nearness;
                self.field.pieces.push(SpawnPiece {
                    road: index,
                    segment: segment - 1,
                    total: self.field.total,
                    along: (length * k) / pieces,
                    length: length / pieces,
                    start: [a[0] + (dx * k) / pieces, a[1] + (dy * k) / pieces],
                    step: [dx / pieces, dy / pieces],
                });
            }
        }
    }
}
