//! Где в плитке растут клумбы, изгородь, плющ и стоят вазоны.

use shared::city::{Buildings, TILE_SIZE};
use shared::js;
use shared::math::length2;

use super::plants::PlantKind;
use super::trellis::hedge_sections;

/// Дальше этого от центра города клумб и плюща нет.
const CENTRE_RADIUS: f64 = 4600.0;
const STEP: f64 = 16.0;

/// Растение плитки. Место от угла плитки, вторая координата смотрит на юг.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScatteredPlant {
    pub kind: PlantKind,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    /// Размер, у вазона вместо него высота цветов.
    pub scale: f32,
    pub seed: f32,
}

/// Плитка, которую засаживают.
pub struct PlantedTile<'a> {
    pub buildings: &'a Buildings,
    pub tile: usize,
    pub origin: [f64; 2],
    /// Газон ли в точке карты.
    pub is_lawn: &'a dyn Fn(f64, f64) -> bool,
    /// Стволы деревьев: от угла плитки на восток и на юг.
    pub trunks: &'a [[f32; 2]],
    /// Вазоны: место так же, высота, радиус и случайное число.
    pub vases: &'a [[f32; 5]],
}

fn position_hash(x: f64, y: f64) -> f64 {
    let mixed = js::imul(js::round(x * 4.0), 374_761_393.0).wrapping_add(js::imul(js::round(y * 4.0), 668_265_263.0));
    let mixed = (mixed ^ (mixed as u32 >> 13) as i32).wrapping_mul(1_274_126_177);
    f64::from((mixed ^ (mixed as u32 >> 16) as i32) as u32) / 4_294_967_296.0
}

struct Scatter<'a> {
    tile: &'a PlantedTile<'a>,
    plants: Vec<ScatteredPlant>,
}

/// Расставляет по плитке всё, что растёт кроме деревьев.
pub fn scatter_plants(tile: &PlantedTile) -> Vec<ScatteredPlant> {
    let mut scatter = Scatter { tile, plants: vec![] };
    scatter.fill_vases();
    scatter.plant_hedges();
    let [left, bottom] = tile.origin;
    if length2(left + 250.0, bottom + 250.0) < CENTRE_RADIUS {
        scatter.plant_mounds();
        scatter.plant_ivy();
    }
    scatter.plants
}

