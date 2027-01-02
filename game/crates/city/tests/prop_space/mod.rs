//! Плитка, где дороги настоящие, а дома, газоны и дорожки выдуманы: по случайным числам от точки.
//! То же самое делает `openSpace` в `game/tools/props-reference.ts`.

use city::places::YardGround;
use city::props::SegmentGrid;
use city::props::scatter::StreetSpace;
use city::tiles::road_segments;
use shared::city::hash01;
use shared::math::length2;

use crate::plan_kit::PLAN;

pub struct MadeUpSpace {
    tile: usize,
    roads: SegmentGrid,
    pub occupied: Vec<([f64; 2], f64)>,
}

fn chance([x, y]: [f64; 2], cell: f64, salt: f64) -> f64 {
    hash01((x / cell).floor(), (y / cell).floor() + salt)
}

impl MadeUpSpace {
    pub fn new(tile: usize) -> Self {
        Self { tile, roads: SegmentGrid::new(road_segments(PLAN.roads_in(tile))), occupied: vec![] }
    }
}

impl StreetSpace for MadeUpSpace {
    fn is_near_road(&self, at: [f64; 2], gap: f64) -> bool {
        self.roads.is_near(at, gap)
    }

    fn is_on_lawn(&self, at: [f64; 2]) -> bool {
        chance(at, 30.0, 2.0) < 0.3
    }

    fn is_free(&self, at: [f64; 2], radius: f64, margin: f64) -> bool {
        let is_taken = |&([x, y], taken): &([f64; 2], f64)| length2(x - at[0], y - at[1]) < taken + radius;
        !self.roads.is_near(at, 0.25 + radius * 0.4) && !self.occupied.iter().any(is_taken) && chance(at, 2.0, 1.0) > 0.05 + margin * 0.1
    }

    fn occupy(&mut self, at: [f64; 2], radius: f64) {
        self.occupied.push((at, radius));
    }

    fn wall_distance(&self, [x, y]: [f64; 2], [dx, dy]: [f64; 2], reach: f64) -> f64 {
        let roll = hash01((x * 3.0 + dx * 50.0).floor(), (y * 3.0 + dy * 50.0).floor());
        (1.0 + roll * reach * 1.3).min(reach)
    }

    fn is_near_door(&self, at: [f64; 2], _: f64) -> bool {
        chance(at, 4.0, 3.0) < 0.2
    }

    fn breaks_snow_bank(&self, at: [f64; 2]) -> bool {
        chance(at, 3.0, 4.0) < 0.04
    }

    fn is_near_crossing(&self, at: [f64; 2]) -> bool {
        chance(at, 20.0, 5.0) < 0.05
    }

    fn is_obstructed(&self, at: [f64; 2], radius: f64) -> bool {
        chance(at, 2.0, 6.0) < 0.05 * radius
    }
}

/// Настоящая вода плитки.
pub fn is_in_water(tile: usize, [x, y]: [f64; 2]) -> bool {
    PLAN.city.water.get(&tile).into_iter().flatten().any(|pond| {
        let points: Vec<[f64; 2]> = pond.outline.as_chunks::<2>().0.iter().map(|point| point.map(f64::from)).collect();
        let crosses = |i: usize| {
            let (a, b) = (points[i], points[(i + points.len() - 1) % points.len()]);
            (a[1] > y) != (b[1] > y) && x < ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]) + a[0]
        };
        (0..points.len()).filter(|&i| crosses(i)).count() % 2 == 1
    })
}

impl YardGround for MadeUpSpace {
    fn is_near_road(&self, at: [f64; 2], gap: f64) -> bool {
        self.roads.is_near(at, gap)
    }

    fn is_taken(&self, at: [f64; 2], radius: f64) -> bool {
        self.is_obstructed(at, radius / 30.0)
    }

    fn hits_building(&self, at: [f64; 2], half: f64) -> bool {
        self.is_obstructed(at, half / 8.0)
    }

    fn is_in_water(&self, at: [f64; 2]) -> bool {
        is_in_water(self.tile, at)
    }

    fn wall_distance(&self, [x, y]: [f64; 2], direction: [f64; 2], reach: f64, min_height: f64) -> f64 {
        StreetSpace::wall_distance(self, [x + min_height, y], direction, reach)
    }
}
