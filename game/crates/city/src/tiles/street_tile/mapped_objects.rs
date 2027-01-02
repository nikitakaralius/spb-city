use shared::city::{StreetNode, TILE_COLUMNS, TILE_COUNT, hash01};
use shared::js::{atan2, max, min, round};
use shared::math::length2;

use super::models::{StreetModel, StreetModels};
use super::site::{RoadSpot, Side, Site, is_in_circle};
use crate::geometry::roads::is_near_track;
use crate::landmarks::city_landmarks::is_at_new_station_site;
use crate::landmarks::summer_garden::is_in_summer_garden;
use crate::tiles::YARD_CLEARINGS;

const PAVEMENT: f64 = 0.15;

/// Объекты с карты: остановки, метро, памятники.
pub(super) fn place_mapped_objects(site: &Site<'_>, models: &mut StreetModels) {
    for node in site.plan.street_nodes.in_tile(site.tile) {
        let at = [node.x, node.y];
        if !site.is_in_tile(at) || YARD_CLEARINGS.iter().any(|&circle| is_in_circle(at, circle)) {
            continue;
        }
        match node.kind {
            2 => place_bus_stop(site, models, node),
            4 => place_metro_entrance(site, models, node),
            5.. => place_monument(site, models, node),
            _ => {}
        }
    }
}

fn place_monument(site: &Site<'_>, models: &mut StreetModels, node: &StreetNode) {
    let at = [node.x, node.y];
    let (model, half) = if node.kind == 5 { (StreetModel::Statue, 1.6) } else { (StreetModel::Bust, 0.6) };
    if is_in_summer_garden(node.x, node.y) || site.hits.hits_square(at, half) {
        return;
    }
    let road = site.nearest_road(at, 70.0).filter(|near| near.distance > 1.0);
    let angle = road.map_or(0.0, |near| atan2(near.at[0] - node.x, -(near.at[1] - node.y)));
    models.add(site, model, at, 0.1, angle, hash01(node.x, node.y));
}

/// Остановка у края ближайшей дороги.
fn place_bus_stop(site: &Site<'_>, models: &mut StreetModels, node: &StreetNode) {
    const PROBE: [[f64; 2]; 5] = [[-2.0, -0.6], [2.0, -0.6], [2.0, 0.6], [-2.0, 0.6], [2.9, 0.6]];
    let Some(near) = site.nearest_road([node.x, node.y], 30.0) else { return };
    let (mut dx, mut dy) = (node.x - near.at[0], node.y - near.at[1]);
    let mut length = length2(dx, dy);
    if length < 0.5 {
        (dx, dy, length) = (near.direction[1], -near.direction[0], 1.0);
    }
    dx /= length;
    dy /= length;
    let offset = near.road.width / 2.0 + 1.9;
    let (at, angle) = ([near.at[0] + dx * offset, near.at[1] + dy * offset], atan2(-dx, dy));
    if !site.hits.hits_at_offsets(at, angle, PROBE) {
        models.add(site, StreetModel::BusStop, at, PAVEMENT, angle, hash01(node.x, node.y));
    }
}

/// Стена, в которой вход в метро: середина дверей, нормаль и во сколько раз двери уже обычных.
struct EntranceWall {
    at: [f64; 2],
    normal: [f64; 2],
    scale: f64,
}

/// Ближайшая к точке метро стена дома, не дальше метра.
fn find_entrance_wall(site: &Site<'_>, [x, y]: [f64; 2]) -> Option<EntranceWall> {
    const COLUMNS: isize = TILE_COLUMNS as isize;
    let around = (-1..=1).flat_map(|row| (-1..=1).map(move |column| column + row * COLUMNS));
    let tiles = around.filter_map(|step| site.tile.checked_add_signed(step)).filter(|&tile| tile < TILE_COUNT);
    let (mut wall, mut nearest) = (None, 1.1);
    for house in tiles.flat_map(|tile| site.plan.buildings_in(tile)).map(|number| site.plan.house(number)) {
        let [first_x, first_y] = house.first_point();
        let is_far = (first_x - x).abs() > 190.0 || (first_y - y).abs() > 190.0;
        if house.base() > 2.25 || house.top() - house.base() < 3.0 || is_far {
            continue;
        }
        let outline = house.outline();
        for i in 0..outline.len() {
            let (from, to) = (outline[i], outline[(i + 1) % outline.len()]);
            let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
            let edge = Side::between(from, to);
            if edge.length < 4.0 {
                continue;
            }
            let along = ((x - from[0]) * dx + (y - from[1]) * dy) / edge.length;
            let across = ((x - from[0]) * dy - (y - from[1]) * dx).abs() / edge.length;
            if along >= -1.0 && along <= edge.length + 1.0 && across < nearest {
                nearest = across;
                let scale = min(1.0, (edge.length - 0.2) / 5.5);
                let center = max(2.75 * scale, min(edge.length - 2.75 * scale, along));
                wall = Some(EntranceWall { at: edge.point(center), normal: edge.normal(), scale });
            }
        }
    }
    wall
}

