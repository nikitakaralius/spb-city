use shared::city::{TILE_SIZE, hash01};
use shared::js::{cos, sin};
use shared::math::length2;

use super::{Planting, grid};
use crate::geometry::is_inside_rings;
use crate::landmarks::outer_landmarks::moscow_square::Plant;
use crate::landmarks::summer_garden::{is_in_summer_garden, is_near_hedge_or_fountain};
use crate::tiles::ground_mask::points_of;
use crate::tiles::{GROUND_BASE, TREE_CLEARINGS, bounds_of, nearest_road};

/// Вид точки карты: дерево.
const TREE: u8 = 0;
/// Виды зелени: сад и лес.
const GARDEN: u8 = 2;
const WOOD: u8 = 3;

/// Косая полоса низких деревьев на Дворцовой: у них своя порода.
fn low_tree_variant(x: f64, y: f64) -> Option<f64> {
    (x > -335.0 && x < 20.0 && ((x + 335.0) * 0.578 - (y - 138.0) * 0.816).abs() < 16.0).then_some(0.058)
}

impl Planting<'_> {
    /// Деревья с карты, возвращает их число.
    pub(super) fn plant_mapped(&mut self) -> usize {
        for node in self.plan.street_nodes.in_tile(self.tile) {
            let (x, y) = (node.x, node.y);
            let is_cleared = || TREE_CLEARINGS.iter().any(|circle| length2(x - circle[0], y - circle[1]) < circle[2]);
            if node.kind != TREE
                || is_cleared()
                || !self.contains([x, y])
                || nearest_road(self.roads, x, y, -0.25).is_some()
                || self.hits.is_inside([x, y], GROUND_BASE)
            {
                continue;
            }
            let (size, shade) = (hash01(x * 8.0, y * 8.0), hash01(x, y));
            match low_tree_variant(x, y) {
                Some(variant) => self.plant([x, y], 3.6 + size * 1.1, variant * shade),
                None => self.plant([x, y], 7.0 + size * 8.0, shade),
            }
        }
        self.plants.len()
    }

    /// Сирень на Марсовом поле кустами по кругу.
    pub(super) fn plant_mars_field_shrubs(&mut self) {
        let [left, bottom] = self.origin;
        if left >= 1010.0 || left + TILE_SIZE <= 720.0 || bottom >= 670.0 || bottom + TILE_SIZE <= 350.0 {
            return;
        }
        for (gx, gy) in (350..670).step_by(15).flat_map(|gy| (720..1010).step_by(15).map(move |gx| (f64::from(gx), f64::from(gy)))) {
            let roll = hash01(gx * 3.0 + 1.0, gy * 5.0);
            let center_x = gx + (hash01(gx, gy + 3.0) - 0.5) * 9.0;
            let center_y = gy + (hash01(gx + 5.0, gy) - 0.5) * 9.0;
            let distance = length2(center_x - 864.0, center_y - 507.0);
            if roll > 0.5 || !(42.0..=165.0).contains(&distance) {
                continue;
            }
            for k in 0..4 + (roll * 8.0) as u32 {
                let k = f64::from(k);
                let (angle, radius) = (k * 2.4 + roll * 9.0, 0.9 + k * 0.42);
                let x = center_x + cos(angle) * radius * 1.5 - left;
                let y = center_y + sin(angle) * radius - bottom;
                if x <= 0.0 || y <= 0.0 || x >= TILE_SIZE || y >= TILE_SIZE || !self.is_plantable_around(x, y, 1.8) {
                    continue;
                }
                let mut variant = hash01(gx + k * 7.0, gy + k * 3.0);
                if (variant * 97.0) % 1.0 <= 0.35 {
                    variant = (variant + 0.0042) % 1.0;
                }
                self.plants.push(Plant { x, z: -y, height: 1.9 + hash01(gx + k, gy) * 1.05, variant });
            }
        }
    }

    /// Парки и скверы: сетка деревьев и купы кустов. В сквере, где деревья есть на карте, новых не сажают.
    pub(super) fn plant_greens(&mut self, mapped_count: usize) {
        let greens = self.plan.city.greens.get(&self.tile).into_iter().flatten();
        for green in greens.filter(|green| !green.is_hole && matches!(green.kind, GARDEN | WOOD)) {
            if green.kind == GARDEN && mapped_count > 25 {
                continue;
            }
            let outline: Vec<[f64; 2]> = points_of(&green.outline).collect();
            self.plant_green(&outline, green.kind == WOOD);
        }
    }

    fn plant_green(&mut self, outline: &[[f64; 2]], is_wood: bool) {
        let [left, bottom] = self.origin;
        let [min_x, min_y, max_x, max_y] = bounds_of(outline.iter().copied());
        let spacing = if is_wood { 7.5 } else { 11.0 };
        // доля клеток без дерева и какая часть из них с кустами
        let (bare_share, shrub_share) = if is_wood { (0.12, 0.7) } else { (0.4, 0.16) };
        let is_in_green = |at: [f64; 2]| is_inside_rings(&[outline], at);
        for (gx, gy) in grid(min_y, max_y, spacing).flat_map(|gy| grid(min_x, max_x, spacing).map(move |gx| (gx, gy))) {
            let roll = hash01(gx * 3.0, gy * 3.0);
            let shift = hash01(gx * 5.0 + 1.0, gy * 7.0);
            if roll >= bare_share {
                let (x, y) = (gx + (roll - 0.5) * spacing * 0.9, gy + (shift - 0.5) * spacing * 0.9);
                let is_garden_path = || is_in_summer_garden(x, y) && (!is_wood || is_near_hedge_or_fountain(x, y, 2.2));
                if self.contains([x, y]) && is_in_green([x, y]) && self.is_plantable(x - left, y - bottom) && !is_garden_path() {
                    self.plant([x, y], 8.0 + shift * 9.0, roll);
                }
                continue;
            }
            let clump = roll / bare_share;
            if clump >= shrub_share {
                continue;
            }
            for k in [0.0, 1.0, 2.0] {
                let x = gx + (shift - 0.5) * spacing * 0.7 + (hash01(gx + k, gy) - 0.5) * 3.4;
                let y = gy + (clump - 0.5) * spacing * 0.7 + (hash01(gx, gy + k) - 0.5) * 3.4;
                let is_on_tile = x > left && y > bottom && x < left + TILE_SIZE && y < bottom + TILE_SIZE;
                if is_on_tile && is_in_green([x, y]) && self.is_plantable_around(x - left, y - bottom, 1.6) && !is_in_summer_garden(x, y) {
                    self.plant([x, y], 1.7 + hash01(gx * 7.0 + k, gy) * 1.25, hash01(gx + k * 3.0, gy * 3.0));
                }
            }
        }
    }
}
