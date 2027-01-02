use shared::city::hash01;
use shared::js::{atan2, max, min};
use shared::math::length2;

use super::models::{StreetModel, StreetModels};
use super::site::{Side, Site};
use crate::facades::{HungTrim, TakenSlots};
use crate::geometry::FacadeGrid;
use crate::geometry::houses::{
    BayWindow, CORNER_TURRET_MARGIN, Front, House, NeighbourCover, bay_windows, entrance_spots, has_portico, is_balcony_bay,
    is_edge_covered, is_rare_facade, main_facade_edge, oriented_size, street_front, turret_corner,
};

/// Крыльца и балконы домов плитки.
pub(super) fn place_porches_and_balconies(site: &Site<'_>, taken: &mut TakenSlots, models: &mut StreetModels) {
    for number in site.plan.buildings_in(site.tile) {
        let house = site.plan.house(number);
        match house.style() {
            2 | 8 => {
                place_porches(site, house, models);
                place_panel_balconies(site, house, models);
            }
            0 | 1 if has_iron_balconies(house) => place_iron_balconies(site, house, taken, models),
            _ => {}
        }
    }
}

/// Убирает крыльца, попавшие под поднятую дорогу.
pub(super) fn remove_porches_under_roads(site: &Site<'_>, models: &mut StreetModels) {
    for road in site.plan.roads_in(site.tile).filter(|road| road.heights.is_some()) {
        for i in 1..road.point_count() {
            if max(road.height(i - 1), road.height(i)) <= 0.6 {
                continue;
            }
            let (from, to) = (road.point(i - 1), road.point(i));
            let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
            models.retain(StreetModel::Porch, |porch| {
                let at = porch.place(site.origin);
                let (x, y) = (at[0] - from[0], at[1] - from[1]);
                let t = ((x * dx + y * dy) / (dx * dx + dy * dy + 0.000001)).clamp(0.0, 1.0);
                length2(x - dx * t, y - dy * t) >= road.width / 2.0 + 1.2
            });
        }
    }
}

fn place_porches(site: &Site<'_>, house: House<'_>, models: &mut StreetModels) {
    const PROBE: [[f64; 2]; 5] = [[-1.2, 0.6], [1.2, 0.6], [-1.2, 1.7], [1.2, 1.7], [-3.0, 1.6]];
    for entrance in entrance_spots(house, &site.segments) {
        let angle = atan2(entrance.direction[1], entrance.direction[0]);
        if !site.hits.hits_at_offsets(entrance.at, angle, PROBE) {
            models.add(site, StreetModel::Porch, entrance.at, 0.15, angle, entrance.roll);
        }
    }
}

/// Балконы панельного или кирпичного дома.
fn place_panel_balconies(site: &Site<'_>, house: House<'_>, models: &mut StreetModels) {
    let kind = house.facade_kind();
    let roll = house.roll(1.0);
    if !matches!(kind, 1 | 2) || house.base() >= 1.0 || house.is_new_build() || roll <= 0.1 {
        return;
    }
    let outline = house.outline();
    let main_edge = main_facade_edge(&outline, &site.segments);
    let axis = oriented_size(&outline).direction;
    let height = house.top() - house.base();
    for edge in 0..outline.len() {
        let wall = Side::of(&outline, edge);
        let is_main = main_edge == Some(edge);
        let [ux, uy] = wall.direction;
        let is_end_wall = wall.length < 19.0 && (ux * axis[0] + uy * axis[1]).abs() < 0.4;
        if wall.length < 14.0 || (!is_main && is_end_wall) {
            continue;
        }
        let grid = FacadeGrid::new(wall.length, height, house.style(), roll, kind);
        for bay in (1..grid.bay_count.saturating_sub(1)).filter(|&bay| is_balcony_bay(bay, is_main)) {
            let along = f64::from(bay) + 0.5;
            let at = [wall.from[0] + ux * along * grid.bay_width, wall.from[1] + uy * along * grid.bay_width];
            let second_floor = grid.first_floor + grid.floor_height;
            let front = [at[0] + uy * 1.5, at[1] - ux * 1.5];
            if site.plan.is_inside_neighbour(site.tile, house.number, front, second_floor, house.top()) {
                continue;
            }
            for floor in 1..grid.floor_count {
                let roll = hash01(house.number as f64 * 7.0 + f64::from(bay), edge as f64 * 18.0 + f64::from(floor));
                let (model, look) =
                    if roll < 0.42 { (StreetModel::GlazedBalcony, roll / 0.42) } else { (StreetModel::PanelBalcony, (roll - 0.42) / 0.58) };
                let height = grid.first_floor + f64::from(floor) * grid.floor_height;
                let scale = [min(2.9, grid.bay_width - 0.12), 1.0, 1.0];
                models.add_scaled(site, model, at, height, atan2(uy, ux), scale, look);
            }
        }
    }
}

