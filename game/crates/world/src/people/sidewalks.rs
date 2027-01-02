use std::collections::HashMap;
use std::sync::Arc;

use shared::city::Road;
use shared::js::{max, min, or};
use shared::math::{clamp, length2, lerp};

use super::crowd::person::{WalkRoad, YardPath};
use super::street::StreetWorld;

/// Точка тротуара: место, длина отрезка дороги и его направление.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SidewalkPoint {
    pub place: [f64; 2],
    pub length: f64,
    pub direction: [f64; 2],
}

/// Где на дороге искать тротуар.
#[derive(Clone, Copy, Debug)]
pub struct SidewalkSpot {
    pub segment: usize,
    pub along: f64,
    /// 1 или -1
    pub side: f64,
}

/// Как человек держится на тротуаре: сдвиг вбок и поджатие стеной.
#[derive(Clone, Copy, Debug, Default)]
pub struct SidewalkManner {
    pub lateral_offset: f64,
    pub wall_inset: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum RoadKey {
    Street(usize),
    Yard(u64),
}

impl From<&WalkRoad> for RoadKey {
    fn from(road: &WalkRoad) -> Self {
        match road {
            WalkRoad::Street(index) => Self::Street(*index),
            WalkRoad::Yard(path) => Self::Yard(path.number),
        }
    }
}

/// Тротуары: сколько места сбоку дорог (запоминается) и тропинки ближних дворов.
#[derive(Clone, Debug, Default)]
pub struct Sidewalks {
    offsets: HashMap<(RoadKey, i32), f64>,
    yards: Vec<Arc<YardPath>>,
}

impl Sidewalks {
    /// Тропинки дворов поменялись: плитки загрузились или ушли.
    pub fn set_yards(&mut self, yards: Vec<Arc<YardPath>>) {
        self.offsets.retain(|(road, _), _| match road {
            RoadKey::Street(_) => true,
            RoadKey::Yard(number) => yards.iter().any(|path| path.number == *number),
        });
        self.yards = yards;
    }

    pub fn yards(&self) -> &[Arc<YardPath>] {
        &self.yards
    }

    /// Тропинки, у которых в этом месте есть точка.
    pub fn yards_at(&self, [x, y]: [f64; 2], except: &WalkRoad) -> Vec<(WalkRoad, usize)> {
        let others = self.yards.iter().map(|path| WalkRoad::Yard(path.clone())).filter(|road| road != except);
        others
            .filter_map(|road| {
                let WalkRoad::Yard(path) = &road else { return None };
                let point = (0..path.road.point_count()).find(|&i| {
                    let [px, py] = path.road.point(i);
                    (px - x).abs() < 1.2 && (py - y).abs() < 1.2
                })?;
                Some((road, point))
            })
            .collect()
    }

    /// Сколько места для пешехода сбоку дороги, ноль: негде.
    pub fn offset(&mut self, world: &dyn StreetWorld, walk_road: &WalkRoad, spot: SidewalkSpot) -> f64 {
        let road = walk_road.road(world.streets());
        let SidewalkSpot { segment, along, side } = spot;
        if road.nevsky_half > 0 {
            return if side > 0.0 {
                0.0
            } else if road.is_bridge || road.height(segment) > 0.3 {
                2.6
            } else {
                9.0
            };
        }
        if road.is_bridge {
            return 9.0;
        }
        let ([start_x, start_y], [end_x, end_y]) = (road.point(segment), road.point(segment + 1));
        let length = or(length2(end_x - start_x, end_y - start_y), 0.01);
        let piece = clamp(along, 0.0, length) / 4.0;
        let key = (RoadKey::from(walk_road), (((segment * 2) as i32 + i32::from(side > 0.0)) << 10) + piece as i32);
        if let Some(&offset) = self.offsets.get(&key) {
            return offset;
        }
        let direction = [(end_x - start_x) / length, (end_y - start_y) / length];
        let sample_start = piece.floor() * 4.0;
        let is_dry = |candidate: f64| {
            [-1.5, 2.0, 5.5].into_iter().all(|shift| {
                let along = clamp(sample_start + shift, 0.0, length);
                let across = (road.width / 2.0 + candidate + 0.8) * side;
                let x = start_x + direction[0] * along - direction[1] * across;
                let y = start_y + direction[1] * along + direction[0] * across;
                !world.is_water(x, y) || world.deck_height(x, y, 2.0).is_some_and(|height| height > -5.0)
            })
        };
        let offset = [3.1, 2.3, 1.5, 0.9, 0.5].into_iter().find(|&candidate| is_dry(candidate)).unwrap_or(0.0);
        self.offsets.insert(key, offset);
        offset
    }

    pub fn point(&mut self, world: &dyn StreetWorld, walk_road: &WalkRoad, spot: SidewalkSpot, manner: SidewalkManner) -> SidewalkPoint {
        let SidewalkSpot { segment, along, side } = spot;
        let SidewalkManner { lateral_offset, wall_inset } = manner;
        let road = walk_road.road(world.streets());
        let offset = if road.class == 4 {
            max(if wall_inset == 0.0 { 0.35 } else { 0.0 }, road.width / 2.0 - 0.5 + lateral_offset * 0.2 - wall_inset)
        } else if road.is_bridge {
            road.width / 2.0 + 0.9
        } else {
            let free = or(self.offset(world, walk_road, spot), 0.3);
            let limit = or(road.max_sidewalk_offset.unwrap_or(0.0), 9.0);
            road.width / 2.0 + max(0.3, min(min(1.5 + lateral_offset, limit), free) - wall_inset)
        };
        point_beside(road, segment, along, offset * side)
    }
}

fn point_beside(road: &Road, segment: usize, along: f64, offset: f64) -> SidewalkPoint {
    let ([start_x, start_y], [end_x, end_y]) = (road.point(segment), road.point(segment + 1));
    let length = or(length2(end_x - start_x, end_y - start_y), 0.01);
    let direction = [(end_x - start_x) / length, (end_y - start_y) / length];
    let place =
        [lerp(start_x, end_x, along / length) - direction[1] * offset, lerp(start_y, end_y, along / length) + direction[0] * offset];
    SidewalkPoint { place, length, direction }
}
