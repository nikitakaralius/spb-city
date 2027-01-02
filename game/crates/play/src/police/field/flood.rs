use super::footing::Footing;
use super::grid::{CELL, SIDE, STEPS, WIDTH, cell_in, column_and_row};
use crate::police::wanted::LastSeen;
use crate::police::world::PoliceWorld;

/// Столько миллисекунд волна занимает в кадре.
const BUDGET: f64 = 1.5;
const STRAIGHT: usize = 4;
const DIAGONAL: f64 = 1.414;

/// Волна расстояний от цели.
#[derive(Clone, Debug)]
pub struct Flood {
    pub goal: LastSeen,
    /// Левый нижний угол сетки в клетках города.
    left: i32,
    low: i32,
    /// Длина пути до каждой клетки в клетках.
    pub far: Vec<f32>,
    pub queue: Vec<usize>,
    next: usize,
}

fn corner_of(value: f64) -> i32 {
    (value / CELL).floor() as i32 - SIDE
}

impl Flood {
    pub fn new(goal: LastSeen) -> Self {
        let mut far = vec![f32::INFINITY; (WIDTH * WIDTH) as usize];
        let middle = (SIDE * WIDTH + SIDE) as usize;
        far[middle] = 0.0;
        Self { goal, left: corner_of(goal.x), low: corner_of(goal.y), far, queue: vec![middle], next: 0 }
    }

    /// Куда из клетки можно шагнуть. По диагонали только мимо свободных соседей.
    fn free_steps(&self, world: &dyn PoliceWorld, footing: &mut Footing, cell: usize) -> [bool; 8] {
        let (column, row) = column_and_row(cell);
        let free = STEPS.map(|[dx, dy]| {
            cell_in(column + dx, row + dy).is_some()
                && footing.is_open(world, self.left + column + dx, self.low + row + dy, self.goal.height)
        });
        std::array::from_fn(|i| {
            let [dx, dy] = STEPS[i];
            free[i] && (i < STRAIGHT || (free[usize::from(dx <= 0)] && free[if dy > 0 { 2 } else { 3 }]))
        })
    }

    fn visit(&mut self, world: &dyn PoliceWorld, footing: &mut Footing, cell: usize) {
        let free = self.free_steps(world, footing, cell);
        let (column, row) = column_and_row(cell);
        for (i, [dx, dy]) in STEPS.into_iter().enumerate().filter(|&(i, _)| free[i]) {
            let Some(target) = cell_in(column + dx, row + dy) else { continue };
            let length = f64::from(self.far[cell]) + if i < STRAIGHT { 1.0 } else { DIAGONAL };
            let before = f64::from(self.far[target]);
            if length >= before - 0.01 {
                continue;
            }
            if before == f64::INFINITY || length < before - 1.0 {
                self.queue.push(target);
            }
            self.far[target] = length as f32;
        }
    }

    /// Продолжает волну, пока не выйдет время кадра. Возвращает `true`, когда волна дошла до краёв.
    pub fn spread(&mut self, world: &dyn PoliceWorld, footing: &mut Footing) -> bool {
        let until = world.milliseconds() + BUDGET;
        while let Some(&cell) = self.queue.get(self.next) {
            self.next += 1;
            self.visit(world, footing, cell);
            if self.next % 32 == 0 && world.milliseconds() > until {
                return false;
            }
        }
        true
    }

    /// Соседняя клетка, которая ближе всех к цели, или эта же.
    pub fn downhill(&self, cell: usize) -> usize {
        let (column, row) = column_and_row(cell);
        let near = STEPS.iter().filter_map(|[dx, dy]| cell_in(column + dx, row + dy));
        near.fold(cell, |best, next| if self.far[next] < self.far[best] { next } else { best })
    }

    pub fn cell_at(&self, x: f64, y: f64) -> Option<usize> {
        cell_in((x / CELL).floor() as i32 - self.left, (y / CELL).floor() as i32 - self.low)
    }

    pub fn place_of(&self, cell: usize) -> [f64; 2] {
        let (column, row) = column_and_row(cell);
        [(f64::from(column + self.left) + 0.5) * CELL, (f64::from(row + self.low) + 0.5) * CELL]
    }
}