fn has_iron_balconies(house: House<'_>) -> bool {
    let (style, height) = (house.style(), house.top() - house.base());
    !is_rare_facade(style, height, house.roll(1.0))
        && house.base() <= 2.25
        && !house.is_new_build()
        && height >= 9.0
        && !(house.tagged_wall_color().is_some() && style == 0 && house.roll(42.0) < 0.5)
        && house.roll(41.0) <= if style == 0 { 0.62 } else { 0.75 }
}

/// Балкон на стене: середина в секциях и сколько секций занимает.
type Column = (f64, u32);

/// По оси, по краям или на одном случайном окне.
fn balcony_columns(house: House<'_>, bay_count: u32, windows: &[BayWindow]) -> Vec<Column> {
    let bays = f64::from(bay_count);
    let sides = [(1.5, 1), (bays - 1.5, 1)];
    let pattern = house.roll(43.0);
    if !windows.is_empty() {
        return if windows.len() == 1 && bay_count > 6 { sides.to_vec() } else { vec![] };
    }
    let is_odd = bay_count % 2 == 1;
    if pattern < 0.4 {
        vec![(bays / 2.0, if is_odd { 1 } else { 2 })]
    } else if pattern < 0.75 && bay_count >= 5 {
        sides.to_vec()
    } else if bay_count >= 7 {
        let middle = if is_odd { bays / 2.0 } else { bays / 2.0 - 0.5 };
        [&[(middle, 1)][..], &sides].concat()
    } else {
        vec![(0.5 + (house.roll(44.0) * bays).trunc(), 1)]
    }
}

/// Кованые балконы дореволюционного или сталинского дома.
fn place_iron_balconies(site: &Site<'_>, house: House<'_>, taken: &mut TakenSlots, models: &mut StreetModels) {
    let outline = house.outline();
    let (style, height, roll) = (house.style(), house.top() - house.base(), house.roll(1.0));
    let cover = NeighbourCover::around(house);
    let is_blocked = |x: f64, y: f64| cover.height_at(x, y) > 0.0;
    let turret = turret_corner(house, &outline, height, &site.segments, is_blocked);
    for edge in 0..outline.len() {
        let wall = Side::of(&outline, edge);
        let facade = site.facade_at(house.number, edge);
        let slots = facade.and_then(|facade| facade.trim_slots(edge));
        if wall.length < 6.0
            || (facade.is_some() && slots.is_none())
            || street_front(&outline, edge, &site.segments) == Front::Blind
            || is_edge_covered(is_blocked, &outline, edge)
        {
            continue;
        }
        let normal = wall.normal();
        let angle = atan2(normal[0], -normal[1]);
        let grid = FacadeGrid::new(wall.length, height, style, roll, 0);
        let windows = bay_windows(house, &outline, edge, [wall.length, height], style, is_blocked);
        let margin = |is_turret: bool| if is_turret { CORNER_TURRET_MARGIN + 0.3 } else { 0.3 };
        let from = margin(turret.is_some_and(|turret| edge == (turret + 1) % outline.len()));
        let to = wall.length - margin(turret == Some(edge));
        let columns = balcony_columns(house, grid.bay_count, &windows);
        let floors = if house.roll(45.0) < 0.4 { 2 } else { u32::MAX };
        for floor in 1..floors.min(grid.floor_count - u32::from(grid.floor_count > 4)) {
            for &(column, bays) in &columns {
                let center = column * grid.bay_width;
                let width = if bays == 2 { grid.bay_width + 1.7 } else { 1.9 };
                let (left, right) = (center - width / 2.0, center + width / 2.0);
                let is_over_portico = bays == 2 && floor > 1 && windows.is_empty() && has_portico(house, style, wall.length, &grid);
                let meets_window = |window: &BayWindow| right > window.start - 0.2 && left < window.start + window.width + 0.2;
                let is_end_blocked = |side: f64| {
                    let [x, y] = wall.point(center + width * side);
                    is_blocked(x + normal[0] * 0.8, y + normal[1] * 0.8)
                };
                if is_over_portico
                    || left < from
                    || right > to
                    || windows.iter().any(meets_window)
                    || [-0.5, 0.5].into_iter().any(is_end_blocked)
                {
                    continue;
                }
                let model = StreetModel::IronBalcony;
                let Some(slots) = &slots else {
                    let height = grid.first_floor + f64::from(floor) * grid.floor_height + 0.62;
                    models.add_scaled(site, model, wall.point(center), height, angle, [width, 1.0, 1.0], roll);
                    continue;
                };
                if let Some(place) = slots.take(taken, wall.from, center, floor as i32, HungTrim::Balcony, width) {
                    let [x, y, height] = place.at;
                    models.add_scaled(site, model, [x, y], height, angle, [place.width, 1.0, 1.0], roll);
                }
            }
        }
    }
}
