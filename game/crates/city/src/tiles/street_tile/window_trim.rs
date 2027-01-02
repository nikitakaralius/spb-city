use shared::js::atan2;

use super::models::{StreetModel, StreetModels};
use super::site::{Side, Site, is_in_circle};
use crate::facades::{HungTrim, TakenSlots};
use crate::geometry::FacadeGrid;
use crate::geometry::houses::{
    Front, House, NeighbourCover, bay_windows, is_edge_covered, is_rare_facade, is_street_facade, shopfront, street_front, turret_corner,
};
use crate::props::{NO_SHOPFRONT_ZONES, TrimmedFacade, window_trim};

/// Сандрики, подоконники и прочая лепнина уличных фасадов.
pub(super) fn place_window_trim(site: &Site<'_>, taken: &mut TakenSlots, models: &mut StreetModels) {
    for number in site.plan.buildings_in(site.tile) {
        let house = site.plan.house(number);
        let (style, height) = (house.style(), house.top() - house.base());
        let is_canopy = site.plan.city.buildings.flags[number] & 2 != 0;
        let is_plain = style > 1 || house.base() >= 1.0 || house.is_new_build() || is_canopy || height < 6.0 || house.facade_kind() != 0;
        if !is_plain && !is_rare_facade(style, height, house.roll(1.0)) {
            trim_house(site, house, taken, models);
        }
    }
}

fn trim_house(site: &Site<'_>, house: House<'_>, taken: &mut TakenSlots, models: &mut StreetModels) {
    /// Столько стены у угловой башни занято ею.
    const TURRET: f64 = 3.4;
    let (style, height, roll) = (house.style(), house.top() - house.base(), house.roll(1.0));
    let outline = house.outline();
    let cover = NeighbourCover::around(house);
    let is_blocked = |x: f64, y: f64| cover.height_at(x, y) > 0.0;
    let turret = turret_corner(house, &outline, height, &site.segments, is_blocked);
    let wall_color = house.wall_color(style, roll, false);
    // соседние дома не сливаются, если их лепнина чуть по-разному отстоит от стены
    let out = (((house.number & 65535) as f64 * 0.618) % 1.0) * 0.05;
    for edge in 0..outline.len() {
        let wall = Side::of(&outline, edge);
        let facade = site.facade_at(house.number, edge);
        let slots = facade.and_then(|facade| facade.trim_slots(edge));
        if wall.length < 4.0 || (facade.is_some() && slots.is_none()) || is_edge_covered(is_blocked, &outline, edge) {
            continue;
        }
        let front = shopfront(house, style, street_front(&outline, edge, &site.segments));
        if front == Front::Blind && style != 1 {
            continue;
        }
        let has_windows = front != Front::Blind || is_street_facade(&outline, edge, &site.segments);
        let windows = if has_windows { bay_windows(house, &outline, edge, [wall.length, height], style, is_blocked) } else { vec![] };
        let from = if turret.is_some_and(|turret| edge == (turret + 1) % outline.len()) { TURRET } else { 0.0 };
        let to = wall.length - if turret == Some(edge) { TURRET } else { 0.0 };
        let is_free = |along: f64, floor: u32, half: f64| {
            let has_shopfront = NO_SHOPFRONT_ZONES.iter().any(|&zone| is_in_circle(wall.point(along), zone));
            let fits = if floor > 0 {
                along - half > from
                    && along + half < to
                    && !windows.iter().any(|window| along + half > window.start - 0.3 && along - half < window.start + window.width + 0.3)
            } else {
                !house.arches().iter().any(|arch| arch.edge == edge && (arch.offset - along).abs() < half + 2.4)
            };
            !has_shopfront && fits
        };
        let normal = wall.normal();
        let angle = atan2(normal[0], -normal[1]);
        let grid = FacadeGrid::new(wall.length, height, style, roll, 0);
        let has_shop = front == Front::Shops && !site.plan.city.buildings.no_shops[house.number];
        let facade = TrimmedFacade { grid, is_stalinist: style == 1, base: house.base(), wall_color, has_shop };
        for piece in window_trim(&facade, is_free) {
            let (model, color) = (StreetModel::Trim(piece.kind), f64::from(piece.color));
            let Some(slots) = &slots else {
                let [x, y] = wall.point(piece.along);
                let at = [x + normal[0] * out, y + normal[1] * out];
                models.add_scaled(site, model, at, piece.height, angle, [piece.width, piece.stretch, 1.0], color);
                continue;
            };
            let floor = ((piece.height - grid.first_floor - 0.25) / grid.floor_height).floor() as i32;
            if let Some(place) = slots.take(taken, wall.from, piece.along, floor, HungTrim::Piece(piece.kind), piece.width) {
                let [x, y, height] = place.at;
                models.add_scaled(site, model, [x, y], height, angle, [place.width, piece.stretch * place.scale, 1.0], color);
            }
        }
    }
}
