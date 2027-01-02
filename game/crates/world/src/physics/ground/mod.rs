//! Город под ногами: высота земли, вода, стены, дома и опоры мостов в любой точке карты.
//!
//! Ответы считаются по клеткам и плиткам при первом вопросе и дальше помнятся, поэтому спрашивать можно хоть тысячи раз за кадр.

mod address;
mod buildings;
mod cells;
mod curbs;
mod deck;
mod landmarks;
mod moored;
mod palace_bridge;
mod parked;
mod piers;
mod road_index;
mod solid_top;
mod trams;
mod walls;
mod water;

use std::sync::Arc;

use shared::city::{City, tile_index_at};
use shared::driving::surface::RoadSurface;
use shared::landmarks::LandmarkTops;

pub use address::Address;
pub use buildings::BuildingIndex;
pub use cells::distance_to_segment;
pub use curbs::curb_segments;
pub use landmarks::LandmarkWalls;
pub use moored::{WaterObstacle, WaterObstacles};
pub use palace_bridge::PalaceBridge;
pub use parked::{ParkedCar, ParkedCars};
pub use piers::{Pier, PierIndex};
pub use solid_top::{Roof, Surface, SurfaceKind};
pub use trams::{StreetTram, TRAM_DOORS, TramPush, TramSection, push_from_trams};
pub use walls::{Pushed, WallSegment, Walls};

use deck::DeckMap;
use road_index::RoadIndex;
use water::WaterMap;

/// Земля стоит на столько выше нуля.
pub const GROUND_HEIGHT: f64 = 0.15;

/// Насколько точка за краем города, внутри меньше нуля.
pub fn distance_outside_city(x: f64, y: f64) -> f64 {
    use shared::city::{CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_ROWS, TILE_SIZE};
    let (width, height) = (TILE_COLUMNS as f64 * TILE_SIZE, TILE_ROWS as f64 * TILE_SIZE);
    (CITY_MIN_X - x).max(x - CITY_MIN_X - width).max(CITY_MIN_Y - y).max(y - CITY_MIN_Y - height)
}

/// Всё, что можно спросить у города о точке.
pub struct CityGround {
    pub city: Arc<City>,
    roads: RoadIndex,
    water: WaterMap,
    decks: DeckMap,
    surface: RoadSurface,
    buildings: BuildingIndex,
    pub piers: PierIndex,
    /// Чего касается катер: спуски и опоры.
    pub water_obstacles: WaterObstacles,
    pub walls: Walls,
    pub landmark_walls: LandmarkWalls,
    pub landmark_tops: LandmarkTops,
    pub palace_bridge: PalaceBridge,
}

impl CityGround {
    pub fn new(city: Arc<City>) -> Self {
        Self {
            roads: RoadIndex::new(&city.roads),
            water: WaterMap::new(),
            decks: DeckMap::new(city.name_index("Дворцовый мост")),
            surface: RoadSurface::new(&city),
            buildings: BuildingIndex::new(),
            piers: PierIndex::new(&city),
            water_obstacles: WaterObstacles::new(),
            walls: Walls::new(&city),
            landmark_walls: LandmarkWalls::default(),
            landmark_tops: LandmarkTops::default(),
            palace_bridge: PalaceBridge::default(),
            city,
        }
    }

    /// Вода ли здесь по контурам берегов, за городом берётся край карты. Мосты не считаются.
    pub fn is_water(&self, x: f64, y: f64) -> bool {
        self.water.is_water(&self.city, x, y)
    }

    /// Верх полотна моста или приподнятой дороги, до которого можно дойти с высоты `level`.
    pub fn deck_height(&self, x: f64, y: f64, level: f64) -> Option<f64> {
        self.decks.height(&self.city.roads, &self.roads, self.palace_bridge.gap(), [x, y], level)
    }

    /// Высота земли или моста под ногами на высоте `level`. `None`: здесь вода.
    pub fn height(&self, x: f64, y: f64, level: f64) -> Option<f64> {
        let deck = self.deck_height(x, y, level);
        if self.is_water(x, y) { deck } else { Some(deck.map_or(GROUND_HEIGHT, |deck| deck.max(GROUND_HEIGHT))) }
    }

    /// То же для колеса: полотно без ступенек на стыках дорог.
    pub fn road_height(&self, x: f64, y: f64, level: f64) -> Option<f64> {
        self.surface.ground(&self.city.roads, [x, y], level - 0.35, |x, y| self.is_water(x, y), self.palace_bridge.gap())
    }

    pub fn is_inside_building(&self, x: f64, y: f64) -> bool {
        self.buildings.contains(&self.city.buildings, x, y)
    }

    /// Занята ли вода спуском или опорой моста.
    pub fn is_water_blocked(&self, x: f64, y: f64, only_piers: bool) -> bool {
        self.water_obstacles.is_blocked(&self.city, &self.roads, &|x, y| self.is_water(x, y), [x, y], only_piers)
    }

    /// Спуски и опоры плитки.
    pub fn water_obstacles_in(&self, tile: usize) -> &[WaterObstacle] {
        self.water_obstacles.in_tile(&self.city, &self.roads, &|x, y| self.is_water(x, y), tile)
    }

    pub fn wall_segments(&self, tile: Option<usize>) -> &[WallSegment] {
        self.walls.in_tile(&self.city.buildings, &self.landmark_walls, tile)
    }

    /// Номера дорог в плитках вокруг точки: `radius` 0 это её плитка, 1 ещё восемь соседних.
    pub fn roads_near(&self, x: f64, y: f64, radius: i32) -> Arc<[usize]> {
        self.roads.near(x, y, radius)
    }

    /// Дороги плитки, в которой точка.
    pub fn roads_at(&self, x: f64, y: f64) -> &[usize] {
        self.roads.in_tile(tile_index_at(x, y))
    }

    /// Добавляет стены и верхи памятников. Стены города пересобираются при следующем вопросе.
    pub fn add_landmark_segments(&mut self, segments: impl IntoIterator<Item = WallSegment>) {
        self.landmark_walls.add(segments);
        self.walls.forget();
    }

    /// Ограды приехавшей плитки: концы и верх. Вторые для той же плитки пропускаются.
    pub fn add_fences(&mut self, tile: usize, fences: &[[f64; 5]]) {
        self.walls.add_fences(tile, fences);
    }
}
