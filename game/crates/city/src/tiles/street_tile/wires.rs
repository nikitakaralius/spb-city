mod supports;

use std::collections::HashMap;

use shared::js::{cos, max, min, or, round, sign, sin};
use shared::math::{length2, length3};

use self::supports::find_support;
use super::site::{Side, Site, is_in_circle};
use crate::geometry::clip::Path;
use crate::geometry::roads::TrackLine;
use crate::tiles::{TileMeshBuilder, cap_height_near_bridge, is_on_bridge_approach, touches_bridge_approach};

/// Точка провода: место в городе и высота.
type Spot = [f64; 3];

/// Провода высоковольтных линий.
pub(super) fn add_power_wires(decals: &mut TileMeshBuilder, site: &Site<'_>) {
    for wire in site.plan.power_wires.in_tile(site.tile) {
        add_wire(decals, site, wire.from, wire.to);
    }
}

/// Отрезок провода, если его середина в плитке.
fn add_wire(decals: &mut TileMeshBuilder, site: &Site<'_>, [ax, ay, az]: Spot, [bx, by, bz]: Spot) {
    const WIRE: i16 = 25;
    let (az, bz) = (cap_height_near_bridge([ax, ay], az), cap_height_near_bridge([bx, by], bz));
    let length = length3(bx - ax, by - ay, bz - az);
    if length < 0.3 || !site.is_in_tile([(ax + bx) / 2.0, (ay + by) / 2.0]) {
        return;
    }
    let tangent = [(bx - ax) / length, (bz - az) / length, -(by - ay) / length];
    let (start, end) = (site.local([ax, ay], az), site.local([bx, by], bz));
    let corners = [(start, 1.0), (start, -1.0), (end, -1.0), (end, 1.0)];
    let [a, b, c, d] = corners.map(|(at, side)| decals.add_vertex(at, WIRE, tangent, [26.0, 27.0, 30.0], [0.0, side]));
    decals.add_quad(a, b, c, d);
}

/// Какие линии сходятся концами: трамвай с трамваем, улицы одной ширины и одинакового движения друг с другом.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Group {
    Tram,
    Street { width: u64, is_one_way: bool },
}

/// Линия, над которой идут провода.
struct Route {
    path: Vec<Spot>,
    /// Сдвиги проводов вбок от линии.
    offsets: Vec<f64>,
    wire_height: f64,
    /// С какого расстояния искать опору и на какой высоте держится растяжка.
    support_reach: f64,
    support_height: f64,
    group: Group,
}

struct Network<'a> {
    ground: &'a mut TileMeshBuilder,
    decals: &'a mut TileMeshBuilder,
    site: &'a Site<'a>,
    blocks: &'a [Path],
    /// Сколько линий сходится в конце.
    ends: HashMap<([i64; 2], Group), u32>,
}

/// Контактная сеть трамвая и троллейбуса с растяжками к домам и столбам.
pub(super) fn add_contact_network(
    ground: &mut TileMeshBuilder,
    decals: &mut TileMeshBuilder,
    site: &Site<'_>,
    blocks: &[Path],
    tracks: &[TrackLine],
) {
    let tram = tracks.iter().map(|track| Route {
        path: track.points.clone(),
        offsets: vec![0.0],
        wire_height: 5.7,
        support_reach: 3.0,
        support_height: 5.95,
        group: Group::Tram,
    });
    let routes: Vec<Route> = tram.chain(trolley_routes(site)).collect();
    let mut ends = HashMap::new();
    for route in &routes {
        for end in [0, route.path.len() - 1] {
            *ends.entry(route.end_key(end)).or_default() += 1;
        }
    }
    let mut network = Network { ground, decals, site, blocks, ends };
    for route in &routes {
        network.anchor_ends(route);
        network.hang_wires(route);
    }
}

/// Троллейбус ходит по широким улицам не дальше шести с половиной километров от центра.
fn trolley_routes(site: &Site<'_>) -> Vec<Route> {
    let [left, bottom] = site.origin;
    if length2(left + 250.0, bottom + 250.0) > 6500.0 {
        return vec![];
    }
    let has_trolley = |road: &&shared::city::Road| {
        matches!(road.class, 1 | 2) && road.width >= 10.0 && !road.is_short_network && !site.plan.is_skipped_bridge(road)
    };
    let route = |road: &shared::city::Road| {
        let offset = road.width / 2.0 - 3.4;
        let mut offsets = vec![offset - 0.3, offset + 0.3];
        if !road.is_one_way {
            offsets.extend([-offset - 0.3, -offset + 0.3]);
        }
        Route {
            path: (0..road.point_count()).map(|i| [road.point(i)[0], road.point(i)[1], road.height(i)]).collect(),
            offsets,
            wire_height: 5.6,
            support_reach: road.width / 2.0 + 0.9,
            support_height: 5.9,
            group: Group::Street { width: road.width.to_bits(), is_one_way: road.is_one_way },
        }
    };
    site.roads.iter().copied().filter(has_trolley).map(route).collect()
}

fn side_of(offset: f64) -> f64 {
    or(sign(offset), 1.0)
}

impl Route {
    fn end_key(&self, end: usize) -> ([i64; 2], Group) {
        let [x, y, _] = self.path[end];
        ([x, y].map(|v| round(v * 2.0) as i64), self.group)
    }

    fn edge(&self, start: usize) -> Side {
        let ([ax, ay, _], [bx, by, _]) = (self.path[start], self.path[start + 1]);
        Side::between([ax, ay], [bx, by])
    }
}

