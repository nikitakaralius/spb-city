//! Что окружает тело: стены, парапеты, высота опоры, поребрик и вода.

use shared::city::Road;
use shared::math::clamp01;

use super::street::{EmbankmentWall, Street};
use super::wall_grids::WallGrids;
use crate::physics::rigid::{Parapet, RigidBody, Sidewalk};

const MAX_BODY_PARAPETS: usize = 6;
const SIDEWALK_HEIGHT: f64 = 0.15;
const ROAD_HEIGHT: f64 = 0.03;

/// Вода и время года вокруг предметов.
#[derive(Clone, Copy, Debug)]
pub(super) struct WaterState {
    pub level: f64,
    pub is_winter: bool,
}

fn parapets_around(body: &RigidBody, street: &dyn Street) -> Vec<Parapet> {
    let (x, y) = (body.place.x, -body.place.z);
    let reach = body.kind.bounding_radius + 0.7;
    let is_near = |wall: &&EmbankmentWall| {
        let EmbankmentWall { from, to, .. } = wall;
        from[0].min(to[0]) <= x + reach
            && from[0].max(to[0]) >= x - reach
            && from[1].min(to[1]) <= y + reach
            && from[1].max(to[1]) >= y - reach
    };
    let parapet = |wall: &EmbankmentWall| {
        let half = wall.thickness / 2.0;
        let end = |[x, y]: [f64; 2]| [x - wall.outward[0] * half, -(y - wall.outward[1] * half)];
        Parapet { from: end(wall.from), to: end(wall.to), thickness: wall.thickness, top: wall.top }
    };
    street.parapets(street.tile_of(x, y)).iter().filter(is_near).take(MAX_BODY_PARAPETS).map(parapet).collect()
}

fn segments(road: &Road) -> impl Iterator<Item = ([f64; 2], [f64; 2])> {
    (0..road.point_count().saturating_sub(1)).map(|index| {
        let (from, to) = (road.point(index), road.point(index + 1));
        (from, [to[0] - from[0], to[1] - from[1]])
    })
}

/// Ближайший край проезжей части: сколько до него (внутри дороги меньше нуля) и поребрик по нему.
fn road_edge(x: f64, y: f64, street: &dyn Street) -> (f64, Sidewalk) {
    let mut nearest = 1e9;
    let mut curb = Sidewalk { normal: [0.0; 2], offset: 0.0, height: SIDEWALK_HEIGHT };
    for road in street.roads_at(x, y).iter().map(|&road| &street.roads()[road]) {
        if road.class > 3 || (road.heights.is_some() && road.is_bridge) {
            continue;
        }
        let half = road.width / 2.0;
        for ([ax, ay], [dx, dy]) in segments(road) {
            if ax.min(ax + dx) > x + half + 3.0
                || ax.max(ax + dx) < x - half - 3.0
                || ay.min(ay + dy) > y + half + 3.0
                || ay.max(ay + dy) < y - half - 3.0
            {
                continue;
            }
            let t = clamp01(((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy + 1e-9));
            let (off_x, off_y) = (x - ax - dx * t, y - ay - dy * t);
            let distance = (off_x * off_x + off_y * off_y).sqrt();
            if distance - half < nearest {
                nearest = distance - half;
                if distance > 0.05 {
                    curb.normal = [off_x / distance, -off_y / distance];
                    curb.offset = (ax + dx * t) * curb.normal[0] - (ay + dy * t) * curb.normal[1] + half;
                }
            }
        }
    }
    (nearest, curb)
}

fn find_support(body: &mut RigidBody, street: &dyn Street, water: WaterState) {
    let (x, y, height) = (body.place.x, -body.place.z, body.place.y);
    let around = &mut body.around;
    around.sidewalk = None;
    around.is_over_water = false;
    if let Some(deck) = street.deck(x, y, height + 0.4)
        && deck < height + 1.2
    {
        around.ground = deck;
        return;
    }
    if street.is_water(x, y) {
        if water.is_winter && water.level < -1.0 && street.ice_cover(x, y) > 0.45 {
            around.ground = water.level + 0.05;
        } else {
            around.is_over_water = true;
            around.ground = -9.0;
        }
        return;
    }
    around.is_over_water = water.level > -0.1 && !water.is_winter;
    let (edge, curb) = road_edge(x, y, street);
    around.ground = if edge > 1.5 { SIDEWALK_HEIGHT } else { ROAD_HEIGHT };
    if (-1.5..=1.5).contains(&edge) {
        around.sidewalk = Some(curb);
    }
}

/// false: стены плитки ещё не готовы.
pub(super) fn survey(body: &mut RigidBody, grids: &mut WallGrids, street: &dyn Street, water: WaterState) -> bool {
    let is_ready = grids.collect(body, street);
    if is_ready {
        body.around.parapets = parapets_around(body, street);
        find_support(body, street, water);
    }
    is_ready
}

pub(super) fn is_on_road(x: f64, y: f64, street: &dyn Street) -> bool {
    let roads = street.roads_at(x, y).iter().map(|&road| &street.roads()[road]);
    roads.filter(|road| road.class <= 3).any(|road| {
        segments(road).any(|([ax, ay], [dx, dy])| {
            let t = clamp01(((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy + 1e-9));
            let (off_x, off_y) = (x - ax - dx * t, y - ay - dy * t);
            off_x * off_x + off_y * off_y < (road.width * road.width) / 4.0
        })
    })
}
