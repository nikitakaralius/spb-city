//! Улицы глазами тех, кто по ним гонится: где дорога, как доехать и далеко ли.

pub mod dodge;
pub mod driver;
pub mod graph;
pub mod nearby;
pub mod path;
pub mod route;

use shared::js::hypot;
use shared::random::Random;

use graph::{RoadNode, RoadPart, Street, build_graph};
use nearby::{Cells, RoadSpot};
use route::{PathPoint, Route, UNREACHABLE};

const STRIDE: f64 = 2.5;
const LEAD_LIMIT: f64 = 380.0;

/// Улицы, по которым ездит полиция.
#[derive(Clone, Debug, Default)]
pub struct Roads {
    pub nodes: Vec<RoadNode>,
    pub parts: Vec<RoadPart>,
    cells: Cells,
}

impl Roads {
    pub fn new<'a>(streets: impl IntoIterator<Item = Street<'a>>) -> Self {
        let (nodes, parts) = build_graph(streets);
        let cells = Cells::new(&parts);
        Self { nodes, parts, cells }
    }

    /// Участок, до проезжей части которого ближе всего. `reach`: на сколько клеток смотреть вокруг.
    pub fn nearest(&self, x: f64, y: f64, reach: i32) -> Option<RoadSpot> {
        self.cells.nearest(&self.parts, x, y, reach)
    }

    /// Сколько метров до края проезжей части, на дороге меньше нуля.
    pub fn outside(&self, x: f64, y: f64, reach: i32) -> f64 {
        self.nearest(x, y, reach).map_or(UNREACHABLE, |spot| spot.outside)
    }

    /// Пути отовсюду к этому месту.
    pub fn lead(&self, x: f64, y: f64) -> Option<Route> {
        self.lead_within(x, y, LEAD_LIMIT)
    }

    pub fn lead_within(&self, x: f64, y: f64, limit: f64) -> Option<Route> {
        let goal = self.nearest(x, y, 2)?;
        Some(Route::new(&self.nodes, &self.parts, goal, limit))
    }

    pub fn distance(&self, route: &Route, spot: &RoadSpot) -> f64 {
        route.distance_left(&self.parts, spot)
    }

    /// Точки пути к цели, пока не наберётся `length` метров.
    pub fn path(&self, route: &Route, from: &RoadSpot, heading: Option<[f64; 2]>, length: f64) -> Vec<PathPoint> {
        route.path_along(&self.nodes, &self.parts, from, heading, length)
    }

    /// Проедет ли машина по прямой, не съезжая с дороги.
    pub fn is_straight(&self, [x, y]: [f64; 2], [tx, ty]: [f64; 2]) -> bool {
        const MARGIN: f64 = 0.3;
        let count = (hypot(&[tx - x, ty - y]) / STRIDE).ceil() as i32;
        let total = f64::from(count);
        (1..=count).map(f64::from).all(|i| self.outside(x + ((tx - x) * i) / total, y + ((ty - y) * i) / total, 0) <= MARGIN)
    }

    /// Случайное место на улице, от которого до цели ехать от `near` до `far` метров.
    pub fn sample(&self, route: &Route, near: f64, far: f64, random: &mut dyn Random) -> Option<[f64; 2]> {
        route.sample(&self.nodes, near, far, random)
    }
}
