use shared::city::GreenPolygon;
use shared::math::length2;

use super::{YardGround, YardPlot, find_yards};
use crate::geometry::is_inside_rings;
use crate::geometry::roads::is_near_track;
use crate::props::SegmentGrid;
use crate::tiles::{
    BuildingHits, CityPlan, MASK_CLEARINGS, RoadSegment, TREE_CLEARINGS, TileLot, YARD_CLEARINGS, road_segments, tile_origin,
};

/// Земля настоящей плитки: что на ней уже занято.
struct TileGround<'a> {
    plan: &'a CityPlan,
    tile: usize,
    hits: &'a BuildingHits,
    roads: SegmentGrid,
    paths: SegmentGrid,
    /// Парковки, концы проходов и расчистки: место и радиус.
    taken: Vec<[f64; 3]>,
    greens: Vec<Vec<[f64; 2]>>,
}

/// Площадки во дворах плитки.
pub fn tile_yards(plan: &CityPlan, tile: usize, hits: &BuildingHits) -> Vec<YardPlot> {
    find_yards(tile_origin(tile), &TileGround::new(plan, tile, hits))
}

impl<'a> TileGround<'a> {
    fn new(plan: &'a CityPlan, tile: usize, hits: &'a BuildingHits) -> Self {
        const WIDE_PATH: u8 = 3;
        let paths = plan.paths.in_tile(tile).flat_map(|path| {
            let half_width = if path.kind == WIDE_PATH { 2.2 } else { 1.0 };
            path.points().zip(path.points().skip(1)).map(move |(from, to)| RoadSegment { from, to, half_width, class: 0 })
        });
        let mut taken: Vec<_> =
            plan.lots.in_tile(tile).map(|TileLot { lot, .. }| [lot.x, lot.y, length2(lot.length, lot.width) / 2.0]).collect();
        for passage in plan.passages_in(tile) {
            let points = passage.path.as_chunks::<2>().0;
            taken.extend(points.first().into_iter().chain(points.last()).map(|[x, y]| [*x, *y, 6.0]));
        }
        taken.extend(MASK_CLEARINGS.iter().chain(&YARD_CLEARINGS).chain(&TREE_CLEARINGS));
        taken.extend(plan.clear_spots.iter().map(|spot| [spot.x, spot.y, spot.radius]));
        let outline = |green: &GreenPolygon| green.outline.as_chunks::<2>().0.iter().map(|point| point.map(f64::from)).collect();
        let greens = plan.city.greens.get(&tile).into_iter().flatten().filter(|green| !green.is_hole).map(outline).collect();
        let roads = SegmentGrid::new(road_segments(plan.roads_in(tile)));
        Self { plan, tile, hits, roads, paths: SegmentGrid::new(paths), taken, greens }
    }
}

impl YardGround for TileGround<'_> {
    fn is_near_road(&self, at: [f64; 2], gap: f64) -> bool {
        self.roads.is_near(at, gap)
    }

    fn is_taken(&self, at: [f64; 2], radius: f64) -> bool {
        self.paths.is_near(at, radius)
            || is_near_track(self.plan, self.tile, at, radius + 1.5)
            || self.taken.iter().any(|[x, y, reach]| length2(x - at[0], y - at[1]) < reach + radius)
            || self.greens.iter().any(|outline| is_inside_rings(&[outline], at))
    }

    fn hits_building(&self, at: [f64; 2], half: f64) -> bool {
        self.hits.hits_square(at, half)
    }

    fn is_in_water(&self, at: [f64; 2]) -> bool {
        self.hits.is_in_pond(at)
    }

    fn wall_distance(&self, from: [f64; 2], direction: [f64; 2], reach: f64, min_height: f64) -> f64 {
        self.hits.ray(from, direction, reach, min_height)
    }
}
