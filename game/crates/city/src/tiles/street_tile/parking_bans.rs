use shared::city::TILE_SIZE;
use shared::js::{max, min, or};
use shared::landmarks::Clearing;
use shared::math::length2;

use super::site::{Site, is_in_circle};
use crate::geometry::houses::entrance_spots;
use crate::geometry::is_inside_rings;
use crate::tiles::ground_mask::points_of;
use crate::tiles::{ViewCorridor, bounds_of, road_segments};

/// Парк или сквер либо поляна в нём.
struct Park {
    bounds: [f64; 4],
    outline: Vec<[f64; 2]>,
    is_hole: bool,
}

/// Где машины не паркуются.
pub(super) struct ParkingBans {
    /// Подъезды и входы в метро: точка и радиус.
    entrances: Vec<[f64; 3]>,
    parks: Vec<Park>,
    clearings: Vec<Clearing>,
    views: Vec<ViewCorridor>,
}

impl ParkingBans {
    pub fn new(site: &Site<'_>) -> Self {
        Self { entrances: entrances(site), parks: parks(site), clearings: clearings(site), views: views(site) }
    }

    pub fn is_at_entrance(&self, at: [f64; 2]) -> bool {
        self.entrances.iter().any(|&zone| is_in_circle(at, zone))
    }

    /// В парке или сквере, но не на поляне внутри.
    pub fn is_in_park(&self, at: [f64; 2]) -> bool {
        let [x, y] = at;
        self.parks.iter().fold(false, |is_inside, Park { bounds: [x0, y0, x1, y1], outline, is_hole }| {
            let is_relevant = x >= *x0 && x <= *x1 && y >= *y0 && y <= *y1 && *is_hole == is_inside;
            if is_relevant && is_inside_rings(&[outline], at) { !is_hole } else { is_inside }
        })
    }

    /// У достопримечательности или на линии вида на неё.
    pub fn is_near_landmark(&self, [x, y]: [f64; 2]) -> bool {
        self.clearings.iter().any(|spot| is_in_circle([x, y], [spot.x, spot.y, spot.radius + 1.6]))
            || self.views.iter().any(|ViewCorridor { place, viewer }| {
                let (dx, dy) = (place[0] - viewer[0], place[1] - viewer[1]);
                let along = ((x - viewer[0]) * dx + (y - viewer[1]) * dy) / or(dx * dx + dy * dy, 1.0);
                let t = max(0.0, min(1.0, along));
                length2(viewer[0] + dx * t - x, viewer[1] + dy * t - y) < 4.4 - t
            })
    }
}

fn entrances(site: &Site<'_>) -> Vec<[f64; 3]> {
    const METRO: u8 = 4;
    let [left, bottom] = site.origin;
    let is_near =
        |x: f64, y: f64, pad: f64| x > left - pad && x < left + TILE_SIZE + pad && y > bottom - pad && y < bottom + TILE_SIZE + pad;
    let metro = site.plan.city.street_nodes.iter().filter(|node| node.kind == METRO && is_near(node.x, node.y, 20.0));
    let mut zones: Vec<[f64; 3]> = metro.map(|node| [node.x, node.y, 9.0]).collect();
    for tile in site.tiles_beside() {
        let roads = road_segments(site.plan.roads_in(tile));
        for number in site.plan.buildings_in(tile) {
            let house = site.plan.house(number);
            let [x, y] = house.first_point();
            if !(x >= left - 160.0 && x <= left + TILE_SIZE + 160.0 && y >= bottom - 160.0 && y <= bottom + TILE_SIZE + 160.0) {
                continue;
            }
            for entrance in entrance_spots(house, &roads) {
                let ([x, y], [dx, dy]) = (entrance.at, entrance.direction);
                if is_near(x, y, 9.0) {
                    zones.push([x + dy * 2.4, y - dx * 2.4, 4.3]);
                }
            }
        }
    }
    zones
}

fn parks(site: &Site<'_>) -> Vec<Park> {
    let greens = site.plan.city.greens.get(&site.tile).into_iter().flatten();
    let park = |outline: Vec<[f64; 2]>, is_hole| Park { bounds: bounds_of(outline.iter().copied()), outline, is_hole };
    greens.filter(|green| matches!(green.kind, 2 | 3)).map(|green| park(points_of(&green.outline).collect(), green.is_hole)).collect()
}

fn clearings(site: &Site<'_>) -> Vec<Clearing> {
    let [left, bottom] = site.origin;
    let is_near = |spot: &&Clearing| {
        spot.x > left - 40.0 && spot.x < left + TILE_SIZE + 40.0 && spot.y > bottom - 40.0 && spot.y < bottom + TILE_SIZE + 40.0
    };
    site.plan.clear_spots.iter().filter(is_near).copied().collect()
}

fn views(site: &Site<'_>) -> Vec<ViewCorridor> {
    let is_near = |view: &&ViewCorridor| {
        (0..2).all(|axis| {
            let (a, b, low) = (view.place[axis], view.viewer[axis], site.origin[axis]);
            max(a, b) > low - 9.0 && min(a, b) < low + TILE_SIZE + 9.0
        })
    };
    site.plan.view_corridors.iter().filter(is_near).copied().collect()
}
