//! Что стоит в воде у берегов и под мостами: спуски набережных и опоры.

use std::sync::OnceLock;

use shared::city::{City, RailwayBridgeSpan, TILE_COUNT, TILE_SIZE, has_embankment_stairs, is_pier_excluded, tile_index_at};
use shared::js;
use shared::math::length2;

use super::cells::{around, neighbour_tile, tile_corner};
use super::piers::half_deck;
use super::road_index::RoadIndex;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterObstacle {
    pub x: f64,
    pub y: f64,
    pub direction: [f64; 2],
    pub half_length: f64,
    pub half_width: f64,
    /// Опора моста, а не спуск набережной.
    pub is_pier: bool,
}

impl WaterObstacle {
    fn reach(&self) -> f64 {
        length2(self.half_length, self.half_width)
    }

    fn contains(&self, x: f64, y: f64) -> bool {
        let (dx, dy, [along, across]) = (x - self.x, y - self.y, self.direction);
        (dx * along + dy * across).abs() < self.half_length && (dy * along - dx * across).abs() < self.half_width
    }
}

type PerTile = Box<[OnceLock<Vec<WaterObstacle>>]>;

/// Препятствия по плиткам. Считаются, когда плитка впервые понадобилась.
pub struct WaterObstacles {
    own: PerTile,
    near: PerTile,
    railway_bridge: OnceLock<RailwayBridgeSpan>,
}

fn empty_tiles() -> PerTile {
    (0..TILE_COUNT).map(|_| OnceLock::new()).collect()
}

fn add_stairs(obstacles: &mut Vec<WaterObstacle>, city: &City, roads: &[usize], tile: usize) {
    for area in city.water.get(&tile).into_iter().flatten() {
        let count = area.outline.len() / 2;
        let point = |index: usize| [f64::from(area.outline[index * 2]), f64::from(area.outline[index * 2 + 1])];
        for edge in 0..count {
            if area.bank_kinds[edge] != 2 || !has_embankment_stairs(&area.outline, edge, roads.iter().map(|&road| &city.roads[road])) {
                continue;
            }
            let (from, to) = (point(edge), point((edge + 1) % count));
            let length = length2(to[0] - from[0], to[1] - from[1]);
            let direction = [(to[0] - from[0]) / length, (to[1] - from[1]) / length];
            obstacles.push(WaterObstacle {
                x: (from[0] + to[0]) / 2.0 - direction[1] * 2.1,
                y: (from[1] + to[1]) / 2.0 + direction[0] * 2.1,
                direction,
                half_length: 11.1,
                half_width: 2.2,
                is_pier: false,
            });
        }
    }
}

fn add_piers(obstacles: &mut Vec<WaterObstacle>, city: &City, roads: &[usize], is_water: &dyn Fn(f64, f64) -> bool, tile: usize) {
    for road in roads.iter().map(|&road| &city.roads[road]) {
        let has_own_piers = road.name_index > 0 && matches!(city.name(road.name_index), "Дворцовый мост" | "Троицкий мост");
        if !road.is_bridge || !road.is_over_water || has_own_piers {
            continue;
        }
        let mut distances = vec![0.0];
        for index in 1..road.point_count() {
            let (from, to) = (road.point(index - 1), road.point(index));
            distances.push(distances[index - 1] + length2(to[0] - from[0], to[1] - from[1]));
        }
        let total = distances[distances.len() - 1];
        if total <= 90.0 {
            continue;
        }
        let spans = js::max(1.0, js::round(total / 48.0)) as usize;
        for span in 1..spans {
            let distance = (total * span as f64) / spans as f64;
            let mut segment = 0;
            while distances[segment + 1] < distance {
                segment += 1;
            }
            let length = js::or(distances[segment + 1] - distances[segment], 1.0);
            let t = (distance - distances[segment]) / length;
            let (from, to) = (road.point(segment), road.point(segment + 1));
            let (x, y) = (from[0] + (to[0] - from[0]) * t, from[1] + (to[1] - from[1]) * t);
            if tile_index_at(x, y) == Some(tile) && is_water(x, y) && !is_pier_excluded(road, x, y) {
                let (is_highway, half_deck) = (road.class == 0, half_deck(road));
                obstacles.push(WaterObstacle {
                    x,
                    y,
                    direction: [(to[0] - from[0]) / length, (to[1] - from[1]) / length],
                    half_length: if is_highway { 1.1 } else { 1.7 },
                    half_width: if is_highway { js::min(half_deck * 0.6, 4.6) } else { half_deck + 0.8 },
                    is_pier: true,
                });
            }
        }
    }
}

impl WaterObstacles {
    pub(super) fn new() -> Self {
        Self { own: empty_tiles(), near: empty_tiles(), railway_bridge: OnceLock::new() }
    }

    pub(super) fn in_tile(&self, city: &City, index: &RoadIndex, is_water: &dyn Fn(f64, f64) -> bool, tile: usize) -> &[WaterObstacle] {
        self.own[tile].get_or_init(|| {
            let mut obstacles = Vec::new();
            let roads = index.in_tile(Some(tile));
            add_stairs(&mut obstacles, city, roads, tile);
            add_piers(&mut obstacles, city, roads, is_water, tile);
            let railway = self.railway_bridge.get_or_init(|| RailwayBridgeSpan::new(is_water));
            for along in &railway.piers {
                let [x, y] = [0, 1].map(|axis| railway.start[axis] + railway.direction[axis] * along);
                if tile_index_at(x, y) == Some(tile) {
                    let (direction, half_width) = (railway.direction, railway.half_width + 2.0);
                    obstacles.push(WaterObstacle { x, y, direction, half_length: 3.4, half_width, is_pier: true });
                }
            }
            obstacles
        })
    }

    pub(super) fn is_blocked(
        &self,
        city: &City,
        index: &RoadIndex,
        is_water: &dyn Fn(f64, f64) -> bool,
        [x, y]: [f64; 2],
        only_piers: bool,
    ) -> bool {
        let Some(tile) = tile_index_at(x, y) else { return false };
        let near = self.near[tile].get_or_init(|| {
            let [left, bottom] = tile_corner(tile);
            let tiles = around().filter_map(|(column, row)| neighbour_tile(tile, column, row));
            let all = tiles.flat_map(|tile| self.in_tile(city, index, is_water, tile));
            let is_near = |obstacle: &&WaterObstacle| {
                let reach = obstacle.reach();
                obstacle.x > left - reach
                    && obstacle.x < left + TILE_SIZE + reach
                    && obstacle.y > bottom - reach
                    && obstacle.y < bottom + TILE_SIZE + reach
            };
            all.filter(is_near).copied().collect()
        });
        near.iter().any(|obstacle| (obstacle.is_pier || !only_piers) && obstacle.contains(x, y))
    }
}
