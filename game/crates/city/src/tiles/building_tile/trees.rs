//! Деревья и кусты плитки.

mod blocks;
mod lots;
mod parks;
mod removal;
mod yards;

use shared::city::TILE_SIZE;
use shared::math::length2;

use crate::landmarks::outer_landmarks::moscow_square::{Plant, TileSquare, plant_moscow_square};
use crate::landmarks::summer_garden::avoid_tree_variant;
use crate::places::YardPlot;
use crate::tiles::{BuildingHits, CityPlan, RoadSegment, TREE_CLEARINGS};

/// Плитка, на которой сажают, и то, что на ней уже выросло.
pub(super) struct Planting<'a> {
    pub plan: &'a CityPlan,
    pub tile: usize,
    pub origin: [f64; 2],
    pub roads: &'a [RoadSegment],
    pub hits: &'a BuildingHits,
    /// Маска земли 256 на 256, по четыре байта.
    pub mask: &'a [u8],
    pub yards: &'a [YardPlot],
    pub plants: Vec<Plant>,
    /// Расчистки рядом с плиткой.
    clearings: Vec<[f64; 3]>,
}

fn is_near(circle: &[f64; 3], [left, bottom]: [f64; 2], margin: f64) -> bool {
    let [x, y, _] = *circle;
    x > left - margin && x < left + TILE_SIZE + margin && y > bottom - margin && y < bottom + TILE_SIZE + margin
}

impl<'a> Planting<'a> {
    pub fn new(
        plan: &'a CityPlan,
        tile: usize,
        roads: &'a [RoadSegment],
        hits: &'a BuildingHits,
        mask: &'a [u8],
        yards: &'a [YardPlot],
    ) -> Self {
        let origin = crate::tiles::tile_origin(tile);
        let clearings = TREE_CLEARINGS.into_iter().filter(|circle| is_near(circle, origin, 99.0)).collect();
        Self { plan, tile, origin, roads, hits, mask, yards, plants: vec![], clearings }
    }

    pub fn plant_all(mut self) -> Vec<Plant> {
        let mapped_count = self.plant_mapped();
        self.plant_mars_field_shrubs();
        self.plant_greens(mapped_count);
        self.plant_courtyards();
        self.plant_yard_plots();
        self.plant_between_blocks();
        self.plant_wastelands();
        if length2(self.origin[0] + 250.0, self.origin[1] + 250.0) < 4200.0 {
            self.plants.iter_mut().for_each(|plant| plant.variant = avoid_tree_variant(plant.variant));
        }
        self.plant_around_lots();
        let [x, y] = self.origin;
        let mut plants = std::mem::take(&mut self.plants);
        plant_moscow_square(&mut plants, TileSquare { x, y, size: TILE_SIZE }, |x, y| self.is_plantable(x, y));
        self.plants = plants;
        self.remove_misplaced();
        self.plants
    }

    /// Газон ли в точке от угла плитки и нет ли рядом расчистки.
    fn is_plantable(&self, x: f64, y: f64) -> bool {
        let is_cleared = self.clearings.iter().any(|circle| {
            let (dx, dy) = (x + self.origin[0] - circle[0], y + self.origin[1] - circle[1]);
            dx * dx + dy * dy < circle[2] * circle[2]
        });
        if is_cleared {
            return false;
        }
        let cell = |v: f64| ((v * 256.0) / TILE_SIZE).floor().clamp(0.0, 255.0) as usize;
        let [red, green, blue] = [0, 1, 2].map(|channel| self.mask[(cell(TILE_SIZE - y) * 256 + cell(x)) * 4 + channel]);
        red > 200 && green < 40 && blue < 40
    }

    /// Газон ли в точке и в четырёх точках вокруг.
    fn is_plantable_around(&self, x: f64, y: f64, reach: f64) -> bool {
        [[0.0, 0.0], [reach, 0.0], [-reach, 0.0], [0.0, reach], [0.0, -reach]].into_iter().all(|[dx, dy]| self.is_plantable(x + dx, y + dy))
    }

    fn contains(&self, [x, y]: [f64; 2]) -> bool {
        let [left, bottom] = self.origin;
        x >= left && x < left + TILE_SIZE && y >= bottom && y < bottom + TILE_SIZE
    }

    /// Сажает в точку карты.
    fn plant(&mut self, [x, y]: [f64; 2], height: f64, variant: f64) {
        self.plants.push(Plant { x: x - self.origin[0], z: -(y - self.origin[1]), height, variant });
    }
}

/// Узлы сетки с шагом `step`, которая накрывает отрезок.
fn grid(from: f64, to: f64, step: f64) -> impl Iterator<Item = f64> + Clone {
    std::iter::successors(Some((from / step).floor() * step), move |v| Some(v + step)).take_while(move |&v| v < to)
}
