//! Плитка, где дороги настоящие, а дома, газоны и дорожки выдуманы: по случайным числам от точки.
//! То же самое делает `openSpace` в `game/tools/props-reference.ts`.

use city::props::SegmentGrid;
use city::props::scatter::StreetSpace;
use city::tiles::road_segments;
use shared::city::hash01;
use shared::math::length2;

use crate::plan_kit::PLAN;

pub struct MadeUpSpace {
    roads: SegmentGrid,
    pub occupied: Vec<([f64; 2], f64)>,
}

fn chance([x, y]: [f64; 2], cell: f64, salt: f64) -> f64 {
    hash01((x / cell).floor(), (y / cell).floor() + salt)
}

impl MadeUpSpace {
    pub fn new(tile: usize) -> Self {
        Self { roads: SegmentGrid::new(road_segments(PLAN.roads_in(tile))), occupied: vec![] }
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
        !self.is_near_road(at, 0.25 + radius * 0.4) && !self.occupied.iter().any(is_taken) && chance(at, 2.0, 1.0) > 0.05 + margin * 0.1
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
