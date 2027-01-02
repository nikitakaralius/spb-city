use shared::city::{CITY_MIN_X, CITY_MIN_Y, City, TILE_COLUMNS, TILE_ROWS, TILE_SIZE, WaterPolygon, tile_index_at};

use super::cells::{CellMemory, distance_to_segment};
use super::distance_outside_city;

/// Клетка без берега целиком вода или целиком суша. По клетке с берегом ответ зависит от точки.
#[derive(Clone, Copy)]
enum Cell {
    Dry,
    Wet,
    Shore,
}

pub struct WaterMap {
    cells: CellMemory<Cell>,
}

fn points_of(area: &WaterPolygon) -> impl Iterator<Item = ([f64; 2], [f64; 2])> {
    let point = |index: usize| [f64::from(area.outline[index * 2]), f64::from(area.outline[index * 2 + 1])];
    let count = area.outline.len() / 2;
    (0..count).map(move |index| (point(index), point(if index == 0 { count - 1 } else { index - 1 })))
}

fn is_inside(areas: &[WaterPolygon], x: f64, y: f64) -> bool {
    let edges = areas.iter().flat_map(points_of);
    let crossed =
        edges.filter(|(to, from)| (to[1] > y) != (from[1] > y) && x < ((from[0] - to[0]) * (y - to[1])) / (from[1] - to[1]) + to[0]);
    crossed.count() % 2 == 1
}

impl WaterMap {
    pub fn new() -> Self {
        Self { cells: CellMemory::new() }
    }

    pub fn is_water(&self, city: &City, x: f64, y: f64) -> bool {
        let (x, y) = if distance_outside_city(x, y) >= 0.0 {
            (
                x.clamp(CITY_MIN_X + 1.0, CITY_MIN_X + TILE_COLUMNS as f64 * TILE_SIZE - 1.0),
                y.clamp(CITY_MIN_Y + 1.0, CITY_MIN_Y + TILE_ROWS as f64 * TILE_SIZE - 1.0),
            )
        } else {
            (x, y)
        };
        let areas = tile_index_at(x, y).and_then(|tile| city.water.get(&tile));
        let cell = self.cells.get(x, y, |cell| {
            let Some(areas) = areas else { return Cell::Dry };
            let has_shore = areas
                .iter()
                .flat_map(points_of)
                .any(|(to, from)| distance_to_segment([cell.x, cell.y], from, [to[0] - from[0], to[1] - from[1]]) < cell.reach);
            if has_shore {
                Cell::Shore
            } else if is_inside(areas, cell.x, cell.y) {
                Cell::Wet
            } else {
                Cell::Dry
            }
        });
        match cell {
            Some(Cell::Wet) => true,
            Some(Cell::Shore) => areas.is_some_and(|areas| is_inside(areas, x, y)),
            _ => false,
        }
    }
}