/// Вход в метро: двери в стене дома, иначе спуск под землю или павильон.
fn place_metro_entrance(site: &Site<'_>, models: &mut StreetModels, node: &StreetNode) {
    let at = [node.x, node.y];
    if is_at_new_station_site(node.x, node.y) {
        return;
    }
    let near = site.nearest_road(at, 60.0);
    if let Some(wall) = find_entrance_wall(site, at) {
        let is_placed = place_doors(site, models, &wall);
        if is_placed || wall.scale < 1.0 || !models.get(StreetModel::MetroDoors).is_empty() {
            return;
        }
    } else if let Some(near) = &near
        && near.distance > near.road.width / 2.0 + 3.0
        && near.distance < 40.0
        && place_stairs(site, models, at, near)
    {
        return;
    }
    place_pavilion(site, models, at, near.as_ref());
}

fn place_doors(site: &Site<'_>, models: &mut StreetModels, wall: &EntranceWall) -> bool {
    let ([x, y], [nx, ny]) = (wall.at, wall.normal);
    let distance_to = |[other_x, other_y]: [f64; 2]| length2(other_x - x, other_y - y);
    let is_taken = models.get(StreetModel::MetroDoors).iter().any(|doors| distance_to(doors.place(site.origin)) < 6.0);
    if is_taken || site.is_in_house([x + nx * 1.2, y + ny * 1.2]) || site.is_on_road([x + nx * 1.6, y + ny * 1.6]) {
        return false;
    }
    models.add_scaled(site, StreetModel::MetroDoors, wall.at, PAVEMENT, atan2(nx, -ny), [wall.scale, 1.0, 1.0], 0.0);
    models.retain(StreetModel::Porch, |porch| distance_to(porch.place(site.origin)) >= 9.0);
    true
}

fn place_stairs(site: &Site<'_>, models: &mut StreetModels, [x, y]: [f64; 2], near: &RoadSpot<'_>) -> bool {
    let push = max(0.0, near.road.width / 2.0 + 5.6 - near.distance);
    let (nx, ny) = ((x - near.at[0]) / near.distance, (y - near.at[1]) / near.distance);
    let at = [x + nx * push, y + ny * push];
    let [dx, dy] = near.direction;
    let mut along = -4.6;
    while along < 5.0 {
        for out in [-2.2, 0.0, 2.2] {
            let corner = [at[0] + dx * along + nx * out, at[1] + dy * along + ny * out];
            let is_on_track = || is_near_track(site.plan, site.tile, corner, 2.0);
            if site.is_in_house(corner) || site.is_on_road(corner) || is_on_track() || site.is_in_water(corner) {
                return false;
            }
        }
        along += 1.5;
    }
    let is_near = |[other_x, other_y]: [f64; 2]| length2(other_x - at[0], other_y - at[1]) < 11.0;
    if models.get(StreetModel::MetroStairs).iter().any(|stairs| is_near(stairs.place(site.origin))) {
        return false;
    }
    let side = if hash01(round(x), round(y)) < 0.5 { 1.0 } else { -1.0 };
    models.add(site, StreetModel::MetroStairs, at, PAVEMENT, atan2(dx * side, -dy * side), 0.0);
    true
}

/// Павильон сдвигается к дороге, пока не выйдет из дома.
fn place_pavilion(site: &Site<'_>, models: &mut StreetModels, [x, y]: [f64; 2], near: Option<&RoadSpot<'_>>) {
    let mut at = [x, y];
    if let Some(near) = near {
        let mut step = 0.0;
        while step < near.distance && site.hits.hits_square(at, 1.0) {
            at[0] += (near.at[0] - x) / near.distance;
            at[1] += (near.at[1] - y) / near.distance;
            step += 1.0;
        }
    }
    if !site.hits.hits_square(at, 1.0) && !site.is_on_road(at) && !is_near_track(site.plan, site.tile, at, 1.8) {
        let angle = near.map_or(0.0, |near| atan2(near.at[0] - x, -(near.at[1] - y)));
        models.add(site, StreetModel::MetroPavilion, at, PAVEMENT, angle, 0.0);
    }
}