impl Scatter<'_> {
    fn push(&mut self, kind: PlantKind, [x, y]: [f64; 2], yaw: f64, scale: f64, seed: f64) {
        let [left, bottom] = self.tile.origin;
        self.plants.push(ScatteredPlant {
            kind,
            x: (x - left) as f32,
            z: -(y - bottom) as f32,
            yaw: yaw as f32,
            scale: scale as f32,
            seed: seed as f32,
        });
    }

    fn fill_vases(&mut self) {
        let [left, bottom] = self.tile.origin;
        for vase in self.tile.vases {
            let [x, z, height, _, seed] = vase.map(f64::from);
            self.push(PlantKind::Vase, [x + left, bottom - z], seed * 6.28, height + 0.06, seed);
        }
    }

    fn plant_hedges(&mut self) {
        let [left, bottom] = self.tile.origin;
        for section in hedge_sections() {
            let [x, y] = section.at;
            if x >= left && x < left + TILE_SIZE && y >= bottom && y < bottom + TILE_SIZE {
                self.push(PlantKind::Hedge, section.at, section.yaw, section.height, position_hash(x, y));
            }
        }
    }

    fn plant_mounds(&mut self) {
        let [left, bottom] = self.tile.origin;
        let steps =
            |from: f64| std::iter::successors(Some(from + 8.0), |at| Some(at + STEP)).take_while(move |&at| at < from + TILE_SIZE - 4.0);
        for grid_y in steps(bottom) {
            for grid_x in steps(left) {
                if position_hash(grid_x + 3.0, grid_y) > 0.34 {
                    continue;
                }
                let x = grid_x + (position_hash(grid_x, grid_y + 7.0) - 0.5) * 11.0;
                let y = grid_y + (position_hash(grid_x + 9.0, grid_y) - 0.5) * 11.0;
                let Some(yaw) = self.yaw_along_lawn_edge(x, y) else { continue };
                if self.fits_mound([x, y], yaw) {
                    self.push(PlantKind::FlowerMound, [x, y], yaw, 1.0, position_hash(x, y));
                }
            }
        }
    }

    /// Клумба лежит вдоль края газона; нет края рядом, нет и клумбы.
    fn yaw_along_lawn_edge(&self, x: f64, y: f64) -> Option<f64> {
        let is_lawn = self.tile.is_lawn;
        if !is_lawn(x, y) {
            return None;
        }
        (0..8)
            .map(|probe| f64::from(probe) * 0.7854)
            .find(|&angle| {
                let (cos, sin) = (js::cos(angle), js::sin(angle));
                !is_lawn(x + cos * 4.2, y + sin * 4.2) && is_lawn(x - cos * 3.0, y - sin * 3.0)
            })
            .map(|edge| edge + 1.5708)
    }

    fn fits_mound(&self, [x, y]: [f64; 2], yaw: f64) -> bool {
        let (cos, sin) = (js::cos(yaw), js::sin(yaw));
        let corners = [[2.7, 0.0], [-2.7, 0.0], [1.6, 1.3], [-1.6, 1.3], [1.6, -1.3], [-1.6, -1.3]];
        let is_on_lawn = corners.into_iter().all(|[dx, dy]| (self.tile.is_lawn)(x + dx * cos - dy * sin, y + dx * sin + dy * cos));
        let [left, bottom] = self.tile.origin;
        let is_at_trunk = |trunk: &[f32; 2]| length2(f64::from(trunk[0]) + left - x, bottom - f64::from(trunk[1]) - y) < 2.6;
        is_on_lawn && !self.tile.trunks.iter().any(is_at_trunk)
    }

    /// Плющ на стенах дворов старых домов.
    fn plant_ivy(&mut self) {
        let buildings = self.tile.buildings;
        for building in buildings.in_tile(Some(self.tile.tile)) {
            let (style, height) = (buildings.style[building], buildings.height_quarters[building]);
            let is_old = style <= 1 || style == 6;
            if !is_old || buildings.base_height_quarters[building] > 2 || height < 34 || buildings.flags[building] & 1 != 0 {
                continue;
            }
            for ring in buildings.rings_of(building).skip(1) {
                let points: Vec<_> = buildings.points_of_ring(ring).map(|point| buildings.point(point)).collect();
                self.plant_ivy_in_yard(&points, js::min(1.25, f64::from(height) / 4.0 / 9.5));
            }
        }
    }

    fn plant_ivy_in_yard(&mut self, points: &[[f64; 2]], scale: f64) {
        let Some(&[first_x, first_y]) = points.first() else { return };
        if position_hash(first_x, first_y) > 0.42 || points.len() < 3 {
            return;
        }
        let edges = || points.iter().zip(points.iter().cycle().skip(1));
        let double_area = edges().fold(0.0, |sum, (from, to)| sum + (from[0] * to[1] - to[0] * from[1]));
        if double_area.abs() < 160.0 {
            return;
        }
        let outward = if double_area > 0.0 { -1.0 } else { 1.0 };
        for (&[x, y], &[next_x, next_y]) in edges() {
            let (dx, dy) = (next_x - x, next_y - y);
            let length = length2(dx, dy);
            if length < 4.4 || position_hash(x, next_y) > 0.36 {
                continue;
            }
            let along = if length > 12.0 { 0.2 + 0.6 * position_hash(y, x) } else { 0.5 };
            let normal = [dy / length * outward, -dx / length * outward];
            let place = [x + dx * along + normal[0] * 0.02, y + dy * along + normal[1] * 0.02];
            self.push(PlantKind::Ivy, place, js::atan2(normal[0], -normal[1]), scale, position_hash(next_x, y));
        }
    }
}
