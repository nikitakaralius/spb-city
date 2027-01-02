//! Фонари: вдоль дорог, по дорожкам скверов и на эстакаде ЗСД.

use std::f64::consts::PI;

use shared::city::{Road, TILE_SIZE, hash01};
use shared::js::{atan2, clamp, min, round};
use shared::math::length2;

use super::SegmentGrid;
use crate::geometry::is_inside_rings;
use crate::geometry::roads::{NearbySegment, is_near_track, nearby_segments, probe_crossings};
use crate::tiles::{BuildingHits, CityPlan, RoadSegment, is_on_bridge_approach, road_segments, tile_origin, touches_bridge_approach};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, wincode::SchemaRead, wincode::SchemaWrite)]
pub enum LampKind {
    /// Обычный в центре.
    Central = 0,
    /// Обычный дальше от центра.
    Outer = 1,
    /// Узорный, на парадных улицах.
    Ornate = 2,
    /// На эстакаде ЗСД.
    Highway = 3,
}

impl LampKind {
    fn near_center([x, y]: [f64; 2]) -> Self {
        if length2(x, y) < 5200.0 { Self::Central } else { Self::Outer }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct Lamp {
    /// Место от угла плитки: на восток, вверх и на юг.
    pub at: [f64; 3],
    /// Куда смотрит светильник.
    pub angle: f64,
    /// Ширина широкой дороги, метры. У остальных ноль.
    pub road_width: u32,
    pub kind: LampKind,
}

impl Lamp {
    /// Угол вместе с шириной дороги: одно число для видеокарты.
    pub fn packed_angle(&self) -> f64 {
        if self.road_width == 0 { self.angle } else { self.angle + f64::from(self.road_width) * PI * 2.0 }
    }
}

const ORNATE_STREETS: [&str; 6] =
    ["Невский проспект", "Большая Морская улица", "Малая Морская улица", "Сенатская площадь", "улица Рубинштейна", "Владимирский проспект"];

/// Идёт ли рядом набережная Мойки: у неё своя ограда.
pub fn is_near_moika_road<'a>(plan: &CityPlan, roads: impl IntoIterator<Item = &'a Road>, [x, y]: [f64; 2]) -> bool {
    roads.into_iter().any(|road| {
        plan.city.name(road.name_index).contains("реки Мойки")
            && (1..road.point_count()).any(|i| {
                let (a, b) = (road.point(i - 1), road.point(i));
                let [dx, dy] = [b[0] - a[0], b[1] - a[1]];
                let t = along_segment([x, y], a, [dx, dy]);
                length2(x - a[0] - dx * t, y - a[1] - dy * t) < 13.0
            })
    })
}

/// Доля отрезка, ближайшая к точке.
fn along_segment([x, y]: [f64; 2], [ax, ay]: [f64; 2], [dx, dy]: [f64; 2]) -> f64 {
    let squared = dx * dx + dy * dy;
    clamp(((x - ax) * dx + (y - ay) * dy) / if squared == 0.0 { 1.0 } else { squared }, 0.0, 1.0)
}

/// Отрезок ломаной, вдоль которого идут фонари.
#[derive(Clone, Copy)]
struct Stretch {
    start: [f64; 2],
    step: [f64; 2],
    length: f64,
    /// Единичное направление.
    direction: [f64; 2],
}

impl Stretch {
    fn between(start: [f64; 2], end: [f64; 2]) -> Self {
        let step = [end[0] - start[0], end[1] - start[1]];
        let length = length2(step[0], step[1]);
        Self { start, step, length, direction: [step[0] / length, step[1] / length] }
    }

    /// Точка на доле `t`, сдвинутая влево от направления.
    fn beside(&self, t: f64, offset: f64, side: f64) -> [f64; 2] {
        let [dx, dy] = self.direction;
        [self.start[0] + self.step[0] * t - dy * offset * side, self.start[1] + self.step[1] * t + dx * offset * side]
    }

