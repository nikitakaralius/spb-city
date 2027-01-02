use shared::city::{TILE_SIZE, hash01};
use shared::js::{cos, min, sin};
use shared::math::length2;

use super::Planting;
use crate::geometry::houses::Ring;
use crate::landmarks::outer_landmarks::moscow_square::Plant;
use crate::tiles::bounds_of;
use crate::tiles::ground_mask::ring_area;

/// Сколько до контура: внутри больше нуля, снаружи меньше.
fn depth_inside(ring: &[[f64; 2]], [x, y]: [f64; 2]) -> f64 {
    let mut is_inside = false;
    let mut nearest = 1e9;
    for (i, a) in ring.iter().enumerate() {
        let b = ring[(i + ring.len() - 1) % ring.len()];
        let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
        if (a[1] > y) != (b[1] > y) && x < (ex * (y - a[1])) / ey + a[0] {
            is_inside = !is_inside;
        }
        let t = (((x - a[0]) * ex + (y - a[1]) * ey) / (ex * ex + ey * ey + 0.000001)).clamp(0.0, 1.0);
        nearest = min(nearest, length2(a[0] + ex * t - x, a[1] + ey * t - y));
    }
    if is_inside { nearest } else { -nearest }
}

impl Planting<'_> {
    /// Деревья в замкнутых дворах старых домов.
    pub(super) fn plant_courtyards(&mut self) {
        let plan = self.plan;
        let outlines: Vec<(usize, Ring)> = plan
            .buildings_in(self.tile)
            .map(|number| plan.house(number))
            .filter(|house| house.base() < 4.0)
            .map(|house| (house.number, house.outline()))
            .collect();
        for house in plan.buildings_in(self.tile).map(|number| plan.house(number)).filter(|house| house.style() <= 1) {
            for (yard, courtyard) in house.rings().iter().enumerate().skip(1) {
                let yard = yard as f64;
                let area = ring_area(courtyard);
                if area < 330.0 || house.roll(yard + 60.0) < 0.3 {
                    continue;
                }
                self.plant_courtyard(house.number, yard, courtyard, &outlines, 5.min(1 + (area / 420.0) as u32));
            }
        }
    }

    fn plant_courtyard(&mut self, house: usize, yard: f64, courtyard: &Ring, outlines: &[(usize, Ring)], mut wanted: u32) {
        let [min_x, min_y, max_x, max_y] = bounds_of(courtyard.iter().copied());
        let number = house as f64;
        for attempt in (0..14).map(f64::from) {
            if wanted == 0 {
                break;
            }
            let x = min_x + (max_x - min_x) * hash01(number * 7.0 + attempt, yard + 61.0);
            let y = min_y + (max_y - min_y) * hash01(number * 5.0 + attempt, yard + 62.0);
            if !self.contains([x, y]) || depth_inside(courtyard, [x, y]) < 5.4 {
                continue;
            }
            let is_at_house = outlines.iter().filter(|(other, _)| *other != house).any(|(_, outline)| {
                let [first_x, first_y] = outline[0];
                (first_x - x).abs() < 120.0 && (first_y - y).abs() < 120.0 && depth_inside(outline, [x, y]) > -3.6
            });
            let [left, bottom] = self.origin;
            let is_at_tree = || self.plants.iter().any(|plant| length2(plant.x + left - x, -plant.z + bottom - y) < 5.0);
            if !is_at_house && !is_at_tree() {
                self.plant([x, y], 8.0 + hash01(number + attempt, 63.0) * 7.0, hash01(number + attempt, 64.0));
                wanted -= 1;
            }
        }
    }

    /// Деревья и куст на каждой дворовой площадке.
    pub(super) fn plant_yard_plots(&mut self) {
        for yard in self.yards {
            let ([center_x, center_y], [half_length, half_width]) = (yard.at, yard.half);
            let tree_count = if half_length > 9.0 {
                3
            } else if half_length > 6.0 {
                2
            } else {
                1
            };
            let (c, s) = (cos(yard.yaw), sin(yard.yaw));
            for k in 0..=tree_count {
                let is_tree = k < tree_count;
                let step = f64::from(k);
                let roll = hash01(center_x * 3.0 + step, center_y * 7.0);
                let along = if is_tree && tree_count > 1 {
                    (step / f64::from(tree_count - 1) - 0.5) * 2.0 * (half_length - 2.4)
                } else {
                    (roll - 0.5) * half_length
                };
                let across = (hash01(center_x + step, center_y * 5.0) - 0.5) * (half_width - 1.6);
                let x = center_x + c * along - s * across - self.origin[0];
                let y = center_y + s * along + c * across - self.origin[1];
                if x > 1.0 && y > 1.0 && x < TILE_SIZE - 1.0 && y < TILE_SIZE - 1.0 {
                    let height = if is_tree { 6.5 + roll * 6.0 } else { 1.7 + roll * 1.2 };
                    self.plants.push(Plant { x, z: -y, height, variant: roll });
                }
            }
        }
    }
}
