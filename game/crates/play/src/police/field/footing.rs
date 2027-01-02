use std::collections::HashMap;

use shared::js::hypot;

use super::grid::CELL;
use crate::police::world::PoliceWorld;

const REMEMBER: usize = 40000;
const STRIDE: f64 = 0.7;

/// Можно ли стоять в этом месте.
pub fn is_standable(world: &dyn PoliceWorld, x: f64, y: f64, height: f64) -> bool {
    !world.is_inside_building(x, y) && !world.is_solid(x, y) && world.ground(x, y, Some(height + 1.0)).is_some()
}

/// Можно ли пройти по прямой.
pub fn is_way_clear(world: &dyn PoliceWorld, [x, y]: [f64; 2], [tx, ty]: [f64; 2], height: f64) -> bool {
    let count = (hypot(&[tx - x, ty - y]) / STRIDE).ceil() as i32;
    let total = f64::from(count);
    (1..=count).map(f64::from).all(|i| is_standable(world, x + ((tx - x) * i) / total, y + ((ty - y) * i) / total, height))
}

/// Помнит, в каких клетках города можно стоять.
#[derive(Clone, Debug, Default)]
pub struct Footing {
    known: HashMap<(i32, i32, bool), bool>,
}

impl Footing {
    pub fn is_open(&mut self, world: &dyn PoliceWorld, column: i32, row: i32, height: f64) -> bool {
        let key = (column, row, height > 2.0);
        if let Some(&before) = self.known.get(&key) {
            return before;
        }
        if self.known.len() > REMEMBER {
            self.known.clear();
        }
        let answer = is_standable(world, (f64::from(column) + 0.5) * CELL, (f64::from(row) + 0.5) * CELL, height);
        self.known.insert(key, answer);
        answer
    }
}