    /// Поворот фонаря, который стоит слева от направления и светит на дорогу.
    fn facing(&self, side: f64) -> f64 {
        atan2(-self.direction[0] * side, -self.direction[1] * side)
    }
}

/// Место у края мощёной площадки.
struct EdgeSpot {
    at: [f64; 2],
    normal: [f64; 2],
    distance: f64,
}

struct PavementEdges {
    spots: Vec<EdgeSpot>,
    /// Расстояние до края площадки изнутри.
    depth: f64,
}

/// Расставляет фонари одной плитки.
struct LampPlacer<'a> {
    plan: &'a CityPlan,
    tile: usize,
    origin: [f64; 2],
    hits: &'a BuildingHits,
    roads: SegmentGrid,
    lamps: Vec<Lamp>,
}

/// Фонари плитки.
pub fn street_lamps(plan: &CityPlan, tile: usize, hits: &BuildingHits) -> Vec<Lamp> {
    let origin = tile_origin(tile);
    let roads = SegmentGrid::new(road_segments(plan.roads_in(tile)));
    let mut placer = LampPlacer { plan, tile, origin, hits, roads, lamps: vec![] };
    for road in plan.roads_in(tile) {
        if road.class > 4 || (road.class == 0 && road.heights.is_none()) {
            continue;
        }
        let is_highway = road.width >= 14.0 && road.heights.is_some() && plan.city.name(road.name_index) == "ЗСД";
        if plan.skips_diameter_lamps && is_highway {
            placer.light_highway(road);
        } else {
            placer.light_road(road);
        }
    }
    placer.light_paths();
    let mut lamps = placer.lamps;
    if touches_bridge_approach(origin) {
        lamps.retain(|lamp| lamp.at[1] != 0.0 || !is_on_bridge_approach([lamp.at[0] + origin[0], origin[1] - lamp.at[2]], 0.4));
    }
    lamps
}

