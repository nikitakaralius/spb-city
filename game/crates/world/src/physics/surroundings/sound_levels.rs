use std::borrow::Cow;

use shared::city::tile_index_at;
use shared::js::{cos, max, min, sin};
use shared::math::length2;

use crate::physics::ground::CityGround;

const TILE_REACH: f64 = 50.0;
/// Радиус и сколько добавляет вода в одной его точке.
const WATER_PROBES: [[f64; 2]; 3] = [[14.0, 0.09], [45.0, 0.05], [120.0, 0.03]];
const EIGHTH: f64 = 0.785;
const ROAD_HEARD: f64 = 60.0;
const ENOUGH_TREES: f64 = 22.0;
const FORT: [f64; 2] = [37.0, 1240.0];

/// Деревья плитки: её угол и пары «вправо и вниз от него».
#[derive(Clone, Debug)]
pub struct Trees<'a> {
    pub origin: [f64; 2],
    pub places: Cow<'a, [f32]>,
}

impl Trees<'_> {
    fn near(&self, [x, y]: [f64; 2]) -> usize {
        let (dx, dy) = (self.origin[0] - x, self.origin[1] - y);
        let is_near = |place: &&[f32; 2]| {
            let (right, up) = (f64::from(place[0]) + dx, dy - f64::from(place[1]));
            right * right + up * up < TILE_REACH * TILE_REACH
        };
        self.places.as_chunks().0.iter().filter(is_near).count()
    }
}

/// Что слышно вокруг: вода, деревья и дорога от 0 до 1, расстояние до пушки крепости.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundLevels {
    pub water: f64,
    pub green: f64,
    pub road: f64,
    pub fort: f64,
}

impl Default for SoundLevels {
    fn default() -> Self {
        Self { water: 0.01, green: 0.01, road: 0.01, fort: 10000.0 }
    }
}

fn water_around(ground: &CityGround, [x, y]: [f64; 2]) -> f64 {
    let directions = (0..8).map(|direction| f64::from(direction) * EIGHTH);
    let probes =
        directions.flat_map(|angle| WATER_PROBES.map(|[radius, weight]| (x + cos(angle) * radius, y + sin(angle) * radius, weight)));
    probes.filter(|&(x, y, _)| ground.is_water(x, y)).fold(0.0, |sum, (.., weight)| sum + weight)
}

fn trees_around<'a>([x, y]: [f64; 2], trees_in: impl Fn(usize) -> Option<Trees<'a>>) -> usize {
    let own = tile_index_at(x, y);
    let mut count = 0;
    for down in [-TILE_REACH, 0.0, TILE_REACH] {
        for right in [-TILE_REACH, 0.0, TILE_REACH] {
            let is_own_column = right != 0.0 && tile_index_at(x + right, y) == own;
            let is_own_row = down != 0.0 && tile_index_at(x, y + down) == own;
            if is_own_column || is_own_row {
                continue;
            }
            let trees = tile_index_at(x + right, y + down).and_then(&trees_in);
            count += trees.map_or(0, |trees| trees.near([x, y]));
        }
    }
    count
}

fn distance_to_line(points: &[f32], [x, y]: [f64; 2], farthest: f64) -> f64 {
    let mut best = farthest * farthest;
    for pair in points.windows(4).step_by(2) {
        let [from_x, from_y, to_x, to_y] = [0, 1, 2, 3].map(|i| f64::from(pair[i]));
        let (dx, dy) = (to_x - from_x, to_y - from_y);
        let along = max(0.0, min(1.0, ((x - from_x) * dx + (y - from_y) * dy) / (dx * dx + dy * dy + 0.000001)));
        let (off_x, off_y) = (from_x + dx * along - x, from_y + dy * along - y);
        best = min(best, off_x * off_x + off_y * off_y);
    }
    best.sqrt()
}

fn distance_to_road(ground: &CityGround, at: [f64; 2]) -> f64 {
    let roads = ground.roads_near(at[0], at[1], 0);
    let busy = roads.iter().map(|&road| &ground.city.roads[road]).filter(|road| (1..=2).contains(&road.class));
    busy.fold(ROAD_HEARD, |distance, road| distance_to_line(&road.points, at, distance))
}

impl SoundLevels {
    /// `trees_in`: деревья загруженной плитки, `is_flooded`: наводнение дошло до улиц.
    pub fn measure<'a>(ground: &CityGround, at: [f64; 2], is_flooded: bool, trees_in: impl Fn(usize) -> Option<Trees<'a>>) -> Self {
        Self {
            water: if is_flooded { 1.0 } else { min(1.0, water_around(ground, at)) },
            green: min(1.0, trees_around(at, trees_in) as f64 / ENOUGH_TREES),
            road: 1.0 - distance_to_road(ground, at) / ROAD_HEARD,
            fort: length2(at[0] - FORT[0], at[1] - FORT[1]),
        }
    }
}
