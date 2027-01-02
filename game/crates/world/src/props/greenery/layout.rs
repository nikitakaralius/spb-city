//! Какие растения стоят вокруг игрока и насколько подробно их рисовать.

use indexmap::IndexMap;
use render::grass::is_lawn;
use render::meshes::MeshKey;
use shared::city::{Buildings, City};
use shared::js;
use shared::math::{Vec3, length3};

use super::plants::PlantKind;
use super::scatter::{PlantedTile, ScatteredPlant, scatter_plants};
use super::trees::TREE_SPECIES;
use super::trellis::hedge_sections;
use crate::town::Town;

/// Докуда дерево подробное, докуда объёмное и докуда его вообще видно, по качеству.
const DISTANCES: [[f64; 3]; 3] = [[20.0, 52.0, 1400.0], [40.0, 105.0, 4000.0], [60.0, 160.0, 7500.0]];
/// Прошёл столько метров: круг подробных деревьев переезжает плавно.
const STEP: f64 = 2.5;
/// Прыгнул дальше: переезжает сразу.
const JUMP: f64 = 40.0;
const TRANSITION_MS: f64 = 350.0;
/// Растения считают от узла этой сетки, чтобы вдали от центра города хватало точности.
const ORIGIN_STEP: f64 = 200.0;
const FAR_HEDGE_DISTANCE: f64 = 700.0;
const FAR_HEDGE_CEILING: f64 = 500.0;
const HALF_TILE: f64 = 250.0;

/// Деревья одной плитки и то, что под ними посажено.
pub(super) struct GreenTile {
    pub origin: [f64; 2],
    /// место и поворот каждого дерева
    pub places: Vec<[f32; 4]>,
    /// рост, ноль, порода и случайное число
    pub params: Vec<[f32; 4]>,
    /// None: кусты и цветы ещё не сажали
    pub plants: Option<Vec<ScatteredPlant>>,
    pub impostor: MeshKey,
}

impl GreenTile {
    fn is_near(&self, [x, y]: [f64; 2], range: f64) -> bool {
        let [left, bottom] = self.origin;
        (left + HALF_TILE - x).abs() <= HALF_TILE + range && (bottom + HALF_TILE - y).abs() <= HALF_TILE + range
    }
}

/// Растения одного вида и подробности.
#[derive(Debug)]
pub(super) struct Bucket {
    /// 0..5 деревья, дальше [`PlantKind::code`]
    pub kind: usize,
    pub is_simple: bool,
    pub places: Vec<[f32; 4]>,
    pub params: Vec<[f32; 4]>,
}

impl Bucket {
    fn new(kind: usize, is_simple: bool) -> Self {
        Self { kind, is_simple, places: vec![], params: vec![] }
    }

    pub fn is_tree(&self) -> bool {
        self.kind < TREE_SPECIES
    }

    pub fn len(&self) -> usize {
        self.places.len()
    }

    fn push(&mut self, place: [f32; 4], params: [f32; 4]) {
        self.places.push(place);
        self.params.push(params);
    }
}

const FAR_HEDGES: usize = 15;
const VASES: usize = 16;

/// Деревья по породам, подробные и простые, потом изгородь, плющ, клумбы, изгородь вдали и вазоны.
pub(super) fn empty_buckets() -> Vec<Bucket> {
    let trees = (0..TREE_SPECIES).flat_map(|kind| [Bucket::new(kind, false), Bucket::new(kind, true)]);
    let plants = [PlantKind::Hedge, PlantKind::Ivy, PlantKind::FlowerMound].map(|kind| Bucket::new(kind.code(), false));
    let rest = [Bucket::new(PlantKind::Hedge.code(), true), Bucket::new(PlantKind::Vase.code(), false)];
    trees.chain(plants).chain(rest).collect()
}

/// Что город знает о земле под растениями.
pub trait GreenLand {
    fn buildings(&self) -> &Buildings;

    /// Вазоны плитки, как в `city::tiles::StreetTile::vases`. None: мелочь плитки ещё не построена, сажать рано.
    fn vases(&self, tile: usize) -> Option<&[[f64; 5]]>;

    /// Газон ли в точке карты.
    fn is_lawn(&self, x: f64, y: f64) -> bool;
}

/// Земля города, улицы которого уже построены.
pub struct TownLand<'a> {
    pub city: &'a City,
    pub town: &'a Town,
}

impl GreenLand for TownLand<'_> {
    fn buildings(&self) -> &Buildings {
        &self.city.buildings
    }

    fn vases(&self, tile: usize) -> Option<&[[f64; 5]]> {
        self.town.streets.get(&tile).map(|street| street.vases.as_slice())
    }

    fn is_lawn(&self, x: f64, y: f64) -> bool {
        is_lawn(|tile| self.town.streets.get(&tile).map(|street| street.lawns.as_slice()), x, y)
    }
}

