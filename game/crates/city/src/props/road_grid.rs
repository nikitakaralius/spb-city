//! Отрезки, разложенные по клеткам: быстрый поиск ближайшей дороги или дорожки.

use std::collections::{BTreeSet, HashMap};

use shared::math::length2;

use crate::tiles::{NearRoad, RoadSegment, nearest_road};

const CELL: f64 = 32.0;

/// Ищет ближайший отрезок. Дальше трёх метров от края дороги ответ может быть пустым.
#[derive(Clone, Debug, Default)]
pub struct SegmentGrid {
    cells: HashMap<[i32; 2], Vec<RoadSegment>>,
}

fn cell_of(v: f64) -> i32 {
    (v / CELL).floor() as i32
}

impl SegmentGrid {
    pub fn new(segments: impl IntoIterator<Item = RoadSegment>) -> Self {
        let mut grid = Self::default();
        for segment in segments {
            let reach = segment.half_width + 3.0;
            let [[ax, ay], [bx, by]] = [segment.from, segment.to];
            let steps = (length2(bx - ax, by - ay) / 16.0).ceil().max(1.0);
            let mut cells = BTreeSet::new();
            for k in 0..=steps as u32 {
                let k = f64::from(k);
                let (x, y) = (ax + (bx - ax) * k / steps, ay + (by - ay) * k / steps);
                for column in cell_of(x - reach - 8.0)..=cell_of(x + reach + 8.0) {
                    cells.extend((cell_of(y - reach - 8.0)..=cell_of(y + reach + 8.0)).map(|row| [column, row]));
                }
            }
            for cell in cells {
                grid.cells.entry(cell).or_default().push(segment);
            }
        }
        grid
    }

    /// Ближайшая дорога, до края которой меньше `max_distance`.
    pub fn nearest(&self, [x, y]: [f64; 2], max_distance: f64) -> Option<NearRoad> {
        nearest_road(self.cells.get(&[cell_of(x), cell_of(y)])?, x, y, max_distance)
    }

    pub fn is_near(&self, at: [f64; 2], max_distance: f64) -> bool {
        self.nearest(at, max_distance).is_some()
    }
}
