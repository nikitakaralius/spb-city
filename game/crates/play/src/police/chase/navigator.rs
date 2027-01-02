use std::rc::Rc;

use indexmap::IndexMap;
use shared::js::{cos, hypot, sin};

use crate::net::peers::Rival;
use crate::net::protocol::PlayerId;
use crate::police::Beat;
use crate::police::suspect::Fugitive;
use crate::police::wanted::Wanted;
use crate::road::Roads;
use crate::road::route::Route;

const REROUTE: f64 = 0.35;
const MOVED: f64 = 3.0;
const FORGET: f64 = 3.0;
const NARROWEST: f64 = 4.0;
const SEARCH_EVERY: f64 = 7.0;
const SEARCH_FROM: f64 = 30.0;
const SEARCH_TO: f64 = 110.0;

/// Столько секунд машины помнят, где видели игрока, потом ищут его наугад.
pub const SEARCH_AFTER: f64 = 5.0;
/// Пока игрока не видно меньше этого, машины знают, где он.
pub const IN_SIGHT: f64 = 1.5;

/// За кем едут машины.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quarry {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    /// Курс машины. Пусто у пешего: его считают стоящим.
    pub yaw: Option<f64>,
}

impl From<&Fugitive> for Quarry {
    fn from(player: &Fugitive) -> Self {
        if !player.is_driving() {
            return Self { x: player.x, y: player.y, vx: 0.0, vy: 0.0, yaw: None };
        }
        let car = &player.car;
        let (s, c) = (sin(car.yaw), cos(car.yaw));
        let (vx, vy) = (s * car.speed + c * car.side_speed, c * car.speed - s * car.side_speed);
        Self { x: car.x, y: car.y, vx, vy, yaw: Some(car.yaw) }
    }
}

impl From<&Rival> for Quarry {
    fn from(rival: &Rival) -> Self {
        Self { x: rival.x, y: rival.y, vx: rival.vx, vy: rival.vy, yaw: Some(rival.yaw) }
    }
}

/// Путь к другому игроку: куда считали и через сколько секунд пересчитать.
#[derive(Clone, Debug)]
struct Trail {
    route: Option<Rc<Route>>,
    to: [f64; 2],
    left: f64,
}

/// Куда ехать всем машинам: следит за картой улиц, выбирает цель и держит к ней общий маршрут.
#[derive(Clone, Debug, Default)]
pub struct Navigator {
    pub roads: Option<Rc<Roads>>,
    version: u64,
    pub route: Option<Rc<Route>>,
    rerouted: f64,
    led: [f64; 2],
    search: Option<[f64; 2]>,
    search_left: f64,
    trails: IndexMap<PlayerId, Trail>,
}

fn is_near(a: [f64; 2], b: [f64; 2]) -> bool {
    hypot(&[a[0] - b[0], a[1] - b[1]]) < MOVED
}

impl Navigator {
    fn learn_roads(&mut self, beat: &Beat) {
        let version = beat.world.streets_version();
        if self.roads.is_some() && version == self.version {
            return;
        }
        let streets = beat.world.streets().into_iter().filter(|street| street.width >= NARROWEST);
        self.roads = Some(Rc::new(Roads::new(streets)));
        self.version = version;
        self.route = None;
        self.trails.clear();
    }

    fn lead(&self, [x, y]: [f64; 2]) -> Option<Rc<Route>> {
        self.roads.as_ref()?.lead(x, y).map(Rc::new)
    }

    fn wander(&mut self, beat: &mut Beat, wanted: &Wanted, dt: f64) -> [f64; 2] {
        self.search_left -= dt;
        if let Some(spot) = self.search.filter(|_| self.search_left > 0.0) {
            return spot;
        }
        let around = self.route.as_ref().zip(self.roads.as_ref());
        let around = around.and_then(|(route, roads)| roads.sample(route, SEARCH_FROM, SEARCH_TO, beat.random));
        let spot = around.or(self.search).or(wanted.spot.map(|spot| [spot.x, spot.y])).unwrap_or_else(|| {
            let player = Quarry::from(beat.player);
            [player.x, player.y]
        });
        (self.search, self.search_left) = (Some(spot), SEARCH_EVERY);
        spot
    }

    fn choose_goal(&mut self, beat: &mut Beat, wanted: &Wanted, dt: f64) -> [f64; 2] {
        if !wanted.is_on() || wanted.unseen >= SEARCH_AFTER {
            return self.wander(beat, wanted, dt);
        }
        self.search = None;
        let player = Quarry::from(beat.player);
        wanted.spot.filter(|_| wanted.unseen >= IN_SIGHT).map_or([player.x, player.y], |spot| [spot.x, spot.y])
    }

    fn plan(&mut self, beat: &mut Beat, wanted: &Wanted, dt: f64) {
        self.rerouted -= dt;
        let goal = self.choose_goal(beat, wanted, dt);
        if self.route.is_none() || (self.rerouted <= 0.0 && !is_near(goal, self.led)) {
            self.route = self.lead(goal);
            (self.led, self.rerouted) = (goal, REROUTE);
        }
    }

    /// Маршрут к другому игроку, общий для всех машин, которые за ним едут.
    pub fn route_to(&mut self, rival: &Rival) -> Option<Rc<Route>> {
        let to = [rival.x, rival.y];
        if let Some(trail) = self.trails.get(&rival.id).filter(|trail| trail.left > 0.0 || is_near(to, trail.to)) {
            return trail.route.clone();
        }
        let route = self.lead(to);
        self.trails.insert(rival.id, Trail { route: route.clone(), to, left: REROUTE });
        route
    }

    pub fn forget(&mut self) {
        self.route = None;
    }

    pub fn step(&mut self, beat: &mut Beat, wanted: &Wanted, dt: f64) {
        self.learn_roads(beat);
        self.trails.retain(|_, trail| {
            trail.left -= dt;
            trail.left >= -FORGET
        });
        self.plan(beat, wanted, dt);
    }
}