impl Network<'_> {
    fn wire(&mut self, from: Spot, to: Spot) {
        add_wire(self.decals, self.site, from, to);
    }

    fn support(&mut self, from: Spot, direction: [f64; 2], route: &Route) -> Option<f64> {
        find_support(self.ground, self.site, self.blocks, from, direction, route.support_reach, route.support_height + 0.7)
    }

    /// Растягивает свободные концы проводов к опорам.
    fn anchor_ends(&mut self, route: &Route) {
        let last = route.path.len() - 1;
        for (end, inner) in [(0, 0), (last, last - 1)] {
            let [x, y, z] = route.path[end];
            if !self.site.is_in_tile([x, y]) || self.ends[&route.end_key(end)] > 1 {
                continue;
            }
            let ([ax, ay, _], [bx, by, _]) = (route.path[inner], route.path[inner + 1]);
            let length = or(length2(bx - ax, by - ay), 1.0);
            let (dx, dy) = ((bx - ax) / length, (by - ay) / length);
            let mut sides: Vec<f64> = vec![];
            for side in route.offsets.iter().map(|&offset| side_of(offset)) {
                if !sides.contains(&side) {
                    sides.push(side);
                }
            }
            for side in sides {
                let found = [0.0, 0.6, -0.6, 1.1, -1.1].into_iter().find_map(|swing| {
                    let (c, s) = (cos(swing), sin(swing));
                    let out = [-dy * side * c + dx * s, dx * side * c + dy * s];
                    self.support([x, y, z], out, route).map(|reach| (out, reach))
                });
                let Some((out, reach)) = found else { continue };
                for &offset in route.offsets.iter().filter(|&&offset| side_of(offset) == side) {
                    let wire = [x - dy * offset, y + dx * offset, z + route.wire_height];
                    self.wire(wire, [x + out[0] * reach, y + out[1] * reach, z + route.support_height + 0.7]);
                }
            }
        }
    }

    fn hang_wires(&mut self, route: &Route) {
        let is_low_piece_short = touches_bridge_approach(self.site.origin);
        let mut next_span = 8.0;
        for i in 0..route.path.len() - 1 {
            let edge = route.edge(i);
            if edge.length < 0.2 {
                continue;
            }
            let (from_z, to_z) = (route.path[i][2], route.path[i + 1][2]);
            let piece = if from_z + to_z < 0.6 && is_low_piece_short { 6.0 } else { 40.0 };
            let pieces = max(1.0, (edge.length / piece).ceil());
            let miters = [i.checked_sub(1), Some(i + 1)].map(|other| miter(route, edge, other));
            for &offset in &route.offsets {
                let mut k = 0.0;
                while k < pieces {
                    let from = (edge.length * k) / pieces + if k > 0.0 { 0.0 } else { offset * -miters[0] };
                    let to = (edge.length * (k + 1.0)) / pieces - if k == pieces - 1.0 { offset * miters[1] } else { 0.0 };
                    let spot = |along: f64, step: f64| {
                        let ([x, y], [dx, dy]) = (edge.from, edge.direction);
                        let height = from_z + ((to_z - from_z) * step) / pieces + route.wire_height;
                        [x + dx * along - dy * offset, y + dy * along + dx * offset, height]
                    };
                    self.wire(spot(from, k), spot(to, k + 1.0));
                    k += 1.0;
                }
            }
            while next_span < edge.length {
                self.add_cross_span(route, edge, next_span, [from_z, to_z]);
                next_span += 30.0;
            }
            next_span -= edge.length;
        }
    }

    /// Поперечная растяжка, если с обеих сторон есть опора.
    fn add_cross_span(&mut self, route: &Route, edge: Side, along: f64, [from_z, to_z]: [f64; 2]) {
        let [x, y] = edge.point(along);
        let [dx, dy] = edge.direction;
        let z = from_z + ((to_z - from_z) * along) / edge.length;
        let is_view_kept =
            |spot: &shared::landmarks::Clearing| spot.wire_radius.is_some_and(|radius| is_in_circle([x, y], [spot.x, spot.y, radius]));
        if !self.site.is_in_tile([x, y])
            || (z < 0.6 && is_on_bridge_approach([x, y], 1.5))
            || self.site.plan.clear_spots.iter().any(is_view_kept)
        {
            return;
        }
        let Some(left) = self.support([x, y, z], [-dy, dx], route) else { return };
        let Some(right) = self.support([x, y, z], [dy, -dx], route) else { return };
        let (low, high) = (z + route.support_height, z + route.support_height + 0.7);
        self.wire([x - dy * left, y + dx * left, high], [x, y, low]);
        self.wire([x, y, low], [x + dy * right, y - dx * right, high]);
    }
}

/// На сколько сдвинутый провод короче или длиннее у поворота на соседний отрезок.
fn miter(route: &Route, edge: Side, other: Option<usize>) -> f64 {
    let Some(other) = other.filter(|&other| other + 1 < route.path.len()) else { return 0.0 };
    let ([ax, ay, _], [bx, by, _]) = (route.path[other], route.path[other + 1]);
    let (dx, dy, [dir_x, dir_y]) = (bx - ax, by - ay, edge.direction);
    let length = or(length2(dx, dy), 1.0);
    let bend = 1.0 + (dir_x * dx + dir_y * dy) / length;
    if bend < 0.5 { 0.0 } else { max(-1.5, min(1.5, (dir_x * dy - dir_y * dx) / length / bend)) }
}
