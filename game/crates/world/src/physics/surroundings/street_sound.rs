use shared::js::{atan2, clamp, hypot, sin};
use shared::math::length2;
use sound::city::{HeardCar, HeardTram};

use crate::physics::standing::{CarId, StandingCar};
use crate::traffic::cars::TrafficCar;
use crate::traffic::trams::StreetTram;

const HEARD: f64 = 90.0;
const TRAM_HEARD: f64 = 130.0;
const SLOWEST: f64 = 0.5;
/// Расстояние до трамвая, в котором игрок едет сам.
const INSIDE_TRAM: f64 = 7.0;
/// Голоса стоящих машин не путаются с голосами потока.
const STANDING: u64 = 1 << 63;

/// Уши игрока.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Listener {
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
}

impl Listener {
    /// Слева или справа звучит точка: от -1 до 1.
    pub fn pan(&self, [x, y]: [f64; 2]) -> f64 {
        let angle = atan2(x - self.x, y - self.y) - self.yaw;
        clamp(sin(angle) * 0.8, -1.0, 1.0)
    }

    fn distance(&self, [x, y]: [f64; 2]) -> f64 {
        length2(x - self.x, y - self.y)
    }
}

/// Едущая машина, какой её слышно.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StreetCar {
    /// Номер голоса: у каждой машины свой.
    pub voice: u64,
    pub x: f64,
    pub y: f64,
    pub speed: f64,
    pub is_big: bool,
}

impl From<&TrafficCar> for StreetCar {
    fn from(car: &TrafficCar) -> Self {
        let is_big = car.is_bus || car.convoy.is_some();
        Self { voice: u64::from(car.id), x: car.x, y: car.y, speed: car.speed, is_big }
    }
}

impl StreetCar {
    /// Машина другого игрока: она лежит среди стоящих, но едет. Остальные стоящие молчат.
    pub fn of_standing(id: CarId, car: &StandingCar) -> Option<Self> {
        let speed = if car.is_foreign { hypot(&[car.vx, car.vy]) } else { 0.0 };
        let is_big = car.scale.is_some();
        (speed > SLOWEST).then_some(Self { voice: STANDING | id.0, x: car.x, y: car.y, speed, is_big })
    }
}

/// Ближайшие `voices` машин: обычно шесть, на телефоне три.
pub fn near_cars(cars: impl IntoIterator<Item = StreetCar>, listener: &Listener, voices: usize) -> Vec<HeardCar> {
    let hear = |car: StreetCar| {
        let at = [car.x, car.y];
        HeardCar { car: car.voice, distance: listener.distance(at), speed: car.speed, pan: listener.pan(at), is_big: car.is_big }
    };
    let mut near: Vec<HeardCar> = cars.into_iter().map(hear).filter(|car| car.distance < HEARD).collect();
    near.sort_by(|a, b| a.distance.total_cmp(&b.distance));
    near.truncate(voices);
    near
}

/// Ближайший трамвай, если его слышно.
pub fn nearest_tram(trams: &[StreetTram], listener: &Listener) -> Option<HeardTram> {
    let placed = trams.iter().filter_map(|tram| tram.place.map(|place| (tram, place)));
    let (tram, place) = placed.min_by(|(_, a), (_, b)| a.distance.total_cmp(&b.distance))?;
    (place.distance < TRAM_HEARD).then(|| HeardTram {
        distance: if tram.has_player { INSIDE_TRAM } else { place.distance },
        speed: tram.speed,
        pan: listener.pan([place.x, place.y]),
    })
}
