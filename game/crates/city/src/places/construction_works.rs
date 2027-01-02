//! Стройки: железнодорожный мост через Неву с двумя кранами, заборы и леса вокруг домов.

use shared::city::{RAILWAY_BRIDGE_LINE, RailwayBridgeSpan, TILE_SIZE, tile_index_at};
use shared::js::{atan2, cos, max, or, round, sin};
use shared::math::length2;

use crate::geometry::houses::House;
use crate::geometry::is_inside_rings;
use crate::props::coat::{Coat, Vertex, matte};
use crate::props::shapes::{Frame, Shapes, lift};
use crate::tiles::{BuildingHits, CityPlan, TileMeshBuilder, nearest_road, road_segments, tile_origin};

const STEEL: Coat = matte(92.0, 112.0, 124.0);
const CONCRETE: Coat = matte(158.0, 156.0, 150.0);
const RAILING: Coat = matte(214.0, 120.0, 40.0);
const CRANE: Coat = matte(226.0, 176.0, 40.0);
const SCAFFOLD: Coat = matte(150.0, 150.0, 146.0);

fn is_in_tile([left, bottom]: [f64; 2], [x, y]: [f64; 2]) -> bool {
    x >= left && x < left + TILE_SIZE && y >= bottom && y < bottom + TILE_SIZE
}

/// Мост в координатах вдоль и поперёк.
struct Bridge {
    span: RailwayBridgeSpan,
    origin: [f64; 2],
    yaw: f64,
}

impl Bridge {
    fn length(&self) -> f64 {
        self.span.end_along - self.span.start_along
    }

    fn deck_height(&self, along: f64) -> f64 {
        let middle = (self.span.start_along + self.span.end_along) / 2.0;
        let t = ((along - middle) / self.length()) * 2.0;
        7.2 + 4.6 * (1.0 - t * t)
    }

    /// Ферма толще у опор.
    fn girder_depth(&self, along: f64) -> f64 {
        let phase = ((along - self.span.start_along) / self.length()) * f64::from(self.span.span_count) % 1.0;
        let t = 2.0 * (phase - 0.5).abs();
        1.9 + 2.1 * (t * t)
    }

    /// Точка на карте.
    fn at(&self, along: f64, across: f64) -> [f64; 2] {
        let ([x, y], [dx, dy]) = (self.span.start, self.span.direction);
        [x + dx * along - dy * across, y + dy * along + dx * across]
    }

    /// Точка плитки.
    fn local(&self, along: f64, across: f64) -> [f64; 2] {
        let [x, y] = self.at(along, across);
        [x - self.origin[0], y - self.origin[1]]
    }

    fn is_here(&self, along: f64, across: f64) -> bool {
        is_in_tile(self.origin, self.at(along, across))
    }

    fn add_segment(&self, mesh: &mut TileMeshBuilder, [from, to]: [f64; 2]) {
        let half_width = self.span.half_width;
        let [from_z, to_z] = [from, to].map(|along| self.deck_height(along));
        let (from_low, to_low) = (from_z - self.girder_depth(from), to_z - self.girder_depth(to - 0.01));
        let corner = |along: f64, across: f64, z: f64, normal: [f64; 3], coat: Coat, [u, v]: [f64; 2]| {
            Vertex::new(self.local(along, across), z, normal, coat).with_uv(u, v)
        };
        let uvs = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        for (side, [from_z, to_z], coat) in [(1.0, [from_z, to_z], CONCRETE), (-1.0, [from_low, to_low], STEEL)] {
            let normal = [0.0, side, 0.0];
            mesh.face([
                corner(from, -half_width * side, from_z, normal, coat, uvs[0]),
                corner(to, -half_width * side, to_z, normal, coat, uvs[1]),
                corner(to, half_width * side, to_z, normal, coat, uvs[2]),
                corner(from, half_width * side, from_z, normal, coat, uvs[3]),
            ]);
        }
        let [dx, dy] = self.span.direction;
        let (middle, half_length) = ((from + to) / 2.0, (to - from) / 2.0);
        for side in [1.0, -1.0] {
            let normal = [-dy * side, 0.0, -dx * side];
            let edge = half_width * side;
            let [a, b, c, d] = [
                corner(from, edge, from_low, normal, STEEL, uvs[0]),
                corner(to, edge, to_low, normal, STEEL, uvs[1]),
                corner(to, edge, to_z, normal, STEEL, uvs[2]),
                corner(from, edge, from_z, normal, STEEL, uvs[3]),
            ]
            .map(|corner| mesh.put(corner));
            mesh.quad(if side > 0.0 { [b, a, d, c] } else { [a, b, c, d] });
            let rail = self.local(middle, side * (half_width - 0.3));
            let z = (from_z + to_z) / 2.0;
            mesh.block(lift(rail, z + 0.95), self.yaw, [half_length, 0.04], 0.08, RAILING);
            mesh.block(lift(rail, z), self.yaw, [0.05, 0.05], 1.0, RAILING);
        }
    }

