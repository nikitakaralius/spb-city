//! Память по клеткам города 20 на 20 метров.

use std::sync::OnceLock;

use shared::city::{CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_COUNT, TILE_ROWS, TILE_SIZE};
use shared::math::clamp01;

const CELL_SIZE: f64 = 20.0;
const CELLS_PER_TILE: usize = 25;

/// Клетка города: середина и расстояние, дальше которого от середины клетка уже кончилась.
#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub x: f64,
    pub y: f64,
    pub reach: f64,
}

type TileCells<T> = Box<[OnceLock<T>]>;

/// Помнит посчитанное для каждой клетки: расчёт зовётся один раз, когда клетка впервые понадобилась.
pub struct CellMemory<T> {
    tiles: Box<[OnceLock<TileCells<T>>]>,
}

impl<T> CellMemory<T> {
    pub fn new() -> Self {
        Self { tiles: (0..TILE_COUNT).map(|_| OnceLock::new()).collect() }
    }

    /// За городом `None`.
    pub fn get(&self, x: f64, y: f64, describe: impl FnOnce(Cell) -> T) -> Option<&T> {
        let column = ((x - CITY_MIN_X) / CELL_SIZE).floor();
        let row = ((y - CITY_MIN_Y) / CELL_SIZE).floor();
        let (columns, rows) = (TILE_COLUMNS * CELLS_PER_TILE, TILE_ROWS * CELLS_PER_TILE);
        if !(column >= 0.0 && row >= 0.0 && column < columns as f64 && row < rows as f64) {
            return None;
        }
        let (at_column, at_row) = (column as usize, row as usize);
        let tile = at_row / CELLS_PER_TILE * TILE_COLUMNS + at_column / CELLS_PER_TILE;
        let cells = self.tiles[tile].get_or_init(|| (0..CELLS_PER_TILE * CELLS_PER_TILE).map(|_| OnceLock::new()).collect());
        let cell = &cells[at_row % CELLS_PER_TILE * CELLS_PER_TILE + at_column % CELLS_PER_TILE];
        Some(cell.get_or_init(|| {
            describe(Cell {
                x: CITY_MIN_X + (column + 0.5) * CELL_SIZE,
                y: CITY_MIN_Y + (row + 0.5) * CELL_SIZE,
                // расстояние до угла с запасом на округление
                reach: (CELL_SIZE / 2.0) * std::f64::consts::SQRT_2 + 0.01,
            })
        }))
    }
}

/// Где на отрезке от `start` ближайшая к точке доля.
pub(super) fn share_along([x, y]: [f64; 2], start: [f64; 2], [dx, dy]: [f64; 2]) -> f64 {
    clamp01(((x - start[0]) * dx + (y - start[1]) * dy) / (dx * dx + dy * dy + 1e-9))
}

/// Расстояние от точки до отрезка, заданного началом и вектором.
pub fn distance_to_segment(at: [f64; 2], start: [f64; 2], along: [f64; 2]) -> f64 {
    let t = share_along(at, start, along);
    let (x, y) = (start[0] + along[0] * t - at[0], start[1] + along[1] * t - at[1]);
    (x * x + y * y).sqrt()
}

/// Плитка в строке `row` от неё и столбце `column`, за краем списка `None`. Через край строки плитки перетекают, как в старой игре.
pub(super) fn neighbour_tile(tile: usize, column: i32, row: i32) -> Option<usize> {
    let index = tile as i64 + i64::from(column) + i64::from(row) * TILE_COLUMNS as i64;
    usize::try_from(index).ok().filter(|&index| index < TILE_COUNT)
}

pub(super) fn tile_corner(tile: usize) -> [f64; 2] {
    [CITY_MIN_X + (tile % TILE_COLUMNS) as f64 * TILE_SIZE, CITY_MIN_Y + (tile / TILE_COLUMNS) as f64 * TILE_SIZE]
}

/// Плитка и восемь соседей, по строкам.
pub(super) fn around() -> impl Iterator<Item = (i32, i32)> {
    (-1..2).flat_map(|row| (-1..2).map(move |column| (column, row)))
}
