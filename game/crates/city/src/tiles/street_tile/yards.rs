mod car_spots;
mod driveways;
mod pitches;

use std::f64::consts::PI;

use shared::city::hash01;
use shared::js::{atan2, round};
use shared::math::{fract, length2};

use self::car_spots::CarSpots;
use super::parking::ParkedCar;
use super::parking_bans::ParkingBans;
use super::site::{Side, Site};
use crate::props::{Prop, StreetKit};

/// Двор, пока его заполняют машинами.
struct Yard<'a> {
    site: &'a Site<'a>,
    bans: &'a ParkingBans,
    spots: CarSpots<'a>,
    cars: &'a mut Vec<ParkedCar>,
}

/// Дворы: спортплощадки, парковки, мусорные баки и машины у стен.
pub(super) fn fill_yards(site: &Site<'_>, bans: &ParkingBans, cars: &mut Vec<ParkedCar>, kit: &mut StreetKit<'_>) {
    let mut yard = Yard { site, bans, spots: CarSpots::new(site, bans), cars };
    pitches::add_sport_pitches(kit, site);
    yard.fill_lots(kit.decals);
    yard.place_waste_bins(kit);
    yard.park_along_driveways();
    yard.park_along_walls();
}

impl Yard<'_> {
    /// Ставит машину, если место свободно. На размеченной стоянке её не смущает и парк.
    fn park(&mut self, at: [f64; 2], direction: [f64; 2], roll: f64, is_marked_lot: bool) {
        const MAX_CARS: usize = 1300;
        let is_banned = (!is_marked_lot && self.bans.is_in_park(at)) || self.bans.is_near_landmark(at);
        if self.cars.len() < MAX_CARS && !is_banned && self.spots.claim(at, direction) {
            let [x, _, z] = self.site.local(at, 0.0);
            let yaw = PI - atan2(direction[0], direction[1]) + (roll - 0.2) * 0.1;
            self.cars.push(ParkedCar { at: [x, z], yaw, look: 1.0 + fract(roll * 53.0) });
        }
    }

    /// Мусорные площадки у дворовых проездов.
    fn place_waste_bins(&mut self, kit: &mut StreetKit<'_>) {
        for way in driveways::driveways(self.site) {
            let [first_x, first_y] = way[0];
            let edge = (hash01(round(first_x), round(first_y) + 4.0) * (way.len() - 1) as f64) as usize;
            let (from, to) = (way[edge], way[edge + 1]);
            let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
            let side = Side::between(from, to);
            let is_center = length2(first_x - 300.0, first_y + 500.0) < 1600.0;
            if side.length < 11.0 || hash01(round(first_x) + 3.0, round(first_y)) > 0.34 || is_center {
                continue;
            }
            let [ux, uy] = side.direction;
            for hand in [1.0, -1.0] {
                let at = [from[0] + dx * 0.5 - uy * hand * 3.6, from[1] + dy * 0.5 + ux * hand * 3.6];
                let has_room = [-2.2, 2.2].iter().all(|offset| !self.spots.is_near_wall([at[0] + ux * offset, at[1] + uy * offset], 1.7));
                if has_room && !self.bans.is_in_park(at) && self.spots.claim(at, side.direction) {
                    let [left, bottom] = self.site.origin;
                    let seed = hash01(round(at[0]), round(at[1]));
                    kit.place(Prop::GarbageBins, [at[0] - left, at[1] - bottom, 0.17], atan2(dy * hand, dx * hand), seed);
                    break;
                }
            }
        }
    }
}
