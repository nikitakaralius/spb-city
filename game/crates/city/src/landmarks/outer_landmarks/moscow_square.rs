//! Посадки Московской площади и скверов: рощи, ряды, кусты и клумбы.

use std::f64::consts::PI;

use shared::city::hash01;
use shared::city::plantings::{FlowerbedShape, ShrubBed, TREE_ROWS, TreeRow, flowerbeds, shrub_beds};
use shared::js;
use shared::math::length2;

use crate::props::{Prop, StreetKit};

const SQUARE_GROVES: [[f64; 4]; 4] = [
    [356.0, -9788.0, 383.0, -9766.0],
    [430.0, -9786.0, 466.0, -9757.0],
    [427.0, -9602.0, 452.0, -9574.0],
    [352.0, -9603.0, 376.0, -9575.0],
];
const TREE_STEP: f64 = 5.6;

/// Дерево или куст плитки.
#[derive(Clone, Copy, Debug, PartialEq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct Plant {
    /// От угла плитки. Вторая координата смотрит на юг, как в сцене.
    pub x: f64,
    pub z: f64,
    pub height: f64,
    /// От нуля до единицы, по нему выбирается порода.
    pub variant: f64,
}

/// Квадрат города с углом `[x, y]` на карте.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TileSquare {
    pub x: f64,
    pub y: f64,
    pub size: f64,
}

impl TileSquare {
    fn contains(self, x: f64, y: f64) -> bool {
        x >= self.x && x < self.x + self.size && y >= self.y && y < self.y + self.size
    }

    fn plant(self, [x, y]: [f64; 2], height: f64, variant: f64) -> Plant {
        Plant { x: x - self.x, z: -(y - self.y), height, variant }
    }

    fn map_point(self, plant: &Plant) -> [f64; 2] {
        [plant.x + self.x, self.y - plant.z]
    }
}

/// Случайная порода из нужных: хвойная или лиственная.
fn pick_variant(is_conifer: bool, random: f64) -> f64 {
    let fits = |variant: &f64| {
        let shade = variant * 91.7 % 1.0;
        variant * 13.7 % 1.0 < 0.76 && if is_conifer { shade > 0.965 && shade < 0.995 } else { shade < 0.3 }
    };
    (0..999).map(|i| (random + f64::from(i) * 0.00437) % 1.0).find(fits).unwrap_or(0.5)
}

/// Деревья, ряды и кусты Московской площади в плитке. `is_free` получает место от угла плитки.
pub fn plant_moscow_square(plants: &mut Vec<Plant>, tile: TileSquare, is_free: impl Fn(f64, f64) -> bool) {
    for grove in SQUARE_GROVES {
        plant_grove(plants, tile, grove, &is_free);
    }
    for row in TREE_ROWS {
        plant_row(plants, tile, row);
    }
    for bed in shrub_beds().filter(|bed| tile.contains(bed.x, bed.y)) {
        plant_shrubs(plants, tile, bed);
    }
}

fn plant_grove(plants: &mut Vec<Plant>, tile: TileSquare, [x0, y0, x1, y1]: [f64; 4], is_free: &impl Fn(f64, f64) -> bool) {
    if x1 < tile.x || x0 > tile.x + tile.size || y1 < tile.y || y0 > tile.y + tile.size {
        return;
    }
    plants.retain(|plant| {
        let [x, y] = tile.map_point(plant);
        !(x > x0 - 1.0 && x < x1 + 1.0 && y > y0 - 1.0 && y < y1 + 1.0)
    });
    let mut grid_y = y0 + 2.0;
    while grid_y < y1 {
        let mut grid_x = x0 + 2.0;
        while grid_x < x1 {
            let noise = hash01(js::round(grid_x), js::round(grid_y));
            let x = grid_x + (noise - 0.5) * 3.0;
            let y = grid_y + (noise * 37.0 % 1.0 - 0.5) * 3.0;
            if noise * 17.0 % 1.0 > 0.16 && tile.contains(x, y) && is_free(x - tile.x, y - tile.y) {
                plants.push(tile.plant([x, y], 11.0 + noise * 7.0, pick_variant(true, noise)));
            }
            grid_x += TREE_STEP;
        }
        grid_y += TREE_STEP;
    }
}

fn plant_row(plants: &mut Vec<Plant>, tile: TileSquare, TreeRow { from, to, kind }: TreeRow) {
    let count = js::round(length2(to[0] - from[0], to[1] - from[1]) / TREE_STEP);
    for i in 0..=count as u32 {
        let x = from[0] + (to[0] - from[0]) * f64::from(i) / count;
        let y = from[1] + (to[1] - from[1]) * f64::from(i) / count;
        if !tile.contains(x, y) {
            continue;
        }
        let noise = hash01(js::round(x), js::round(y));
        plants.retain(|plant| {
            let [plant_x, plant_y] = tile.map_point(plant);
            length2(plant_x - x, plant_y - y) >= 3.2
        });
        let height = match kind {
            Some(1) => 12.0 + noise * 5.0,
            Some(_) => 9.0 + noise * 5.0,
            None => 5.6 + noise * 0.8,
        };
        plants.push(tile.plant([x, y], height, pick_variant(kind == Some(1), noise)));
    }
}

fn plant_shrubs(plants: &mut Vec<Plant>, tile: TileSquare, bed: ShrubBed) {
    let [half_width, half_length] = bed.size;
    let mut offset_y = -half_length;
    while offset_y <= half_length + 0.01 {
        for offset_x in [-half_width, 0.0, half_width] {
            let noise = hash01(js::round((bed.x + offset_x) * 9.0), js::round((bed.y + offset_y) * 9.0));
            let x = bed.x + offset_x * 0.9 + (noise - 0.5) * 0.4;
            let y = bed.y + offset_y;
            if tile.contains(x, y) {
                let is_corner = offset_x != 0.0 && offset_y.abs() > half_length - 0.2;
                let height = 1.5 + noise * 0.35 - if is_corner { 0.25 } else { 0.0 };
                plants.push(tile.plant([x, y], height, pick_variant(false, noise)));
            }
        }
        offset_y += 1.1;
    }
}

/// Клумбы и цветочные ковры плитки.
pub fn place_square_flowerbeds(kit: &mut StreetKit, tile: TileSquare) {
    for bed in flowerbeds().into_iter().filter(|bed| tile.contains(bed.x, bed.y)) {
        let spot = [bed.x - tile.x, bed.y - tile.y, 0.16];
        let seed = (bed.x * 7.31 + bed.y * 3.17).abs() % 1.0;
        match bed.shape {
            FlowerbedShape::Bowl => kit.place(Prop::FlowerBowl, spot, 0.0, seed),
            FlowerbedShape::Ball => kit.place(Prop::FlowerRing, spot, 0.0, seed),
            FlowerbedShape::Carpet { degrees, length, width } => kit.flower_carpet(spot, degrees * PI / 180.0, [length, width]),
        }
    }
}
