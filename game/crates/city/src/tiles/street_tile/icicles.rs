use shared::math::length2;

use super::site::{Side, Site};
use crate::geometry::houses::{Front, House, street_front};
use crate::tiles::TileMeshBuilder;

/// Сосульки под карнизом старых домов в центре.
pub(super) fn add_icicles(snow: &mut TileMeshBuilder, site: &Site<'_>) {
    const ICICLE: i16 = 31;
    let [left, bottom] = site.origin;
    if length2(left + 250.0, bottom + 250.0) >= 5400.0 {
        return;
    }
    let has_icicles = |house: &House<'_>| {
        house.style() <= 1
            && house.base() <= 2.25
            && !house.is_new_build()
            && (6.0..=30.0).contains(&house.top())
            && house.roll(88.0) <= 0.7
    };
    for house in site.plan.buildings_in(site.tile).map(|number| site.plan.house(number)).filter(has_icicles) {
        let outline = house.outline();
        for edge in 0..outline.len() {
            let wall = Side::of(&outline, edge);
            let is_measured = site.facade_at(house.number, edge).is_some();
            if wall.length < 5.0 || is_measured || street_front(&outline, edge, &site.segments) == Front::Blind {
                continue;
            }
            let [nx, ny] = wall.normal();
            let (low, high) = (house.top() - 1.22, house.top() - 0.27);
            let corners = [(0.4, low, 0.95), (wall.length - 0.4, low, 0.95), (wall.length - 0.4, high, 0.0), (0.4, high, 0.0)];
            let [a, b, c, d] = corners.map(|(along, height, v)| {
                let [x, y] = wall.point(along);
                let at = site.local([x + nx * 0.46, y + ny * 0.46], height);
                snow.add_vertex(at, ICICLE, [nx, 0.0, -ny], [255.0; 3], [along, v])
            });
            snow.add_quad(a, b, c, d);
        }
    }
}
