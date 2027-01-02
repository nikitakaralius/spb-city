use std::collections::HashMap;

use shared::js::{hypot, max, min};
use shared::math::clamp;

use super::graph::RoadPart;

const CELL: f64 = 24.0;

/// Ближайшее место на оси участка.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoadSpot {
    /// Номер участка.
    pub part: usize,
    /// Метров от начала участка.
    pub at: f64,
    pub place: [f64; 2],
    pub away: f64,
    /// Сколько до края проезжей части.
    pub outside: f64,
}

/// Какие участки проходят через клетку города.
#[derive(Clone, Debug, Default)]
pub struct Cells {
    parts: HashMap<(i32, i32), Vec<usize>>,
}

fn cell_of(value: f64) -> i32 {
    (value / CELL).floor() as i32
}

fn cells_along(part: &RoadPart, axis: usize) -> std::ops::RangeInclusive<i32> {
    let (from, to) = (part.from[axis], part.to[axis]);
    let spare = part.width * 0.5;
    cell_of(min(from, to) - spare)..=cell_of(max(from, to) + spare)
}

fn project(number: usize, part: &RoadPart, x: f64, y: f64) -> RoadSpot {
    let (dx, dy) = (x - part.from[0], y - part.from[1]);
    let at = clamp(dx * part.along[0] + dy * part.along[1], 0.0, part.length);
    let place = [part.from[0] + part.along[0] * at, part.from[1] + part.along[1] * at];
    let away = hypot(&[x - place[0], y - place[1]]);
    RoadSpot { part: number, at, place, away, outside: away - part.half }
}

impl Cells {
    pub fn new(parts: &[RoadPart]) -> Self {
        let mut cells: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        for (number, part) in parts.iter().enumerate() {
            for column in cells_along(part, 0) {
                for row in cells_along(part, 1) {
                    cells.entry((column, row)).or_default().push(number);
                }
            }
        }
        Self { parts: cells }
    }

    pub fn nearest(&self, parts: &[RoadPart], x: f64, y: f64, reach: i32) -> Option<RoadSpot> {
        let (column, row) = (cell_of(x), cell_of(y));
        let around = (-reach..=reach).flat_map(|i| (-reach..=reach).map(move |j| (column + i, row + j)));
        let near = around.filter_map(|cell| self.parts.get(&cell)).flatten();
        let spots = near.map(|&number| project(number, &parts[number], x, y));
        spots.reduce(|best, found| if found.outside < best.outside { found } else { best })
    }
}
