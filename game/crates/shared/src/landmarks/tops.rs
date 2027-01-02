//! Верх памятников по клеткам четыре на четыре метра: по нему ставят игрока на крышу.

use std::collections::HashMap;

use indexmap::IndexMap;

use crate::geometry::Mesh;
use crate::js;

const CELL: f64 = 4.0;
/// Что ниже трёх метров, на то забираются и так.
const LOWEST: f64 = 3.0;
const STEP: f64 = 3.0;

type Cell = [i32; 2];

fn cell_at(x: f64, y: f64) -> Cell {
    [x, y].map(|v| (v / CELL).floor() as i32)
}

/// Высоты по клеткам одного куска города, в порядке находок.
#[derive(Clone, Debug, Default, PartialEq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct TopsPatch {
    pub cells: Vec<(Cell, f32)>,
}

/// Собирает высоты, пока у сборки есть треугольники.
#[derive(Clone, Debug, Default)]
pub struct TopsCollector {
    tops: IndexMap<Cell, f64>,
}

impl TopsCollector {
    pub fn add(&mut self, mesh: &Mesh) {
        for triangle in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = triangle.map(|vertex| mesh.position(vertex as usize).map(f64::from));
            let [b, c] = [b, c].map(|corner| [corner[0] - a[0], corner[1] - a[1], corner[2] - a[2]]);
            if a[1] + js::max(js::max(0.0, b[1]), c[1]) <= LOWEST {
                continue;
            }
            let spans = [b[0], b[2], c[0], c[2], b[0] - c[0], b[2] - c[2]];
            let longest = spans.into_iter().fold(0.0, |longest, span| js::max(longest, span.abs()));
            let steps = js::max(1.0, (longest / STEP).ceil()) as u32;
            for i in 0..=steps {
                for j in 0..=steps - i {
                    let (u, v) = (f64::from(i) / f64::from(steps), f64::from(j) / f64::from(steps));
                    let [x, height, z] = std::array::from_fn(|axis| a[axis] + b[axis] * u + c[axis] * v);
                    self.mark(cell_at(x, -z), height);
                }
            }
        }
    }

    fn mark(&mut self, cell: Cell, height: f64) {
        if height > self.tops.get(&cell).copied().unwrap_or(LOWEST) {
            self.tops.insert(cell, height);
        }
    }

    pub fn finish(self) -> TopsPatch {
        TopsPatch { cells: self.tops.into_iter().map(|(cell, height)| (cell, height as f32)).collect() }
    }
}

/// Высоты всех построенных памятников.
#[derive(Clone, Debug, Default)]
pub struct LandmarkTops {
    tops: HashMap<Cell, f32>,
}

impl LandmarkTops {
    pub fn add(&mut self, patch: &TopsPatch) {
        for &(cell, height) in &patch.cells {
            let top = self.tops.entry(cell).or_default();
            *top = top.max(height);
        }
    }

    /// Верх памятника в точке карты, если он здесь есть.
    pub fn at(&self, x: f64, y: f64) -> Option<f64> {
        self.tops.get(&cell_at(x, y)).map(|&height| f64::from(height))
    }
}