    /// Бетонный устой на берегу с торчащей арматурой.
    fn add_abutment(&self, mesh: &mut TileMeshBuilder, along: f64, outward: f64, deck: f64) {
        let half_width = self.span.half_width;
        mesh.block(lift(self.local(along, 0.0), -3.0), self.yaw, [1.6, half_width], deck + 2.6, CONCRETE);
        let mut across = -half_width + 1.0;
        while across < half_width {
            let rebar = self.local(along + outward, across);
            mesh.block(lift(rebar, deck - 0.6), self.yaw, [0.05, 0.05], 1.5, matte(120.0, 66.0, 40.0));
            across += 1.4;
        }
    }
}

fn is_water(plan: &CityPlan, at: [f64; 2]) -> bool {
    let ponds = tile_index_at(at[0], at[1]).and_then(|tile| plan.city.water.get(&tile)).into_iter().flatten();
    ponds
        .map(|pond| pond.outline.as_chunks::<2>().0.iter().map(|point| point.map(f64::from)).collect::<Vec<_>>())
        .any(|outline| is_inside_rings(&[outline], at))
}

/// Строит пролёты железнодорожного моста через Неву и два крана на берегах.
pub fn build_railway_bridge(mesh: &mut TileMeshBuilder, plan: &CityPlan, tile: usize) {
    let origin = tile_origin(tile);
    let [[x0, y0], [x1, y1]] = RAILWAY_BRIDGE_LINE;
    let [left, bottom] = origin;
    if x1 + 300.0 < left || x0 - 300.0 > left + TILE_SIZE || y1 + 300.0 < bottom || y0 - 300.0 > bottom + TILE_SIZE {
        return;
    }
    let span = RailwayBridgeSpan::new(|x, y| is_water(plan, [x, y]));
    let yaw = atan2(span.direction[1], span.direction[0]);
    let bridge = Bridge { span, origin, yaw };
    let (start, end) = (bridge.span.start_along, bridge.span.end_along);
    let count = round(bridge.length() / 12.0);
    let segment = bridge.length() / count;
    let count = count as u32;
    for i in 0..count {
        let from = start + f64::from(i) * segment;
        let to = from + segment;
        if !bridge.is_here((from + to) / 2.0, 0.0) {
            continue;
        }
        bridge.add_segment(mesh, [from, to]);
        if i == 0 {
            bridge.add_abutment(mesh, start, -1.2, bridge.deck_height(from));
        } else if i == count - 1 {
            bridge.add_abutment(mesh, end, 1.2, bridge.deck_height(to));
        }
    }
    for &pier in &bridge.span.piers {
        if bridge.is_here(pier, 0.0) {
            let (at, half_width) = (bridge.local(pier, 0.0), bridge.span.half_width);
            mesh.block(lift(at, -4.0), yaw, [3.4, half_width + 2.0], 5.4, CONCRETE);
            mesh.block(lift(at, 1.4), yaw, [2.2, half_width - 2.0], bridge.deck_height(pier) - 5.2, CONCRETE);
        }
    }
    for (along, across, mast, jib) in [(start - 16.0, 30.0, 46.0, 0.9), (end + 18.0, -30.0, 52.0, 3.6)] {
        if bridge.is_here(along, across) {
            add_crane(mesh, bridge.local(along, across), mast, jib);
        }
    }
}