impl LampPlacer<'_> {
    fn is_in_tile(&self, [x, y]: [f64; 2]) -> bool {
        let [left, bottom] = self.origin;
        x >= left && x < left + TILE_SIZE && y >= bottom && y < bottom + TILE_SIZE
    }

    fn light_highway(&mut self, road: &Road) {
        let mut next = 27.0;
        for i in 1..road.point_count() {
            let stretch = Stretch::between(road.point(i - 1), road.point(i));
            let Stretch { length, direction: [dx, dy], .. } = stretch;
            if length < 0.5 {
                continue;
            }
            while next < length {
                let t = next / length;
                let [x, y] = stretch.beside(t, road.width / 2.0 - 3.8, -1.0);
                if self.is_in_tile([x, y]) {
                    let (from, to) = (road.height(i - 1), road.height(i));
                    self.lamps.push(Lamp {
                        at: [x - self.origin[0], from + (to - from) * t + 1.2, self.origin[1] - y],
                        angle: atan2(-dy, -dx),
                        road_width: 14,
                        kind: LampKind::Highway,
                    });
                }
                next += 36.0;
            }
            next -= length;
        }
    }

    fn light_road(&mut self, road: &Road) {
        let everywhere = [f64::NEG_INFINITY; 2];
        let nearby = if road.is_bridge { nearby_segments(self.plan, self.tile, road, everywhere, [f64::INFINITY; 2]) } else { vec![] };
        let has_both_sides = road.width > 13.0 && !road.is_one_way;
        let mut next = hash01(road.index as f64, 3.0) * 20.0;
        let mut passed = 0.0;
        let mut side = 1.0;
        for i in 1..road.point_count() {
            let stretch = Stretch::between(road.point(i - 1), road.point(i));
            while next < passed + stretch.length {
                let t = (next - passed) / stretch.length;
                let height = if road.heights.is_some() { road.height(i - 1) + (road.height(i) - road.height(i - 1)) * t } else { 0.0 };
                if has_both_sides {
                    self.place_by_road(road, &nearby, &stretch, t, height, 1.0);
                    self.place_by_road(road, &nearby, &stretch, t, height, -1.0);
                } else {
                    self.place_by_road(road, &nearby, &stretch, t, height, side);
                }
                side = -side;
                next += if has_both_sides { 34.0 } else { 27.0 };
            }
            passed += stretch.length;
        }
    }

    fn place_by_road(&mut self, road: &Road, nearby: &[NearbySegment<'_>], stretch: &Stretch, t: f64, height: f64, side: f64) {
        let has_both_sides = road.width > 13.0 && !road.is_one_way;
        let offset = road.width / 2.0 + if road.is_bridge { 1.7 } else { 0.9 };
        let [left, bottom] = self.origin;
        let [dx, dy] = stretch.direction;
        let is_near_track = |at, radius| is_near_track(self.plan, self.tile, at, radius);

        let mut side = side;
        let [mut x, mut y] = stretch.beside(t, offset, side);
        if x < left - 18.0 || x > left + TILE_SIZE + 18.0 || y < bottom - 18.0 || y > bottom + TILE_SIZE + 18.0 {
            return;
        }
        if is_near_track([x, y], 2.4) {
            if has_both_sides {
                return;
            }
            side = -side;
            [x, y] = stretch.beside(t, offset, side);
            if is_near_track([x, y], 2.4) {
                return;
            }
        }
        let is_on_road =
            |[x, y]: [f64; 2]| self.roads.is_near([x, y], 0.2) || self.roads.is_near([x - dy * side * 1.7, y + dx * side * 1.7], 0.0);
        let is_on_ground = road.heights.is_none();
        for _ in 0..6 {
            if !is_on_ground || !is_on_road([x, y]) {
                break;
            }
            x -= dy * 2.5 * side;
            y += dx * 2.5 * side;
        }
        let at = [x, y];
        if !self.is_in_tile(at) || (is_on_ground && is_on_road(at)) || is_near_track(at, 2.2) {
            return;
        }
        let is_raised = road.is_bridge || height > 0.6;
        if !is_raised && (self.hits.is_in_pond(at) || self.hits.hits_square(at, 0.3) || self.hits.is_inside(at, 32)) {
            return;
        }
        if road.is_bridge {
            let hit = probe_crossings(road, nearby, [x, y, height], [-dy * side, dx * side], [dx, dy]);
            if hit.is_on_carriageway || hit.is_near_parallel {
                return;
            }
        }
        let is_crowded = self.lamps.iter().any(|lamp| {
            let (east, south) = (lamp.at[0] - x + left, lamp.at[2] + y - bottom);
            east.abs() < 11.0 && south.abs() < 11.0 && length2(east, south) < 11.0
        });
        if is_crowded {
            return;
        }
        let is_wide = road.width > 9.5 || (road.class < 3 && road.width > 7.0);
        let is_ornate = ORNATE_STREETS.contains(&self.plan.city.name(road.name_index));
        self.lamps.push(Lamp {
            at: [x - left, height, -(y - bottom)],
            // с нулём минус ноль становится обычным, как в старой игре
            angle: stretch.facing(side) + 0.0,
            road_width: if is_wide { round(min(road.width, 40.0)) as u32 } else { 0 },
            kind: if is_ornate { LampKind::Ornate } else { LampKind::near_center(at) },
        });
    }

    fn light_paths(&mut self) {
        const MOST: usize = 51;
        let plan = self.plan;
        let paths = || plan.paths.in_tile(self.tile);
        let segments = |is_lit: bool| {
            paths().filter(move |path| (path.kind == 0) == is_lit).flat_map(|path| {
                let half_width = match path.kind {
                    0 => 1.0,
                    1 => 2.5,
                    _ => 2.0,
                };
                path.points().zip(path.points().skip(1)).map(move |(from, to)| RoadSegment { from, to, half_width, class: 3 })
            })
        };
        let other_paths = SegmentGrid::new(segments(false));
        let lit_paths = SegmentGrid::new(segments(true));
        let [left, bottom] = self.origin;
        let has_room = |lamps: &[Lamp], [x, y]: [f64; 2], gap: f64| {
            let (east, south) = (x - left, bottom - y);
            let inside = 1.0..TILE_SIZE - 1.0;
            inside.contains(&east)
                && inside.contains(&-south)
                && lamps.iter().all(|lamp| length2(lamp.at[0] - east, lamp.at[2] - south) > gap)
                && !self.roads.is_near([x, y], 0.4)
                && !other_paths.is_near([x, y], 0.4)
                && !lit_paths.is_near([x, y], 0.25)
                && !self.hits.is_in_pond([x, y])
                && !self.hits.hits_square([x, y], 1.0)
        };

        let mut lamps = std::mem::take(&mut self.lamps);
        let most = lamps.len() + MOST;
        for path in paths().filter(|path| path.kind == 0) {
            let Some(first) = path.points().next() else { continue };
            let mut next = 8.0 + hash01(round(first[0]), round(first[1])) * 8.0;
            let mut passed = 0.0;
            let mut side = 1.0;
            for (from, to) in path.points().zip(path.points().skip(1)) {
                let stretch = Stretch::between(from, to);
                let [dx, dy] = stretch.direction;
                while next < passed + stretch.length && lamps.len() < most {
                    let t = (next - passed) / stretch.length;
                    next += 30.0;
                    let [x, y] = stretch.beside(t, 1.7, side);
                    let (inner_x, inner_y) = (left + 1.0..left + TILE_SIZE - 1.0, bottom + 1.0..bottom + TILE_SIZE - 1.0);
                    if !inner_x.contains(&x) || !inner_y.contains(&y) {
                        continue;
                    }
                    let kind = LampKind::near_center([x, y]);
                    let lamp = |[x, y]: [f64; 2], angle| Lamp { at: [x - left, 0.0, bottom - y], angle, road_width: 0, kind };
                    let middle = [from[0] + stretch.step[0] * t, from[1] + stretch.step[1] * t];
                    let edges = self.pavement_edges(middle).or_else(|| self.pavement_edges([x, y]));
                    if let Some(PavementEdges { spots, depth }) = &edges {
                        if let Some(spot) = spots.iter().find(|spot| has_room(&lamps, spot.at, 20.0)) {
                            lamps.push(lamp(spot.at, atan2(spot.normal[1], -spot.normal[0])));
                            continue;
                        }
                        if *depth < 45.0 {
                            continue;
                        }
                    }
                    if has_room(&lamps, [x, y], 22.0) {
                        lamps.push(lamp([x, y], stretch.facing(side)));
                        side = -side;
                        continue;
                    }
                    let across = [x + dy * 3.4 * side, y - dx * 3.4 * side];
                    if edges.is_none() && has_room(&lamps, across, 22.0) {
                        lamps.push(lamp(across, atan2(dx * side, dy * side)));
                    }
                }
                passed += stretch.length;
            }
        }
        self.lamps = lamps;
    }

    /// Места у краёв площадки, внутри которой лежит точка: ближние первыми.
    fn pavement_edges(&self, at: [f64; 2]) -> Option<PavementEdges> {
        let areas: Vec<_> = self.plan.ground_areas.in_tile(self.tile).collect();
        let rings = areas
            .chunk_by(|_, next| next.is_hole)
            .filter(|polygon| !polygon[0].is_hole)
            .map(|polygon| polygon.iter().map(|area| &area.outline).collect::<Vec<_>>())
            .find(|rings| is_inside_rings(rings, at))?;
        let mut edges = PavementEdges { spots: vec![], depth: 1e9 };
        for ring in rings {
            edges.add_ring(at, ring, 0.45, true);
        }
        for green in self.plan.city.greens.get(&self.tile).into_iter().flatten() {
            if green.is_hole || matches!(green.kind, 4..=6) {
                continue;
            }
            let outline: Vec<_> = green.outline.as_chunks::<2>().0.iter().map(|point| point.map(f64::from)).collect();
            if !is_inside_rings(&[&outline], at) {
                edges.add_ring(at, &outline, -0.5, false);
            }
        }
        edges.spots.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        Some(edges)
    }
}

impl PavementEdges {
    /// `inset`: насколько отступить от края к точке.
    fn add_ring(&mut self, [x, y]: [f64; 2], ring: &[[f64; 2]], inset: f64, is_own: bool) {
        for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
            let step = [b[0] - a[0], b[1] - a[1]];
            if step[0] * step[0] + step[1] * step[1] < 4.0 {
                continue;
            }
            let t = along_segment([x, y], *a, step);
            let (edge_x, edge_y) = (a[0] + step[0] * t, a[1] + step[1] * t);
            let distance = length2(x - edge_x, y - edge_y);
            if is_own {
                self.depth = min(self.depth, distance);
            }
            if distance < 16.0 && distance > 0.01 {
                let normal = [(x - edge_x) / distance, (y - edge_y) / distance];
                self.spots.push(EdgeSpot { at: [edge_x + normal[0] * inset, edge_y + normal[1] * inset], normal, distance });
            }
        }
    }
}
