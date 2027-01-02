//! Переходы без светофора: только там машины уступают ждущему пешеходу.

use std::collections::HashMap;

use shared::city::City;
use shared::math::length2;

const TRAFFIC_LIGHT: u8 = 1;
const CROSSWALK: u8 = 3;
const CELL: f64 = 16.0;

type Grid = HashMap<[i32; 2], Vec<[f64; 2]>>;

fn cell(x: f64, y: f64) -> [i32; 2] {
    [x, y].map(|axis| (axis / CELL).floor() as i32)
}

fn has_near(grid: &Grid, x: f64, y: f64, rings: i32, distance: f64) -> bool {
    let [column, row] = cell(x, y);
    (column - rings..=column + rings)
        .flat_map(|column| (row - rings..=row + rings).map(move |row| [column, row]))
        .filter_map(|cell| grid.get(&cell))
        .flatten()
        .any(|at| length2(at[0] - x, at[1] - y) < distance)
}

pub(super) struct CrosswalkIndex {
    crosswalks: Grid,
    /// Ответ для каждого прохожего, пока он не сдвинулся.
    answers: HashMap<u32, (f64, bool)>,
}

impl CrosswalkIndex {
    pub fn new(city: &City) -> Self {
        let (mut lights, mut crosswalks) = (Grid::new(), Grid::new());
        for node in city.street_nodes.iter().filter(|node| node.kind == TRAFFIC_LIGHT) {
            lights.entry(cell(node.x, node.y)).or_default().push([node.x, node.y]);
        }
        for node in city.street_nodes.iter().filter(|node| node.kind == CROSSWALK) {
            if !has_near(&lights, node.x, node.y, 2, 30.0) {
                crosswalks.entry(cell(node.x, node.y)).or_default().push([node.x, node.y]);
            }
        }
        Self { crosswalks, answers: HashMap::new() }
    }

    /// Ждёт ли прохожий у перехода: `ahead` это точка перед ним.
    pub fn is_person_near(&mut self, person: u32, x: f64, ahead: [f64; 2]) -> bool {
        if let Some(&(asked_at, answer)) = self.answers.get(&person)
            && asked_at == x
        {
            return answer;
        }
        let answer = has_near(&self.crosswalks, ahead[0], ahead[1], 1, 9.0);
        self.answers.insert(person, (x, answer));
        answer
    }

    /// Забывает прохожих, которых уже нет.
    pub fn forget_except(&mut self, is_here: impl Fn(u32) -> bool) {
        self.answers.retain(|person, _| is_here(*person));
    }

    pub fn known_people(&self) -> usize {
        self.answers.len()
    }
}
