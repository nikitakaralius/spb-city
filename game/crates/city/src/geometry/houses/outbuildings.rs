use super::canopy::path_segments;
use super::outline::{edges, length_of};
use super::{House, OutlineMetrics, Ring};
use crate::geometry::is_inside_rings;
use crate::tiles::{CityPlan, RoadSegment, bounds_of, nearest_road, road_segments};

struct Neighbour {
    bounds: [f64; 4],
    outline: Ring,
    number: usize,
    style: u8,
}

/// Дороги с дорожками и дома плитки: по ним сарай выбирает, куда смотреть дверью.
pub struct NeighbourHouses {
    pub roads: Vec<RoadSegment>,
    houses: Vec<Neighbour>,
}

impl NeighbourHouses {
    pub fn in_tile(plan: &CityPlan, tile: usize) -> Self {
        let mut roads = road_segments(plan.roads_in(tile));
        roads.extend(path_segments(plan, tile, |_| 1.6));
        let houses = plan.buildings_in(tile).map(|number| plan.house(number)).filter(|house| house.base() <= 2.0).map(|house| {
            let outline = house.outline();
            Neighbour { bounds: bounds_of(outline.iter().copied()), outline, number: house.number, style: house.style() }
        });
        Self { roads, houses: houses.collect() }
    }

    /// Стоит ли в точке другой дом.
    pub fn is_taken(&self, [x, y]: [f64; 2], own: usize) -> bool {
        self.houses.iter().any(|house| {
            let [x0, y0, x1, y1] = house.bounds;
            house.number != own && x > x0 && x < x1 && y > y0 && y < y1 && is_inside_rings(&[house.outline.as_slice()], [x, y])
        })
    }

    /// Рядом стоит такой же сарай.
    pub fn has_shed_near(&self, metrics: &OutlineMetrics, own: usize) -> bool {
        let reach = metrics.half_length + 7.0;
        self.houses.iter().any(|house| {
            let [x0, y0, x1, y1] = house.bounds;
            let is_near = ((x0 + x1) / 2.0 - metrics.x).abs() < reach && ((y0 + y1) / 2.0 - metrics.y).abs() < reach;
            house.number != own && house.style == 7 && is_near
        })
    }
}

/// Что это за хозяйственная постройка: 1 гаражи, 2 сарай, 3 киоск, 5 ангар, 8 цех, 0 прочее.
pub fn outbuilding_variant(
    house: House<'_>,
    metrics: &OutlineMetrics,
    height: f64,
    roads: &[RoadSegment],
    around: &NeighbourHouses,
    center_distance: f64,
) -> u8 {
    let area = metrics.area;
    let roll = house.roll(1.0);
    if height > 6.0 && area > 120.0 {
        return 8;
    }
    if height > 6.0 || height < 2.2 || area < 7.0 {
        return 0;
    }
    if area > 4500.0 && metrics.width > 14.0 && center_distance > 9000.0 {
        return 5;
    }
    if area > 70.0 && metrics.width < 8.5 {
        return 1;
    }
    let is_kiosk = area < 30.0 && roll < 0.6 && nearest_road(roads, metrics.x, metrics.y, 18.0).is_some_and(|road| road.class < 4);
    if is_kiosk {
        3
    } else if !around.has_shed_near(metrics, house.number) && area < 90.0 && roll < 0.5 {
        2
    } else {
        1
    }
}

struct Side {
    edge: usize,
    length: f64,
    normal: [f64; 2],
    middle: [f64; 2],
}

impl Side {
    fn place(&self, offset: f64) -> [f64; 2] {
        [self.middle[0] + self.normal[0] * offset, self.middle[1] + self.normal[1] * offset]
    }

    fn clearance(&self, offset: f64, roads: &[RoadSegment]) -> f64 {
        let [x, y] = self.place(offset);
        nearest_road(roads, x, y, 40.0).map_or(40.0, |road| road.distance.max(0.0))
    }
}

/// Рёбра, на которых двери или ворота.
pub fn entrance_edges(
    house: House<'_>,
    [style, variant]: [u8; 2],
    ring: &[[f64; 2]],
    metrics: &OutlineMetrics,
    roads: &[RoadSegment],
    around: &NeighbourHouses,
) -> Vec<usize> {
    let side = |(edge, (a, b)): (usize, ([f64; 2], [f64; 2]))| {
        let length = length_of((a, b));
        let normal = [(b[1] - a[1]) / length, -(b[0] - a[0]) / length];
        (length >= 2.2).then(|| Side { edge, length, normal, middle: [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0] })
    };
    let sides: Vec<Side> = edges(ring).enumerate().filter_map(side).collect();
    let longest = sides.iter().fold(0.0, |longest: f64, side| longest.max(side.length));
    let is_taken = |side: &Side, offset: f64| around.is_taken(side.place(offset), house.number);
    if style == 7 && variant == 1 && metrics.area > 70.0 {
        let far = metrics.width * 1.05 + 2.0;
        let has_gates = |side: &&Side| {
            let is_end = side.length < longest * 0.3 && metrics.half_length > metrics.half_width * 1.8;
            let faces_back = metrics.width < 4.6 && side.clearance(2.0, &around.roads) > side.clearance(-far, &around.roads) + 1.0;
            side.length >= 5.5 && !is_end && !is_taken(side, 2.2) && !faces_back
        };
        return sides.iter().filter(has_gates).map(|side| side.edge).collect();
    }
    let score = |side: &Side| {
        if style == 7 && variant < 3 {
            let is_long = side.length > longest * 0.85 && metrics.half_length > metrics.half_width * 1.25;
            side.clearance(2.5, &around.roads) + if is_taken(side, 2.0) { 1000.0 } else { 0.0 } + if is_long { 4.0 } else { 0.0 }
        } else {
            let weight = if matches!(style, 4 | 5) { 1.0 } else { 2.0 };
            side.clearance(2.0, roads) * 0.6 - side.length * weight + if is_taken(side, 3.0) { 60.0 } else { 0.0 }
        }
    };
    let is_small_shed = style == 7 && variant < 3;
    let candidates = sides.iter().filter(|side| !is_small_shed || side.length <= 9.0).map(|side| (score(side), side.edge));
    let best = candidates.fold((1e9, None), |best, (score, edge)| if score < best.0 { (score, Some(edge)) } else { best });
    best.1.into_iter().collect()
}
