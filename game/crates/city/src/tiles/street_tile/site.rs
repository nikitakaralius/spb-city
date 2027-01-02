use std::collections::HashMap;

use shared::city::{Road, TILE_COLUMNS, TILE_SIZE, tile_index_at};
use shared::js::or;
use shared::math::length2;

use crate::facades::HouseFacade;
use crate::geometry::is_inside_rings;
use crate::tiles::ground_mask::points_of;
use crate::tiles::{BuildingHits, CityPlan, GROUND_BASE, RoadSegment};

/// Плитка и то, что части улицы о ней спрашивают. Точки в координатах города.
pub(super) struct Site<'a> {
    pub plan: &'a CityPlan,
    pub tile: usize,
    pub origin: [f64; 2],
    /// Дороги плитки без тропинок.
    pub roads: Vec<&'a Road>,
    pub segments: Vec<RoadSegment>,
    pub hits: &'a BuildingHits,
    /// Обмеренные фасады домов плитки.
    pub facades: HashMap<usize, HouseFacade>,
}

/// Ближайшая точка на оси дороги.
pub(super) struct RoadSpot<'a> {
    pub at: [f64; 2],
    pub direction: [f64; 2],
    pub road: &'a Road,
    pub distance: f64,
}

/// Ребро контура: начало, направление, длина.
#[derive(Clone, Copy)]
pub(super) struct Side {
    pub from: [f64; 2],
    pub direction: [f64; 2],
    pub length: f64,
}

impl Side {
    pub fn of(ring: &[[f64; 2]], edge: usize) -> Self {
        Self::between(ring[edge], ring[(edge + 1) % ring.len()])
    }

    pub fn between(from: [f64; 2], to: [f64; 2]) -> Self {
        let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
        let length = length2(dx, dy);
        Self { from, direction: [dx / length, dy / length], length }
    }

    /// Наружу от стены дома.
    pub fn normal(&self) -> [f64; 2] {
        [self.direction[1], -self.direction[0]]
    }

    /// Точка в `along` метрах от начала.
    pub fn point(&self, along: f64) -> [f64; 2] {
        [self.from[0] + self.direction[0] * along, self.from[1] + self.direction[1] * along]
    }
}

pub(super) fn is_in_circle([x, y]: [f64; 2], [cx, cy, radius]: [f64; 3]) -> bool {
    length2(x - cx, y - cy) < radius
}

impl<'a> Site<'a> {
    pub fn is_in_tile(&self, [x, y]: [f64; 2]) -> bool {
        let [left, bottom] = self.origin;
        x >= left && x < left + TILE_SIZE && y >= bottom && y < bottom + TILE_SIZE
    }

    /// Точка города и высота в координатах сетки плитки.
    pub fn local(&self, [x, y]: [f64; 2], height: f64) -> [f64; 3] {
        [x - self.origin[0], height, -(y - self.origin[1])]
    }

    /// Плитка и четыре соседки по сторонам.
    pub fn tiles_beside(&self) -> impl Iterator<Item = usize> + use<> {
        const COLUMNS: isize = TILE_COLUMNS as isize;
        let tile = self.tile;
        [0, -1, 1, -COLUMNS, COLUMNS].into_iter().filter_map(move |step| tile.checked_add_signed(step))
    }

    /// Обмеренный фасад, закрывающий это ребро дома плитки.
    pub fn facade_at(&self, building: usize, edge: usize) -> Option<&HouseFacade> {
        self.facades.get(&building).filter(|facade| facade.covers(edge))
    }

    pub fn is_in_house(&self, at: [f64; 2]) -> bool {
        self.hits.is_inside(at, GROUND_BASE)
    }

    /// В воде ли точка, в том числе за краем плитки.
    pub fn is_in_water(&self, at: [f64; 2]) -> bool {
        let ponds = tile_index_at(at[0], at[1]).and_then(|tile| self.plan.city.water.get(&tile));
        ponds.into_iter().flatten().any(|pond| is_inside_rings(&[points_of(&pond.outline).collect::<Vec<_>>()], at))
    }

    /// Проезжие дороги, без дворовых.
    fn driveable(&self) -> impl Iterator<Item = &'a Road> {
        self.roads.iter().copied().filter(|road| road.class <= 4)
    }

    pub fn nearest_road(&self, at: [f64; 2], reach: f64) -> Option<RoadSpot<'a>> {
        let mut nearest: Option<RoadSpot<'a>> = None;
        for road in self.driveable() {
            for i in 1..road.point_count() {
                let (from, to) = (road.point(i - 1), road.point(i));
                let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
                let length_squared = or(dx * dx + dy * dy, 1.0);
                let t = (((at[0] - from[0]) * dx + (at[1] - from[1]) * dy) / length_squared).clamp(0.0, 1.0);
                let spot = [from[0] + dx * t, from[1] + dy * t];
                let distance = length2(spot[0] - at[0], spot[1] - at[1]);
                if distance < nearest.as_ref().map_or(reach, |nearest| nearest.distance) {
                    let length = length_squared.sqrt();
                    nearest = Some(RoadSpot { at: spot, direction: [dx / length, dy / length], road, distance });
                }
            }
        }
        nearest
    }

    /// На проезжей части или у самого её края.
    pub fn is_on_road(&self, at: [f64; 2]) -> bool {
        self.nearest_road(at, 30.0).is_some_and(|near| near.distance < near.road.width / 2.0 + 0.3)
    }

    /// На проезжей части любой дороги, а не только ближайшей.
    pub fn is_on_roadway(&self, [x, y]: [f64; 2]) -> bool {
        self.driveable().any(|road| {
            let reach = road.width / 2.0 + 0.1;
            (1..road.point_count()).any(|i| {
                let (from, to) = (road.point(i - 1), road.point(i));
                let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
                let t = (((x - from[0]) * dx + (y - from[1]) * dy) / or(dx * dx + dy * dy, 1.0)).clamp(0.0, 1.0);
                length2(from[0] + dx * t - x, from[1] + dy * t - y) < reach
            })
        })
    }
}
