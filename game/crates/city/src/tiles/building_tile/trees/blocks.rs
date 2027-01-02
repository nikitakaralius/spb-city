use shared::city::{TILE_SIZE, hash01};
use shared::js::max;
use shared::math::length2;

use super::{Planting, grid};
use crate::geometry::houses::Ring;
use crate::geometry::is_inside_rings;
use crate::landmarks::outer_landmarks::moscow_square::Plant;
use crate::tiles::ground_mask::points_of;
use crate::tiles::{bounds_of, is_sleeping_district};

/// Дом рядом с плиткой.
struct NearHouse {
    outline: Ring,
    bounds: [f64; 4],
    /// Многоэтажка: вокруг неё сажают деревья.
    is_big: bool,
}

impl NearHouse {
    /// Сколько до рамки дома, внутри меньше нуля.
    fn gap(&self, [x, y]: [f64; 2]) -> f64 {
        let [x0, y0, x1, y1] = self.bounds;
        max(max(x0 - x, x - x1), max(y0 - y, y - y1))
    }

    fn touches(&self, at: [f64; 2], gap: f64, reach: f64) -> bool {
        let [x, y] = at;
        let is_near_edge = |i: usize| {
            let (a, b) = (self.outline[i], self.outline[(i + self.outline.len() - 1) % self.outline.len()]);
            let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
            let t = (((x - a[0]) * ex + (y - a[1]) * ey) / (ex * ex + ey * ey + 0.000001)).clamp(0.0, 1.0);
            length2(a[0] + ex * t - x, a[1] + ey * t - y) < reach
        };
        (gap < reach && (0..self.outline.len()).any(is_near_edge)) || (gap < 0.0 && is_inside_rings(&[&self.outline], at))
    }
}

/// Плавный шум от нуля до единицы.
fn value_noise(x: f64, y: f64) -> f64 {
    let (cell_x, cell_y) = (x.floor(), y.floor());
    let smooth = |v: f64| v * v * (3.0 - 2.0 * v);
    let (u, v) = (smooth(x - cell_x), smooth(y - cell_y));
    let corner = |dx: f64, dy: f64| hash01(cell_x + dx + 31.0, cell_y + dy + 57.0);
    (corner(0.0, 0.0) * (1.0 - u) + corner(1.0, 0.0) * u) * (1.0 - v) + (corner(0.0, 1.0) * (1.0 - u) + corner(1.0, 1.0) * u) * v
}

/// Есть ли среди посаженного дерево ближе `reach` к точке от угла плитки.
fn is_crowded(plants: &[Plant], [x, y]: [f64; 2], reach: f64) -> bool {
    plants.iter().any(|plant| length2(plant.x - x, -plant.z - y) < reach)
}

impl Planting<'_> {
    fn near_houses(&self) -> Vec<NearHouse> {
        let [left, bottom] = self.origin;
        let plan = self.plan;
        let houses = plan.tiles_around(self.tile).flat_map(|tile| plan.buildings_in(tile)).map(|number| plan.house(number));
        let describe = |house: crate::geometry::houses::House<'_>| {
            let outline = house.outline();
            let bounds = bounds_of(outline.iter().copied());
            let [x0, y0, x1, y1] = bounds;
            let is_far = x1 < left - 40.0 || x0 > left + TILE_SIZE + 40.0 || y1 < bottom - 40.0 || y0 > bottom + TILE_SIZE + 40.0;
            let is_big = matches!(house.style(), 1 | 2 | 3 | 8) && (x1 - x0) * (y1 - y0) > 300.0;
            (!is_far).then_some(NearHouse { outline, bounds, is_big })
        };
        houses.filter(|house| house.base() <= 2.25).filter_map(describe).collect()
    }

    /// Зелень между многоэтажками.
    pub(super) fn plant_between_blocks(&mut self) {
        const SPACING: f64 = 8.0;
        let houses = self.near_houses();
        if houses.iter().filter(|house| house.is_big).count() <= 2 {
            return;
        }
        let [left, bottom] = self.origin;
        let greens = self.plan.city.greens.get(&self.tile).into_iter().flatten();
        let lawns: Vec<Ring> =
            greens.filter(|green| !green.is_hole && matches!(green.kind, 2 | 3)).map(|green| points_of(&green.outline).collect()).collect();
        let known_count = self.plants.len();
        for gy in grid(bottom, bottom + TILE_SIZE, SPACING) {
            if self.plants.len() - known_count >= 520 {
                break;
            }
            for gx in grid(left, left + TILE_SIZE, SPACING) {
                let roll = hash01(gx * 3.0 + 7.0, gy * 3.0);
                let shift = hash01(gx * 5.0 + 1.0, gy * 7.0 + 3.0);
                let density = hash01((gx / 38.0).floor(), (gy / 38.0).floor() + 9.0);
                if roll > 0.16 + 0.62 * density {
                    continue;
                }
                let at = [gx + (hash01(gx, gy + 5.0) - 0.5) * 8.0 * 0.95, gy + (shift - 0.5) * 8.0 * 0.95];
                let local = [at[0] - left, at[1] - bottom];
                if !self.contains(at) || !self.is_plantable_around(local[0], local[1], 2.4) {
                    continue;
                }
                let mut is_near_big = false;
                let is_blocked = houses.iter().any(|house| {
                    let gap = house.gap(at);
                    is_near_big |= house.is_big && gap <= 34.0;
                    gap <= 34.0 && house.touches(at, gap, 4.5)
                });
                if is_blocked
                    || !is_near_big
                    || lawns.iter().any(|lawn| is_inside_rings(&[lawn], at))
                    || is_crowded(&self.plants[..known_count], local, 4.5)
                {
                    continue;
                }
                self.plant(at, 7.5 + shift * 8.5, hash01(gx, gy));
            }
        }
    }

    /// Рощи на пустырях спальных районов.
    pub(super) fn plant_wastelands(&mut self) {
        const SPACING: f64 = 9.0;
        let [left, bottom] = self.origin;
        if !is_sleeping_district(left + 250.0, bottom + 250.0) {
            return;
        }
        let houses = self.near_houses();
        let known_count = self.plants.len();
        for gy in grid(bottom, bottom + TILE_SIZE, SPACING) {
            if self.plants.len() - known_count >= 230 {
                break;
            }
            for gx in grid(left, left + TILE_SIZE, SPACING) {
                let roll = hash01(gx * 3.0 + 17.0, gy * 3.0);
                let shift = hash01(gx * 5.0 + 11.0, gy * 7.0 + 3.0);
                let density = value_noise(gx / 75.0, gy / 75.0) * 0.65 + value_noise(gx / 23.0 + 9.0, gy / 23.0) * 0.35;
                if roll > (density - 0.5) * 2.6 {
                    continue;
                }
                let at = [gx + (hash01(gx, gy + 15.0) - 0.5) * SPACING, gy + (shift - 0.5) * SPACING];
                let local = [at[0] - left, at[1] - bottom];
                if local.iter().any(|v| !(0.0..TILE_SIZE).contains(v))
                    || !self.is_plantable_around(local[0], local[1], 4.0)
                    || houses.iter().any(|house| house.gap(at) < 16.0)
                    || is_crowded(&self.plants[..known_count], local, 7.0)
                {
                    continue;
                }
                let height = if shift > 0.72 { 6.0 + (roll * 22.0) % 7.0 } else { 2.4 + shift * 4.0 };
                self.plant(at, height, hash01(gx + 5.0, gy));
            }
        }
    }
}
