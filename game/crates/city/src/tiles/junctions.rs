use std::collections::HashMap;

use shared::city::Road;
use shared::js::round;

/// Перекрёстки: точки, где сходится больше двух концов дорог.
#[derive(Clone, Debug)]
pub struct Junctions {
    keys: Vec<i64>,
}

fn key_of([x, y]: [f64; 2]) -> i64 {
    (round(x * 4.0) * 200003.0 + round(y * 4.0)) as i64
}

impl Junctions {
    pub fn new(roads: &[Road]) -> Self {
        let mut ends: HashMap<i64, u32> = HashMap::new();
        for road in roads.iter().filter(|road| road.class != 6) {
            let count = road.point_count();
            for i in 0..count {
                *ends.entry(key_of(road.point(i))).or_default() += if i == 0 || i == count - 1 { 1 } else { 2 };
            }
        }
        let mut keys: Vec<i64> = ends.into_iter().filter(|&(_, count)| count > 2).map(|(key, _)| key).collect();
        keys.sort_unstable();
        Self { keys }
    }

    pub fn is_at(&self, x: f64, y: f64) -> bool {
        self.keys.binary_search(&key_of([x, y])).is_ok()
    }

    pub fn count(&self) -> usize {
        self.keys.len()
    }
}