/// Откуда смотрят на растения.
#[derive(Clone, Copy, Debug)]
pub(super) struct LayoutView {
    pub at: [f64; 2],
    pub altitude: f64,
    /// 0, 1 или 2
    pub quality: usize,
    /// меняется вместе с набором плиток
    pub tiles_version: u32,
    pub now: f64,
}

impl LayoutView {
    pub fn distances(&self) -> [f64; 3] {
        DISTANCES[self.quality]
    }

    fn plant_range(&self) -> f64 {
        self.distances()[1] * 0.6 + 4.0
    }

    fn hedge_range(&self) -> f64 {
        self.distances()[1] + 4.0
    }
}

/// Раскладка вокруг места, где игрок стоял в прошлый раз.
#[derive(Debug)]
pub(super) struct PlantLayout {
    center: [f64; 2],
    center_altitude: f64,
    transition_start: f64,
    /// на сколько метров переезжает круг
    shift: f64,
    /// версия плиток, для которой раскладка верна
    tiles_version: Option<u32>,
    quality: Option<usize>,
    /// где круг был до переезда, в координатах сцены
    pub previous: Vec3,
    /// доля переезда; 1: стоит на месте
    pub progress: f64,
    pub origin: [f64; 2],
    pub buckets: Vec<Bucket>,
}

impl PlantLayout {
    pub fn new() -> Self {
        Self {
            center: [1e9, 0.0],
            center_altitude: 0.0,
            transition_start: 0.0,
            shift: 0.0,
            tiles_version: None,
            quality: None,
            previous: Vec3::ZERO,
            progress: 1.0,
            origin: [0.0; 2],
            buckets: empty_buckets(),
        }
    }

    /// Разложить заново при следующем шаге.
    pub fn forget(&mut self) {
        self.tiles_version = None;
    }

    /// Середина круга в координатах сцены.
    pub fn center(&self) -> Vec3 {
        Vec3::new(self.center[0], self.center_altitude, -self.center[1])
    }

    /// Раскладывает растения. false: прежняя раскладка ещё годится.
    pub fn step(
        &mut self,
        view: &LayoutView,
        tiles: &mut IndexMap<usize, GreenTile>,
        land: &dyn GreenLand,
        is_ready: impl Fn(usize) -> bool,
    ) -> bool {
        let has_plants = view.altitude < view.plant_range();
        if has_plants {
            self.plant_next_tile(view, tiles, land);
        }
        if !self.move_center(view) {
            return false;
        }
        for bucket in &mut self.buckets {
            bucket.places.clear();
            bucket.params.clear();
        }
        self.origin = view.at.map(|side| js::round(side / ORIGIN_STEP) * ORIGIN_STEP);
        for (_, tile) in tiles.iter().filter(|(number, _)| is_ready(**number)) {
            self.lay_out_trees(view, tile);
        }
        if has_plants {
            for tile in tiles.values().filter(|tile| tile.is_near(view.at, view.hedge_range())) {
                self.lay_out_plants(view, tile);
            }
        }
        if view.altitude < FAR_HEDGE_CEILING {
            self.lay_out_far_hedges(view);
        }
        true
    }

    /// Сажает кусты и цветы на одной плитке за шаг: это долго.
    fn plant_next_tile(&mut self, view: &LayoutView, tiles: &mut IndexMap<usize, GreenTile>, land: &dyn GreenLand) {
        let range = view.hedge_range();
        let wanted = tiles.iter_mut().filter(|(_, tile)| tile.plants.is_none() && tile.is_near(view.at, range));
        let Some((number, tile, vases)) =
            wanted.map(|(&number, tile)| (number, tile, land.vases(number))).find(|found| found.2.is_some())
        else {
            return;
        };
        let trunks: Vec<_> = tile.places.iter().map(|place| [place[0], place[2]]).collect();
        let vases: Vec<_> = vases.unwrap_or_default().iter().map(|vase| vase.map(|number| number as f32)).collect();
        tile.plants = Some(scatter_plants(&PlantedTile {
            buildings: land.buildings(),
            tile: number,
            origin: tile.origin,
            is_lawn: &|x, y| land.is_lawn(x, y),
            trunks: &trunks,
            vases: &vases,
        }));
        self.forget();
    }

