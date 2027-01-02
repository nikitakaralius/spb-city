use shared::city::Road;
use shared::js::clamp;
use shared::math::length2;

use crate::tiles::CityPlan;

/// Отрезок соседней дороги.
#[derive(Clone, Copy, Debug)]
pub struct NearbySegment<'a> {
    pub road: &'a Road,
    pub start: [f64; 2],
    pub step: [f64; 2],
    pub length: f64,
    /// Высота в начале и в конце.
    pub heights: [f64; 2],
}

impl NearbySegment<'_> {
    pub fn end(&self) -> [f64; 2] {
        [self.start[0] + self.step[0], self.start[1] + self.step[1]]
    }
}

/// На что попадает край дороги.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RoadsideHit {
    pub is_on_carriageway: bool,
    pub is_on_pavement: bool,
    /// Рядом идёт дорога в ту же сторону.
    pub is_near_parallel: bool,
}

fn sidewalk_width(road: &Road) -> f64 {
    let is_nevsky = road.nevsky_half > 0;
    if road.class == 6 {
        0.0
    } else if road.is_bridge {
        bridge_sidewalk_width(road)
    } else if road.heights.is_some() && !is_nevsky {
        1.6
    } else {
        0.0
    }
}

pub(super) fn bridge_sidewalk_width(road: &Road) -> f64 {
    if road.nevsky_half > 0 {
        3.1
    } else if road.class == 5 {
        0.6
    } else if road.is_over_water {
        2.2
    } else {
        1.0
    }
}

/// Попадает ли точка на чужую дорогу. `outward`: в какую сторону от своей дороги смотрит край.
pub fn probe_crossings(
    road: &Road,
    nearby: &[NearbySegment<'_>],
    [x, y, z]: [f64; 3],
    outward: [f64; 2],
    direction: [f64; 2],
) -> RoadsideHit {
    let mut hit = RoadsideHit::default();
    let reach_z = if road.is_bridge { 1.3 } else { 0.12 };
    for segment in nearby.iter().filter(|segment| segment.road.index != road.index) {
        let NearbySegment { road: other, start, step: [dx, dy], length, heights } = *segment;
        let along = ((x - start[0]) * dx + (y - start[1]) * dy) / length;
        let half = other.width / 2.0;
        if along < -half || along > length + half {
            continue;
        }
        let t = clamp(along / length, 0.0, 1.0);
        let offset = [start[0] + dx * t - x, start[1] + dy * t - y];
        let distance = length2(offset[0], offset[1]);
        let edge = half + sidewalk_width(other);
        if distance > edge + 1.6 || (heights[0] + (heights[1] - heights[0]) * t - z).abs() > reach_z {
            continue;
        }
        let is_parallel = (direction[0] * dx + direction[1] * dy).abs() / length > 0.9;
        let outside = offset[0] * outward[0] + offset[1] * outward[1];
        if is_parallel && outside < -(half + 0.1) {
            continue;
        }
        let is_road = other.class != 6;
        hit.is_on_carriageway |= is_road && distance < half - 0.1;
        if along >= -0.3 && along <= length + 0.3 {
            hit.is_on_pavement |= distance < edge + 0.35 && !(road.class == 6 && outside < 0.3);
            hit.is_near_parallel |= is_road && is_parallel && distance < edge + 1.5 && outside > -0.2;
        }
    }
    hit
}

/// Отрезки других дорог плитки внутри прямоугольника.
pub fn nearby_segments<'a>(plan: &'a CityPlan, tile: usize, road: &Road, low: [f64; 2], high: [f64; 2]) -> Vec<NearbySegment<'a>> {
    let is_kept = |other: &&Road| other.index != road.index && !other.has_own_deck && (other.class > 0 || other.is_bridge);
    let mut found = Vec::new();
    for other in plan.roads_in(tile).filter(is_kept) {
        for i in 1..other.point_count() {
            let (a, b) = (other.point(i - 1), other.point(i));
            if (0..2).any(|axis| a[axis].max(b[axis]) < low[axis] || a[axis].min(b[axis]) > high[axis]) {
                continue;
            }
            let step = [b[0] - a[0], b[1] - a[1]];
            let length = length2(step[0], step[1]);
            if length > 0.05 {
                found.push(NearbySegment { road: other, start: a, step, length, heights: [other.height(i - 1), other.height(i)] });
            }
        }
    }
    found
}
