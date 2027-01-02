//! Улица вокруг игрока: где ездят машины, куда идёт дорога под ногами, какой светофор у перехода.

use std::collections::HashMap;
use std::sync::Arc;

use shared::city::{City, Road};
use shared::js::{self, clamp, max, min};
use shared::traffic::{SignalPost, TrafficSignals};

use super::cars::TrafficCar;
use super::models::VehicleKind;
use crate::people::street::StreetCar;

/// Модель машины по случайному числу.
pub fn random_car_model(random: f64) -> VehicleKind {
    use VehicleKind as Kind;
    if random > 0.965 {
        return Kind::Taxi;
    }
    const SHARES: [(f64, VehicleKind); 13] = [
        (0.19, Kind::Sedan),
        (0.27, Kind::LargeSedan),
        (0.3, Kind::Classic),
        (0.31, Kind::OldLargeSedan),
        (0.33, Kind::OldOffroader),
        (0.43, Kind::Wagon),
        (0.6, Kind::Crossover),
        (0.72, Kind::BoxyCrossover),
        (0.86, Kind::Hatchback),
        (0.91, Kind::CarSharing),
        (0.962, Kind::Van),
        (0.972, Kind::Ambulance),
        (1.0, Kind::BoxTruck),
    ];
    let second = (random * 37.3) % 1.0;
    SHARES.iter().find(|(share, _)| second < *share).map_or(Kind::BoxTruck, |(_, kind)| *kind)
}

/// Разведён ли мост, по которому идёт дорога.
pub fn is_road_shut(city: &City, road: &Road, bridge_raise: f64) -> bool {
    bridge_raise > 0.02 && road.name_index.checked_sub(1).is_some_and(|name| city.names[name] == "Дворцовый мост")
}

/// Светофоры по клеткам: какой из них пересекает пешеход.
pub struct SignalCrossings {
    cells: HashMap<[i32; 2], Vec<SignalPost>>,
}

impl SignalCrossings {
    const CELL: f64 = 20.0;

    pub fn new(signals: &TrafficSignals) -> Self {
        let mut cells: HashMap<_, Vec<_>> = HashMap::new();
        for post in &signals.posts {
            cells.entry(Self::cell(post.x, post.y)).or_default().push(*post);
        }
        Self { cells }
    }

    fn cell(x: f64, y: f64) -> [i32; 2] {
        [x, y].map(|axis| (axis / Self::CELL).floor() as i32)
    }

    /// Светофор у перехода в точке, если идти в сторону `direction`.
    pub fn find(&self, x: f64, y: f64, direction: [f64; 2]) -> Option<&SignalPost> {
        let steps = [-1.0, 0.0, 1.0];
        let cells = steps.into_iter().flat_map(|dx| steps.map(|dy| Self::cell(x + dx * Self::CELL, y + dy * Self::CELL)));
        cells.filter_map(|cell| self.cells.get(&cell)).flatten().find(|post| {
            let (dx, dy) = (x - post.x, y - post.y);
            let [post_x, post_y] = post.direction;
            let along = dx * post_x + dy * post_y;
            along > -3.0
                && along < 16.0
                && (dx * post_y - dy * post_x).abs() < post.side + 3.0
                && (direction[0] * post_x + direction[1] * post_y).abs() < 0.5
        })
    }
}

/// Отрезок дороги, на проезжей части которого лежит точка.
fn segment_near(road: &Road, x: f64, y: f64, radius: f64) -> Option<usize> {
    (0..road.point_count().saturating_sub(1)).find(|&i| {
        let (start, end) = (road.point(i), road.point(i + 1));
        let (dx, dy) = (end[0] - start[0], end[1] - start[1]);
        let t = ((x - start[0]) * dx + (y - start[1]) * dy) / (dx * dx + dy * dy + 0.000001);
        let t = clamp(t, 0.0, 1.0);
        let (away_x, away_y) = (start[0] + dx * t - x, start[1] + dy * t - y);
        away_x * away_x + away_y * away_y < radius * radius
    })
}

/// Дороги рядом с игроком.
#[derive(Default)]
pub struct NearbyRoads {
    source: Option<Arc<[usize]>>,
    drivable: Arc<[usize]>,
    /// Дорога и прямоугольник вокруг неё, дворы последними.
    bounded: Vec<(usize, [f64; 4])>,
}

impl NearbyRoads {
    /// Пересчитывает, если список дорог вокруг игрока сменился, и отвечает теми, где ездят машины.
    pub fn update(&mut self, city: &City, roads: &Arc<[usize]>) -> &Arc<[usize]> {
        if self.source.as_ref().is_some_and(|source| Arc::ptr_eq(source, roads)) {
            return &self.drivable;
        }
        self.source = Some(Arc::clone(roads));
        let is_drivable = |index: &usize| city.roads[*index].class <= 3 && city.roads[*index].point_count() >= 2;
        self.drivable = roads.iter().copied().filter(is_drivable).collect();
        let yards = roads.iter().copied().filter(|index| city.roads[*index].class == 4);
        self.bounded = self.drivable.iter().copied().chain(yards).map(|index| (index, bounds_of(&city.roads[index]))).collect();
        &self.drivable
    }

    /// Улицы вокруг игрока, где ездят машины.
    pub fn drivable(&self) -> &Arc<[usize]> {
        &self.drivable
    }

    /// Куда идёт дорога, на проезжей части которой лежит точка.
    pub fn direction_at(&self, city: &City, x: f64, y: f64) -> Option<[f64; 2]> {
        let is_inside = |bounds: &[f64; 4]| x >= bounds[0] && x <= bounds[2] && y >= bounds[1] && y <= bounds[3];
        self.bounded.iter().filter(|(_, bounds)| is_inside(bounds)).find_map(|&(index, _)| {
            let road = &city.roads[index];
            let segment = segment_near(road, x, y, road.width / 2.0 + 0.25)?;
            let (start, end) = (road.point(segment), road.point(segment + 1));
            let (dx, dy) = (end[0] - start[0], end[1] - start[1]);
            let length = js::or((dx * dx + dy * dy).sqrt(), 1.0);
            Some([dx / length, dy / length])
        })
    }
}

fn bounds_of(road: &Road) -> [f64; 4] {
    let margin = road.width / 2.0 + 0.3;
    (0..road.point_count()).map(|i| road.point(i)).fold([1e9, 1e9, -1e9, -1e9], |bounds, [x, y]| {
        [min(bounds[0], x - margin), min(bounds[1], y - margin), max(bounds[2], x + margin), max(bounds[3], y + margin)]
    })
}

/// Машина потока, какой её видит пешеход.
impl From<&TrafficCar> for StreetCar {
    fn from(car: &TrafficCar) -> Self {
        Self {
            number: u64::from(car.id),
            x: car.x,
            y: car.y,
            yaw: car.yaw,
            speed: car.speed,
            half_length: car.half_length,
            half_width: car.half_width,
            is_in_convoy: car.is_in_motorcade(),
        }
    }
}