    fn move_center(&mut self, view: &LayoutView) -> bool {
        let [x, y] = view.at;
        self.progress = js::min(1.0, (view.now - self.transition_start) / TRANSITION_MS);
        let moved = length3(x - self.center[0], y - self.center[1], view.altitude - self.center_altitude);
        let starts = moved > STEP && self.progress >= 1.0;
        let is_same_quality = self.quality == Some(view.quality);
        if !starts && moved < JUMP && self.tiles_version == Some(view.tiles_version) && is_same_quality {
            return false;
        }
        if starts || moved >= JUMP {
            if moved < JUMP && is_same_quality {
                self.previous = self.center();
                self.transition_start = view.now;
                self.progress = 0.0;
                self.shift = moved;
            } else {
                self.previous = Vec3::new(x, view.altitude, -y);
                self.progress = 1.0;
                self.transition_start = 0.0;
                self.shift = 0.0;
            }
            self.center = view.at;
            self.center_altitude = view.altitude;
        }
        (self.tiles_version, self.quality) = (Some(view.tiles_version), Some(view.quality));
        true
    }

    fn lay_out_trees(&mut self, view: &LayoutView, tile: &GreenTile) {
        let [near, far, _] = view.distances();
        if tile_distance(tile, view) > far + 44.0 {
            return;
        }
        let most = (far + self.shift + 0.5).powi(2);
        let detailed = (near + STEP).powi(2);
        let [left, bottom] = tile.origin;
        let (local_x, local_z) = (self.center[0] - left, bottom - self.center[1]);
        for (&place, &params) in tile.places.iter().zip(&tile.params) {
            let (dx, dz) = (f64::from(place[0]) - local_x, f64::from(place[2]) - local_z);
            let squared = dx * dx + dz * dz + self.center_altitude * self.center_altitude;
            if squared > most {
                continue;
            }
            let bucket = &mut self.buckets[params[2] as usize * 2 + usize::from(squared >= detailed)];
            bucket.push(moved_place(place, tile.origin, self.origin), params);
        }
    }

    fn lay_out_plants(&mut self, view: &LayoutView, tile: &GreenTile) {
        let [left, bottom] = tile.origin;
        let (local_x, local_z) = (self.center[0] - left, bottom - self.center[1]);
        for plant in tile.plants.iter().flatten() {
            let (dx, dz) = (f64::from(plant.x) - local_x, f64::from(plant.z) - local_z);
            let range = if plant.kind == PlantKind::Hedge { view.hedge_range() } else { view.plant_range() };
            if dx * dx + dz * dz > range * range {
                continue;
            }
            let (bucket, code, height) = match plant.kind {
                // цветы в вазоне те же, что на клумбе, только подняты
                PlantKind::Vase => (VASES, PlantKind::FlowerMound.code(), plant.scale),
                PlantKind::FlowerMound => (plant.kind.code() + TREE_SPECIES, plant.kind.code(), 0.12),
                _ => (plant.kind.code() + TREE_SPECIES, plant.kind.code(), 0.03),
            };
            let place = moved_place([plant.x, height, plant.z, plant.yaw], tile.origin, self.origin);
            self.buckets[bucket].push(place, [10.0, plant.scale, code as f32, plant.seed]);
        }
    }

    fn lay_out_far_hedges(&mut self, view: &LayoutView) {
        let nearest = (view.distances()[1] - 7.0 - self.shift).powi(2);
        for (i, section) in hedge_sections().iter().enumerate() {
            let [x, y] = section.at;
            let (dx, dy) = (x - self.center[0], y - self.center[1]);
            let squared = dx * dx + dy * dy + self.center_altitude * self.center_altitude;
            if squared > FAR_HEDGE_DISTANCE * FAR_HEDGE_DISTANCE || squared < nearest {
                continue;
            }
            let place = [x - self.origin[0], 0.03, self.origin[1] - y, section.yaw];
            // отрицательное число: эта изгородь появляется там, где пропадает ближняя
            let seed = -0.01 - (i * 4 % 97) as f64 / 99.0;
            self.buckets[FAR_HEDGES]
                .push(place.map(|side| side as f32), [10.0, section.height as f32, PlantKind::Hedge.code() as f32, seed as f32]);
        }
    }
}

/// Сколько метров до ближайшей точки плитки.
pub(super) fn tile_distance(tile: &GreenTile, view: &LayoutView) -> f64 {
    let aside = |from: f64, to: f64| js::max(0.0, (from + HALF_TILE - to).abs() - HALF_TILE);
    let [dx, dy] = [aside(tile.origin[0], view.at[0]), aside(tile.origin[1], view.at[1])];
    length3(dx, dy, view.altitude)
}

/// Место от угла плитки превращает в место от узла сетки.
fn moved_place([x, height, z, yaw]: [f32; 4], [left, bottom]: [f64; 2], [origin_x, origin_y]: [f64; 2]) -> [f32; 4] {
    [(f64::from(x) + left - origin_x) as f32, height, (f64::from(z) - bottom + origin_y) as f32, yaw]
}
