//! К чему крепить: растяжке нужны две стены друг напротив друга и дома не ниже девяти метров.

use shared::js;

use super::parts::{Hanging, Mount};
use crate::physics::loose::Street;

const REACH: f64 = 17.0;
const LOWEST_HOUSE: f64 = 9.0;

/// Метров до ближайшей стены по лучу.
fn distance_to_wall(street: &dyn Street, [x, y]: [f64; 2], [dir_x, dir_y]: [f64; 2]) -> Option<f64> {
    let near = street.tile_of(x, y);
    let far = street.tile_of(x + dir_x * REACH, y + dir_y * REACH);
    let mut hit = REACH;
    for tile in std::iter::once(near).chain((far != near).then_some(far)) {
        for wall in street.walls(tile) {
            let ([x0, y0], [x1, y1]) = (wall.from, wall.to);
            if x0.min(x1) > x + REACH || x0.max(x1) < x - REACH || y0.min(y1) > y + REACH || y0.max(y1) < y - REACH {
                continue;
            }
            let (ex, ey) = (x1 - x0, y1 - y0);
            let denominator = dir_x * ey - dir_y * ex;
            if denominator.abs() < 0.000001 {
                continue;
            }
            let along_ray = ((x0 - x) * ey - (y0 - y) * ex) / denominator;
            let along_wall = ((x0 - x) * dir_y - (y0 - y) * dir_x) / denominator;
            if along_ray > 0.05 && along_ray < hit && along_wall > 0.02 && along_wall < 0.98 {
                hit = along_ray;
            }
        }
    }
    (hit < REACH).then_some(hit)
}

fn house_height(street: &dyn Street, x: f64, y: f64) -> f64 {
    let buildings = street.buildings();
    let is_around = |&building: &usize| {
        let outline = buildings.outline_of(building);
        let [first_x, first_y] = buildings.point(outline.start);
        if buildings.base_height_quarters[building] > 1 || (first_x - x).abs() > 150.0 || (first_y - y).abs() > 150.0 {
            return false;
        }
        let mut is_inside = false;
        let mut previous = outline.end - 1;
        for index in outline {
            let ([xi, yi], [xj, yj]) = (buildings.point(index), buildings.point(previous));
            if (yi > y) != (yj > y) && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi {
                is_inside = !is_inside;
            }
            previous = index;
        }
        is_inside
    };
    let found = buildings.in_tile(street.tile_of(x, y)).find(is_around);
    found.map_or(0.0, |building| f64::from(buildings.height_quarters[building]) / 4.0)
}

pub(super) fn find_mount(street: &dyn Street, kind: Hanging, [x, y]: [f64; 2], yaw: f64) -> Option<Mount> {
    if kind == Hanging::Laundry {
        return Some(Mount::Laundry { at: [x, y], heading: yaw });
    }
    let (sin, cos) = (js::sin(yaw), js::cos(yaw));
    let ahead = distance_to_wall(street, [x, y], [cos, -sin]);
    let behind = distance_to_wall(street, [x, y], [-cos, sin]);
    let (ahead, behind) = ahead.zip(behind).filter(|(ahead, behind)| (9.0..=30.0).contains(&(ahead + behind)))?;
    let from = [x + cos * ahead, y - sin * ahead];
    let to = [x - cos * behind, y + sin * behind];
    let lowest =
        house_height(street, from[0] + cos * 0.6, from[1] - sin * 0.6).min(house_height(street, to[0] - cos * 0.6, to[1] + sin * 0.6));
    (lowest >= LOWEST_HOUSE).then_some(Mount::Banner { from, to, height: 7.4 })
}