/// Башенный кран. `mast`: высота башни, `jib`: поворот стрелы.
fn add_crane(mesh: &mut TileMeshBuilder, base: [f64; 2], mast: f64, jib: f64) {
    let [x, y] = base;
    let arm = Frame::new(base, jib);
    mesh.block([x, y, 0.0], 0.0, [3.0, 3.0], 0.8, CONCRETE);
    for (dx, dy) in [(-0.8, -0.8), (-0.8, 0.8), (0.8, -0.8), (0.8, 0.8)] {
        mesh.block([x + dx, y + dy, 0.8], 0.0, [0.09, 0.09], mast, CRANE);
    }
    let mut brace = 2.0;
    while brace < mast {
        for offset in [-0.8, 0.8] {
            mesh.block([x + offset, y, brace], 0.0, [0.05, 0.8], 0.1, CRANE);
            mesh.block([x, y + offset, brace], 0.0, [0.8, 0.05], 0.1, CRANE);
        }
        brace += 2.4;
    }
    let mut on_arm = |along: f64, z: f64, half: [f64; 2], height: f64, coat: Coat| {
        mesh.block([x + arm.cos * along, y + arm.sin * along, z], jib, half, height, coat);
    };
    on_arm(17.0, mast, [25.0, 0.5], 0.18, CRANE);
    on_arm(17.0, mast + 1.3, [25.0, 0.08], 0.12, CRANE);
    for along in (-7..42).step_by(3) {
        on_arm(f64::from(along), mast, [0.06, 0.06], 1.3, CRANE);
    }
    on_arm(-7.0, mast - 1.6, [1.6, 1.0], 1.7, matte(120.0, 120.0, 116.0));
    mesh.block(lift(arm.at(1.6, 1.2), mast - 1.8), jib, [0.8, 0.7], 1.7, matte(214.0, 216.0, 214.0));
    mesh.block([x, y, mast], 0.0, [0.2, 0.2], 6.0, CRANE);
    let hook = [x + arm.cos * 26.0, y + arm.sin * 26.0, mast - 22.0];
    mesh.block(hook, 0.0, [0.03, 0.03], 22.0, matte(40.0, 40.0, 42.0));
}

/// Что стоит вокруг дома.
#[derive(Clone, Copy, PartialEq)]
enum Barrier {
    Fence,
    Scaffold,
}

/// Место, вид и отступ от стен.
const SITES: [([f64; 2], Barrier, f64); 4] = [
    ([95.0, -3651.0], Barrier::Fence, 5.0),
    ([338.0, -8100.0], Barrier::Fence, 5.0),
    ([588.0, 262.0], Barrier::Scaffold, 1.1),
    ([599.0, 326.0], Barrier::Scaffold, 1.1),
];

/// Контур на `offset` шире.
fn expand(outline: &[[f64; 2]], offset: f64) -> Vec<[f64; 2]> {
    let count = outline.len();
    let normal = |from: usize, to: usize| {
        let (dx, dy) = (outline[to][0] - outline[from][0], outline[to][1] - outline[from][1]);
        let length = or(length2(dx, dy), 1.0);
        [dy / length, -dx / length]
    };
    let corner = |i: usize| {
        let (before, after) = (normal((i + count - 1) % count, i), normal(i, (i + 1) % count));
        let (x, y) = (before[0] + after[0], before[1] + after[1]);
        let miter = max(0.5, (x * x + y * y) / 2.0);
        [outline[i][0] + (x / miter) * offset, outline[i][1] + (y / miter) * offset]
    };
    (0..count).map(corner).collect()
}

/// Дом, чья середина ближе всего к точке, не дальше двенадцати метров.
fn find_building(plan: &CityPlan, tile: usize, [x, y]: [f64; 2]) -> Option<House<'_>> {
    let mut nearest = 12.0;
    let mut found = None;
    for house in plan.buildings_in(tile).map(|number| plan.house(number)).filter(|house| house.base() <= 2.25) {
        let outline = house.outline();
        let size = outline.len() as f64 * 2.0;
        let middle =
            outline.iter().fold([0.0, 0.0], |[sum_x, sum_y], point| [sum_x + (point[0] * 2.0) / size, sum_y + (point[1] * 2.0) / size]);
        let distance = length2(middle[0] - x, middle[1] - y);
        if distance < nearest {
            nearest = distance;
            found = Some(house);
        }
    }
    found
}

