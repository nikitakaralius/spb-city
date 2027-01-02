use std::f64::consts::PI;

use shared::city::{TILE_SIZE, hash01};
use shared::js::{atan2, cos, round, sin};
use shared::math::fract;

use super::models::{StreetModel, StreetModels};
use super::site::{Side, Site, is_in_circle};
use crate::landmarks::summer_garden::{garden_benches, is_in_summer_garden, overlaps_summer_garden};
use crate::tiles::{YARD_CLEARINGS, nearest_road};

/// Скамейки вдоль дорожек на газонах и в Летнем саду.
pub(super) fn place_benches(site: &Site<'_>, is_lawn: impl Fn([f64; 2]) -> bool, models: &mut StreetModels) {
    let [left, bottom] = site.origin;
    if overlaps_summer_garden(left, bottom, TILE_SIZE) {
        for bench in garden_benches(|x, y| site.is_in_tile([x, y])) {
            models.add(site, StreetModel::Bench, [bench.x, bench.y], 0.12, bench.turn, bench.noise);
        }
    }
    for path in site.plan.paths.in_tile(site.tile) {
        let points = path.points.as_chunks::<2>().0;
        if is_in_summer_garden(points[0][0], points[0][1]) {
            continue;
        }
        let mut along = 9.0;
        for pair in points.windows(2) {
            let edge = Side::between(pair[0], pair[1]);
            while along < edge.length {
                place_bench(site, &is_lawn, models, edge, along);
                along += 24.0;
            }
            along -= edge.length;
        }
    }
}

fn place_bench(site: &Site<'_>, is_lawn: impl Fn([f64; 2]) -> bool, models: &mut StreetModels, edge: Side, along: f64) {
    /// Расчистки меньше этой скамейкам не мешают.
    const LARGE_CLEARING: f64 = 44.0;
    let roll = hash01(edge.from[0] * 2.0 + along, edge.from[1] * 2.0);
    if roll > 0.3 && roll < 0.55 {
        return;
    }
    let side = if roll < 0.5 { 1.0 } else { -1.0 };
    let [x, y] = edge.point(along);
    let (nx, ny) = (-edge.direction[1] * side, edge.direction[0] * side);
    let aside = |distance: f64| [x + nx * distance, y + ny * distance];
    let is_cleared = YARD_CLEARINGS.iter().any(|&circle| circle[2] > LARGE_CLEARING && is_in_circle([x, y], circle));
    let is_quiet = || nearest_road(&site.segments, x, y, 7.0).is_none() && !site.hits.hits_square([x, y], 9.0);
    if !is_cleared
        && site.is_in_tile(aside(4.0))
        && is_lawn(aside(3.6))
        && is_lawn(aside(-4.5))
        && site.is_in_tile(aside(-5.0))
        && !site.is_in_house(aside(2.6))
        && (fract(roll * 97.0) < 0.3 || is_quiet())
    {
        models.add(site, StreetModel::Bench, aside(2.6), 0.15, atan2(-nx, ny), roll);
    }
}

/// Детские площадки и качели.
pub(super) fn place_playgrounds(site: &Site<'_>, models: &mut StreetModels) {
    const PLAYGROUND: u8 = 1;
    const PROBE: [[f64; 2]; 5] = [[0.0, 0.0], [3.0, 0.0], [-3.0, 0.0], [0.0, 3.0], [0.0, -3.0]];
    for lot in site.plan.lots.in_tile(site.tile).map(|item| &item.lot).filter(|lot| lot.kind == PLAYGROUND) {
        let is_under_house = PROBE.iter().any(|[dx, dy]| site.is_in_house([lot.x + dx, lot.y + dy]));
        if !site.is_in_tile([lot.x, lot.y]) || is_under_house {
            continue;
        }
        let (cos, sin) = (cos(lot.angle), sin(lot.angle));
        let roll = hash01(round(lot.x), round(lot.y));
        let shift = if lot.length > 13.0 { lot.length * 0.22 } else { 0.0 };
        let turn = lot.angle + if roll < 0.5 { 0.0 } else { PI };
        models.add(site, StreetModel::Playground, [lot.x - cos * shift, lot.y - sin * shift], 0.05, turn, roll);
        if shift > 0.0 {
            models.add(site, StreetModel::Swing, [lot.x + cos * shift, lot.y + sin * shift], 0.05, lot.angle, roll);
        }
    }
}
