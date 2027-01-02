//! Улицы настоящего города для пешеходов: [`StreetWorld`] и [`SpawnPlaces`].

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use shared::city::{City, Road};
use shared::js;
use shared::random::Random;
use shared::traffic::TrafficSignals;

use super::crowd::person::{WalkRoad, YardPath};
use super::street::{SpawnPlaces, SpawnSpot, StreetCar, StreetWorld};
use crate::physics::ground::CityGround;
use crate::traffic::density::{SpawnSampler, StreetActivity};
use crate::traffic::street::{NearbyRoads, SignalCrossings, is_road_shut};
use crate::traffic::trams::TramRails;

/// Дальше от игрока прохожие не появляются.
const SPAWN_RADIUS: f64 = 190.0;

/// Что пешеходам нужно помнить о городе: дороги по узлам и переходы со светофорами.
pub struct StreetIndex {
    nodes: HashMap<[i64; 2], Vec<(usize, usize)>>,
    crossings: SignalCrossings,
}

fn node_key([x, y]: [f64; 2]) -> [i64; 2] {
    [x, y].map(|axis| js::round(axis * 4.0) as i64)
}

impl StreetIndex {
    pub fn new(city: &City) -> Self {
        let mut nodes: HashMap<_, Vec<_>> = HashMap::new();
        for (index, road) in city.roads.iter().enumerate().filter(|(_, road)| road.class <= 4) {
            for point in 0..road.point_count() {
                nodes.entry(node_key(road.point(point))).or_default().push((index, point));
            }
        }
        Self { nodes, crossings: SignalCrossings::new(&TrafficSignals::new(city)) }
    }
}

/// Улицы вокруг игрока в этом кадре.
pub struct TownStreet<'a> {
    pub index: &'a StreetIndex,
    pub ground: &'a CityGround,
    pub rails: &'a TramRails,
    pub roads: &'a NearbyRoads,
    /// Машины потока.
    pub cars: &'a [StreetCar],
}

impl StreetWorld for TownStreet<'_> {
    fn streets(&self) -> &[Road] {
        &self.ground.city.roads
    }

    fn is_inside_building(&self, x: f64, y: f64) -> bool {
        self.ground.is_inside_building(x, y)
    }

    fn is_water(&self, x: f64, y: f64) -> bool {
        self.ground.is_water(x, y)
    }

    fn deck_height(&self, x: f64, y: f64, level: f64) -> Option<f64> {
        self.ground.deck_height(x, y, level)
    }

    fn is_on_another_road(&self, street: usize, place: [f64; 2], height: f64, direction: [f64; 2]) -> bool {
        self.ground.is_on_another_road(street, place, height, direction)
    }

    fn is_on_tram_rails(&self, x: f64, y: f64) -> bool {
        self.rails.is_on_rails(x, y)
    }

    fn road_direction(&self, x: f64, y: f64) -> Option<[f64; 2]> {
        self.roads.direction_at(&self.ground.city, x, y)
    }

    fn is_road_shut(&self, road: &Road) -> bool {
        is_road_shut(&self.ground.city, road, self.ground.palace_bridge.raise())
    }

    fn roads_at_node(&self, x: f64, y: f64) -> &[(usize, usize)] {
        self.index.nodes.get(&node_key([x, y])).map_or(&[], Vec::as_slice)
    }

    fn cars(&self) -> &[StreetCar] {
        self.cars
    }

    fn crossing_phase(&self, x: f64, y: f64, direction: [f64; 2]) -> Option<f64> {
        self.index.crossings.find(x, y, direction).map(|post| post.phase)
    }
}

/// Где появляются прохожие. Таблицу строит понемногу и обновляет раз в секунду.
pub struct WalkerPlaces {
    activity: StreetActivity,
    sampler: SpawnSampler,
    /// Игрок перенёсся: следующее обновление строит таблицу заново.
    is_stale: bool,
}

impl WalkerPlaces {
    pub fn new(city: &City) -> Self {
        Self { activity: StreetActivity::new(city), sampler: SpawnSampler::new(SPAWN_RADIUS, None), is_stale: false }
    }

    /// Места на этот кадр. `roads`: улицы вокруг игрока, `clock` отвечает миллисекундами.
    pub fn around<'a>(&'a mut self, city: &'a City, roads: &'a Arc<[usize]>, clock: &'a dyn Fn() -> f64) -> PlacesAround<'a> {
        PlacesAround { places: self, city, roads, clock }
    }
}

pub struct PlacesAround<'a> {
    places: &'a mut WalkerPlaces,
    city: &'a City,
    roads: &'a Arc<[usize]>,
    clock: &'a dyn Fn() -> f64,
}

impl SpawnPlaces for PlacesAround<'_> {
    fn update(&mut self, dt: f64, yards: &[Arc<YardPath>], player: [f64; 2]) -> bool {
        let Self { places: WalkerPlaces { activity, sampler, is_stale }, city, roads, clock } = self;
        if std::mem::take(is_stale) {
            sampler.reset();
        }
        let activity = RefCell::new(activity);
        let street = |road: &Road| activity.borrow_mut().walker_weight(city, road);
        let yard = |yard: &YardPath| activity.borrow_mut().yard_weight(yard);
        sampler.step_with_yards(dt, city, (roads, yards), player, &mut || clock(), street, yard);
        sampler.field().is_some()
    }

    fn total(&self) -> f64 {
        self.places.sampler.field().map_or(0.0, |field| field.total)
    }

    fn pick(&mut self, random: &mut dyn Random) -> Option<SpawnSpot> {
        let field = self.places.sampler.field()?;
        let spot = field.pick(random)?;
        let road = field.yard(spot.road).map_or(WalkRoad::Street(spot.road), |yard| WalkRoad::Yard(Arc::clone(yard)));
        Some(SpawnSpot { road, segment: spot.segment, along: spot.along, place: [spot.x, spot.y] })
    }

    fn reset(&mut self) {
        self.places.is_stale = true;
    }
}