/// Ставит заборы и строительные леса вокруг домов. На дорогах и у соседних домов секций нет.
pub fn build_site_fences(mesh: &mut TileMeshBuilder, plan: &CityPlan, tile: usize, hits: &BuildingHits) {
    let origin = tile_origin(tile);
    let roads = road_segments(plan.roads_in(tile));
    let is_blocked = |at: [f64; 2]| nearest_road(&roads, at[0], at[1], 0.2).is_some() || hits.hits_square(at, 0.3);
    for (site, barrier, offset) in SITES {
        let Some(building) = Some(site).filter(|&site| is_in_tile(origin, site)).and_then(|site| find_building(plan, tile, site)) else {
            continue;
        };
        let corners = expand(&building.outline(), offset);
        let mut number = 0;
        for i in 0..corners.len() {
            let ([ax, ay], [bx, by]) = (corners[i], corners[(i + 1) % corners.len()]);
            let length = length2(bx - ax, by - ay);
            if length < 0.4 {
                continue;
            }
            let count = max(1.0, round(length / 2.5));
            let angle = atan2(by - ay, bx - ax);
            for k in 0..count as u32 {
                let t = (f64::from(k) + 0.5) / count;
                let at = [ax + (bx - ax) * t, ay + (by - ay) * t];
                if !is_blocked(at) {
                    let panel = Panel { at, angle, half: length / count / 2.0, number, origin };
                    match barrier {
                        Barrier::Fence => panel.add_fence(mesh),
                        Barrier::Scaffold => panel.add_scaffold(mesh, building.top() + 1.2),
                    }
                }
                number += 1;
            }
        }
    }
}

/// Секция забора или лесов.
struct Panel {
    /// Середина на карте.
    at: [f64; 2],
    angle: f64,
    half: f64,
    number: u32,
    origin: [f64; 2],
}

impl Panel {
    /// Точка плитки на `reach` наружу от стены.
    fn outward(&self, reach: f64) -> [f64; 2] {
        [self.at[0] + sin(self.angle) * reach - self.origin[0], self.at[1] - cos(self.angle) * reach - self.origin[1]]
    }

    fn post(&self) -> [f64; 2] {
        [self.at[0] - cos(self.angle) * self.half - self.origin[0], self.at[1] - sin(self.angle) * self.half - self.origin[1]]
    }

    fn add_fence(&self, mesh: &mut TileMeshBuilder) {
        let sheet = if self.number % 6 == 3 { matte(214.0, 218.0, 220.0) } else { matte(52.0, 96.0, 142.0) };
        let center = [self.at[0] - self.origin[0], self.at[1] - self.origin[1]];
        let [x, y] = self.post();
        mesh.block(lift(center, 0.25), self.angle, [self.half - 0.03, 0.025], 1.9, sheet);
        mesh.block([x, y, 0.12], self.angle, [0.04, 0.04], 2.1, matte(150.0, 154.0, 156.0));
        if self.number % 2 == 1 {
            let weight = [x + sin(self.angle) * 0.35, y - cos(self.angle) * 0.35, 0.12];
            mesh.block(weight, self.angle, [0.3, 0.3], 0.22, CONCRETE);
        }
    }

    fn add_scaffold(&self, mesh: &mut TileMeshBuilder, height: f64) {
        let center = [self.at[0] - self.origin[0], self.at[1] - self.origin[1]];
        mesh.block(lift(self.post(), 0.12), self.angle, [0.04, 0.04], height, SCAFFOLD);
        let mut level = 2.1;
        while level < height {
            mesh.block(lift(center, level), self.angle, [self.half, 0.5], 0.05, matte(140.0, 112.0, 76.0));
            mesh.block(lift(self.outward(0.45), level + 1.0), self.angle, [self.half, 0.025], 0.05, SCAFFOLD);
            level += 2.0;
        }
        if self.number * 7 % 9 > 1 {
            let net = matte(176.0, 190.0, 182.0);
            mesh.block(lift(self.outward(0.55), 2.1), self.angle, [self.half, 0.015], height - 2.3, net);
        }
    }
}
