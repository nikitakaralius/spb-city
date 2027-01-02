use std::sync::OnceLock;

use shared::city::{Buildings, TILE_COUNT, TILE_SIZE, tile_index_at};

use super::cells::{around, neighbour_tile, tile_corner};

const SIDE: usize = 20;
const CELL_SIZE: f64 = TILE_SIZE / SIDE as f64;

/// Дома плитки, разложенные по клеткам двадцать на двадцать.
struct TileGrid {
    starts: [u32; SIDE * SIDE + 1],
    buildings: Vec<u32>,
}

/// Проверка, внутри ли точка дома.
pub struct BuildingIndex {
    tiles: Box<[OnceLock<TileGrid>]>,
}

/// Надстройки и части над проездами, под которыми можно пройти, сюда не входят.
fn is_over_passage(buildings: &Buildings, building: usize) -> bool {
    buildings.base_height_quarters[building] > 8
}

impl TileGrid {
    fn new(buildings: &Buildings, tile: usize) -> Self {
        let [left, bottom] = tile_corner(tile);
        let mut cells = vec![Vec::new(); SIDE * SIDE];
        for (column, row) in around() {
            for building in buildings.in_tile(neighbour_tile(tile, column, row)) {
                if is_over_passage(buildings, building) {
                    continue;
                }
                let mut min = [1e9_f64; 2];
                let mut max = [-1e9_f64; 2];
                for point in buildings.outline_of(building).map(|index| buildings.point(index)) {
                    for axis in [0, 1] {
                        min[axis] = min[axis].min(point[axis]);
                        max[axis] = max[axis].max(point[axis]);
                    }
                }
                if max[0] < left || max[1] < bottom || min[0] > left + TILE_SIZE || min[1] > bottom + TILE_SIZE {
                    continue;
                }
                let cell = |offset: f64| (offset / CELL_SIZE).floor().clamp(0.0, (SIDE - 1) as f64) as usize;
                for cell_y in cell(min[1] - bottom)..=cell(max[1] - bottom) {
                    for cell_x in cell(min[0] - left)..=cell(max[0] - left) {
                        cells[cell_y * SIDE + cell_x].push(building as u32);
                    }
                }
            }
        }
        let mut starts = [0; SIDE * SIDE + 1];
        for (index, cell) in cells.iter().enumerate() {
            starts[index + 1] = starts[index] + cell.len() as u32;
        }
        Self { starts, buildings: cells.concat() }
    }
}

fn contains(buildings: &Buildings, building: usize, x: f64, y: f64) -> bool {
    let mut is_inside = false;
    for points in buildings.rings_of(building).map(|ring| buildings.points_of_ring(ring)) {
        let mut previous = points.end.wrapping_sub(1);
        for index in points {
            let (to, from) = (buildings.point(index), buildings.point(previous));
            if (to[1] > y) != (from[1] > y) && x < ((from[0] - to[0]) * (y - to[1])) / (from[1] - to[1]) + to[0] {
                is_inside = !is_inside;
            }
            previous = index;
        }
    }
    is_inside
}

impl BuildingIndex {
    pub fn new() -> Self {
        Self { tiles: (0..TILE_COUNT).map(|_| OnceLock::new()).collect() }
    }

    pub fn contains(&self, buildings: &Buildings, x: f64, y: f64) -> bool {
        let Some(tile) = tile_index_at(x, y) else { return false };
        let grid = self.tiles[tile].get_or_init(|| TileGrid::new(buildings, tile));
        let [left, bottom] = tile_corner(tile);
        let cell = |offset: f64| ((offset / CELL_SIZE) as usize).min(SIDE - 1);
        let index = cell(x - left) + SIDE * cell(y - bottom);
        let near = &grid.buildings[grid.starts[index] as usize..grid.starts[index + 1] as usize];
        near.iter().any(|&building| contains(buildings, building as usize, x, y))
    }
}

impl Default for BuildingIndex {
    fn default() -> Self {
        Self::new()
    }
}
