use shared::city::hash01;
use shared::js::round;

use super::Yard;
use crate::tiles::street_tile::site::{Side, Site};
use crate::tiles::{TileMeshBuilder, nearest_road, parking_spots};

/// Дворовые проезды плитки по точкам.
pub(super) fn driveways<'a>(site: &Site<'a>) -> impl Iterator<Item = &'a [[f64; 2]]> + use<'a> {
    const DRIVEWAY: u8 = 3;
    let ways = site.plan.paths.in_tile(site.tile).filter(|path| path.kind == DRIVEWAY);
    ways.map(|path| path.points.as_chunks::<2>().0).filter(|points| points.len() > 1)
}

impl Yard<'_> {
    /// Стоянки: линии между местами и машины.
    pub fn fill_lots(&mut self, decals: &mut TileMeshBuilder) {
        const CAR_PARK: u8 = 0;
        for lot in self.site.plan.lots.in_tile(self.site.tile).map(|item| &item.lot).filter(|lot| lot.kind == CAR_PARK) {
            let occupancy = if lot.length * lot.width > 3500.0 { 0.4 } else { 0.66 };
            for spot in parking_spots(lot) {
                let ([x, y], [dx, dy]) = (spot.at, spot.direction);
                let roll = hash01(round(x * 4.0), round(y * 4.0));
                if spot.is_across {
                    self.add_stall_line(decals, [x + dy * 1.3, y - dx * 1.3], spot.direction);
                }
                if roll < occupancy {
                    let facing = if (roll * 97.0) % 1.0 < 0.5 { 1.0 } else { -1.0 };
                    let at = [x + dx * (roll - 0.3) * 0.6, y + dy * (roll - 0.3) * 0.6];
                    self.park(at, [dx * facing, dy * facing], roll, true);
                }
            }
        }
    }

    fn add_stall_line(&self, decals: &mut TileMeshBuilder, at: [f64; 2], [dx, dy]: [f64; 2]) {
        const PAINT: i16 = 6;
        const HALF_LENGTH: f64 = 2.3;
        if !self.site.is_in_tile(at) {
            return;
        }
        let corners = [[-HALF_LENGTH, 0.06], [-HALF_LENGTH, -0.06], [HALF_LENGTH, -0.06], [HALF_LENGTH, 0.06]];
        let [a, b, c, d] = corners.map(|[along, across]| {
            let place = self.site.local([at[0] + dx * along - dy * across, at[1] + dy * along + dx * across], 0.172);
            decals.add_vertex(place, PAINT, [0.0, 1.0, 0.0], [230.0, 230.0, 224.0], [0.0, 0.5])
        });
        decals.add_quad(a, b, c, d);
    }

    /// Машины вдоль дворовых проездов.
    pub fn park_along_driveways(&mut self) {
        for way in driveways(self.site) {
            for pair in way.windows(2) {
                let [x, y] = pair[0];
                let edge = Side::between(pair[0], pair[1]);
                if edge.length < 9.0 {
                    continue;
                }
                let side = if hash01(round(x), round(y)) < 0.5 { 1.0 } else { -1.0 };
                let [ux, uy] = edge.direction;
                let mut along = 4.0;
                while along < edge.length - 4.0 {
                    let roll = hash01(round(x * 3.0) + along, round(y * 3.0));
                    if roll <= 0.27 {
                        let facing = if roll < 0.135 { 1.0 } else { -1.0 };
                        let at = [x + ux * along - uy * side * 3.2, y + uy * along + ux * side * 3.2];
                        self.park(at, [ux * facing, uy * facing], roll, false);
                    }
                    along += 5.7;
                }
            }
        }
    }

    /// Машины у стен домов со двора.
    pub fn park_along_walls(&mut self) {
        let houses = std::mem::take(&mut self.spots.houses);
        let mut places = vec![];
        for item in houses.iter().filter(|item| item.tile == self.site.tile) {
            let house = self.site.plan.house(item.building);
            if !matches!(house.style(), 0 | 1 | 8) || house.is_new_build() {
                continue;
            }
            for ring in &item.rings {
                for i in 0..ring.len() {
                    let (edge, salt) = (Side::of(ring, i), i as f64 * 2.0);
                    if edge.length < 12.0 || house.roll(salt + 90.0) > 0.45 {
                        continue;
                    }
                    let ([x, y], [x2, y2]) = (ring[i], ring[(i + 1) % ring.len()]);
                    let ([ux, uy], [nx, ny]) = (edge.direction, edge.normal());
                    let front = [x + (x2 - x) / 2.0 + nx * 3.0, y + (y2 - y) / 2.0 + ny * 3.0];
                    if nearest_road(&self.site.segments, front[0], front[1], 9.0).is_some() {
                        continue;
                    }
                    let mut along = 4.5;
                    while along < edge.length - 4.0 {
                        let roll = hash01(item.building as f64 * 3.0 + salt, (along * 7.0).trunc());
                        if roll <= 0.3 {
                            let facing = if roll < 0.15 { 1.0 } else { -1.0 };
                            let at = [x + ux * along + nx * 2.1, y + uy * along + ny * 2.1];
                            places.push((at, [ux * facing, uy * facing], roll));
                        }
                        along += 5.6;
                    }
                }
            }
        }
        self.spots.houses = houses;
        for (at, direction, roll) in places {
            self.park(at, direction, roll, false);
        }
    }
}
