use shared::math::length2;

use super::StreetSpace;
use crate::geometry::roads::is_near_track;
use crate::props::{Lamp, SegmentGrid};
use crate::tiles::{BuildingHits, CityPlan, GROUND_BASE, YARD_CLEARINGS, is_on_bridge_approach, road_segments, tile_origin};

/// Круг на карте: середина и радиус.
pub type Circle = ([f64; 2], f64);

/// Что на улице плитки уже стоит к тому времени, когда расставляют мелочь. Точки на карте.
#[derive(Clone, Debug, Default)]
pub struct Placed {
    /// Знаки, остановки, скамейки, памятники, входы в метро.
    pub occupied: Vec<Circle>,
    /// Крыльца и двери метро.
    pub doors: Vec<[f64; 2]>,
    pub cars: Vec<[f64; 2]>,
}

/// Настоящая плитка: дороги, дома, вода, дорожки и всё, что на ней уже стоит.
pub struct TileSpace<'a, Lawn> {
    plan: &'a CityPlan,
    tile: usize,
    hits: &'a BuildingHits,
    roads: SegmentGrid,
    placed: Placed,
    /// Газон ли в этой точке: знает маска земли.
    is_lawn: Lawn,
}

impl<'a, Lawn: Fn([f64; 2]) -> bool> TileSpace<'a, Lawn> {
    pub fn new(plan: &'a CityPlan, tile: usize, hits: &'a BuildingHits, lamps: &[Lamp], mut placed: Placed, is_lawn: Lawn) -> Self {
        const TREE: u8 = 0;
        let [left, bottom] = tile_origin(tile);
        let trees = plan.street_nodes.in_tile(tile).filter(|node| node.kind == TREE);
        placed.occupied.extend(trees.map(|tree| ([tree.x, tree.y], 0.8)));
        placed.occupied.extend(lamps.iter().map(|lamp| ([lamp.at[0] + left, bottom - lamp.at[2]], 0.7)));
        Self { plan, tile, hits, roads: SegmentGrid::new(road_segments(plan.roads_in(tile))), placed, is_lawn }
    }

    /// Конец прохода сквозь дом ближе пяти метров.
    fn is_near_passage(&self, [x, y]: [f64; 2]) -> bool {
        self.plan.passages_in(self.tile).any(|passage| {
            let ends = [&passage.path[..2], &passage.path[passage.path.len() - 2..]];
            ends.iter().any(|end| length2(end[0] - x, end[1] - y) < 5.0)
        })
    }
}

impl<Lawn: Fn([f64; 2]) -> bool> StreetSpace for TileSpace<'_, Lawn> {
    fn is_near_road(&self, at: [f64; 2], gap: f64) -> bool {
        self.roads.is_near(at, gap)
    }

    fn is_on_lawn(&self, at: [f64; 2]) -> bool {
        (self.is_lawn)(at)
    }

    fn is_free(&self, at: [f64; 2], radius: f64, margin: f64) -> bool {
        let [x, y] = at;
        let is_taken = |&([taken_x, taken_y], taken): &Circle| {
            let (reach, dx, dy) = (taken + radius, taken_x - x, taken_y - y);
            dx * dx + dy * dy < reach * reach
        };
        !self.roads.is_near(at, 0.25 + radius * 0.4)
            && !is_on_bridge_approach(at, radius)
            && !self.plan.clear_spots.iter().any(|spot| length2(x - spot.x, y - spot.y) < spot.radius + radius + margin)
            && !self.placed.occupied.iter().any(is_taken)
            && !YARD_CLEARINGS.iter().any(|[spot_x, spot_y, reach]| length2(x - spot_x, y - spot_y) < *reach)
            && !is_near_track(self.plan, self.tile, at, 1.9 + radius)
            && !self.hits.hits_square(at, radius + 0.25)
            && !self.is_near_passage(at)
    }

    fn occupy(&mut self, at: [f64; 2], radius: f64) {
        self.placed.occupied.push((at, radius));
    }

    fn wall_distance(&self, from: [f64; 2], direction: [f64; 2], reach: f64) -> f64 {
        self.hits.ray(from, direction, reach, 2.0)
    }

    fn is_near_door(&self, [x, y]: [f64; 2], radius: f64) -> bool {
        self.placed.doors.iter().any(|door| length2(door[0] - x, door[1] - y) < radius)
    }

    fn breaks_snow_bank(&self, at: [f64; 2]) -> bool {
        is_near_track(self.plan, self.tile, at, 1.6) || self.hits.is_inside(at, GROUND_BASE) || self.hits.is_in_pond(at)
    }

    fn is_near_crossing(&self, at: [f64; 2]) -> bool {
        let reach = |kind: u8| match kind {
            2 => 9.0,
            3 => 12.0,
            _ => f64::NEG_INFINITY,
        };
        let mut nodes = self.plan.street_nodes.in_tile(self.tile);
        nodes.any(|node| length2(node.x - at[0], node.y - at[1]) < reach(node.kind)) || self.is_near_passage(at)
    }

    fn is_obstructed(&self, at: [f64; 2], radius: f64) -> bool {
        let [x, y] = at;
        self.hits.hits_square(at, radius)
            || self.placed.cars.iter().any(|car| (car[0] - x).abs() < 3.0 && (car[1] - y).abs() < 3.0)
            || self.plan.paths.in_tile(self.tile).flat_map(|path| path.points()).any(|point| length2(point[0] - x, point[1] - y) < 2.5)
    }
}
