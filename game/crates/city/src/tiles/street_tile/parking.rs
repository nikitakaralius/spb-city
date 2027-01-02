use std::f64::consts::PI;

use shared::city::hash01;
use shared::js::{atan2, cos, sin};
use shared::math::fract;
use shared::traffic::parking_sides;

use super::parking_bans::ParkingBans;
use super::site::{Side, Site, is_in_circle};
use crate::traffic::parking_occupancy;

/// Машина на стоянке.
#[derive(Clone, Copy, Debug, PartialEq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct ParkedCar {
    /// Восток и юг от угла плитки.
    pub at: [f64; 2],
    pub yaw: f64,
    /// Случайное число от 0 до 1, у машин во дворах на единицу больше.
    pub look: f64,
}

impl ParkedCar {
    pub fn place(&self, [left, bottom]: [f64; 2]) -> [f64; 2] {
        [self.at[0] + left, bottom - self.at[1]]
    }

    pub(super) fn is_inside_building(&self, site: &Site<'_>) -> bool {
        let [x, y] = self.place(site.origin);
        [-1.7, 0.0, 1.7].iter().any(|offset| site.is_in_house([x + sin(self.yaw) * offset, y - cos(self.yaw) * offset]))
    }
}

/// Машины у тротуара вдоль дорог.
pub(super) fn park_along_roads(site: &Site<'_>, bans: &ParkingBans) -> Vec<ParkedCar> {
    const STOP: u8 = 2;
    const CROSSING: u8 = 3;
    let nodes = || site.plan.street_nodes.in_tile(site.tile);
    let is_at_stop = |at: [f64; 2]| {
        nodes().any(|node| match node.kind {
            STOP => is_in_circle(at, [node.x, node.y, 17.0]),
            CROSSING => is_in_circle(at, [node.x, node.y, 7.0]),
            _ => false,
        })
    };
    let mut cars = vec![];
    for road in &site.roads {
        let sides = parking_sides(road).sides();
        if sides.is_empty() {
            continue;
        }
        let density = parking_occupancy(&site.plan.usage, road);
        let index = road.index as f64;
        for i in 1..road.point_count() {
            let (from, to) = (road.point(i - 1), road.point(i));
            let edge = Side::between(from, to);
            if edge.length < 17.0 {
                continue;
            }
            let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
            for &side in sides {
                let mut along = 8.5;
                while along < edge.length - 8.0 {
                    let place = along;
                    along += 5.9;
                    let roll = hash01(index * 7.0 + (i * 2 - 2) as f64, place * 3.0 + side);
                    if roll > density || hash01(index * 5.0 + side, (place / 34.0).trunc()) > 0.88 {
                        continue;
                    }
                    let [ux, uy] = edge.direction;
                    let aside = road.width / 2.0 - 1.05;
                    let at = [from[0] + ux * place - uy * side * aside, from[1] + uy * place + ux * side * aside];
                    let is_banned = is_at_stop(at) || bans.is_at_entrance(at) || bans.is_in_park(at) || bans.is_near_landmark(at);
                    let hits_house = || [-2.0, 0.0, 2.0].iter().any(|offset| site.is_in_house([at[0] + ux * offset, at[1] + uy * offset]));
                    if is_banned || !site.is_in_tile(at) || hits_house() {
                        continue;
                    }
                    let ahead = if side < 0.0 { 1.0 } else { -1.0 };
                    let [x, _, z] = site.local(at, 0.0);
                    let yaw = PI - atan2(dx * ahead, dy * ahead) + (roll / density - 0.5) * 0.03;
                    cars.push(ParkedCar { at: [x, z], yaw, look: fract(roll * 37.0) });
                }
            }
        }
    }
    cars
}
