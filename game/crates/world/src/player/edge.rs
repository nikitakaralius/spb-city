use shared::city::{CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_COUNT, TILE_ROWS, TILE_SIZE, tile_index_at};
use shared::js::max;

use crate::physics::ground::{CityGround, distance_outside_city};

const CHECK_EVERY: f64 = 0.4;
/// Дальше этого от края город начинает не пускать.
const SLOW_FROM: f64 = 600.0;
const SLOW_LENGTH: f64 = 2400.0;
/// Прошлую надпись успели забыть, секунды.
const SAY_AGAIN: f64 = 60.0;
const WIDTH: f64 = TILE_COLUMNS as f64 * TILE_SIZE;
const HEIGHT: f64 = TILE_ROWS as f64 * TILE_SIZE;

/// Во сколько раз замедлить того, кто уходит за край города. `direction`: куда идёт.
pub fn edge_slowdown(x: f64, y: f64, [dx, dy]: [f64; 2]) -> f64 {
    let distance = distance_outside_city(x, y);
    if distance < SLOW_FROM {
        return 1.0;
    }
    let outwards = |at: f64, low: f64, step: f64| if at < low { -step } else { step };
    let beside = |at: f64, low: f64, size: f64| max(low - at, at - low - size);
    let is_leaving = if beside(x, CITY_MIN_X, WIDTH) > beside(y, CITY_MIN_Y, HEIGHT) {
        outwards(x, CITY_MIN_X, dx)
    } else {
        outwards(y, CITY_MIN_Y, dy)
    } > 0.0;
    if !is_leaving {
        return 1.0;
    }
    let left = max(0.0, 1.0 - (distance - SLOW_FROM) / SLOW_LENGTH);
    left * left
}

/// Край города: знает, что игрок вышел за последние дома, и предлагает вернуться.
#[derive(Clone, Debug, Default)]
pub struct CityEdge {
    /// Пустые плитки, которые тянутся от края карты.
    outside: Option<Vec<bool>>,
    check_delay: f64,
    is_outside: bool,
    since_said: Option<f64>,
}

fn flood_outside(houses_in: impl Fn(usize) -> usize) -> Vec<bool> {
    let is_border = |tile: usize| {
        let (column, row) = (tile % TILE_COLUMNS, tile / TILE_COLUMNS);
        column == 0 || row == 0 || column == TILE_COLUMNS - 1 || row == TILE_ROWS - 1
    };
    let mut outside = vec![false; TILE_COUNT];
    let mut queue: Vec<usize> = (0..TILE_COUNT).filter(|&tile| is_border(tile) && houses_in(tile) == 0).collect();
    queue.iter().for_each(|&tile| outside[tile] = true);
    while let Some(tile) = queue.pop() {
        let (column, row) = (tile % TILE_COLUMNS, tile / TILE_COLUMNS);
        let neighbours = [
            (column + 1 < TILE_COLUMNS).then(|| tile + 1),
            (column > 0).then(|| tile - 1),
            (row + 1 < TILE_ROWS).then(|| tile + TILE_COLUMNS),
            (row > 0).then(|| tile - TILE_COLUMNS),
        ];
        for next in neighbours.into_iter().flatten() {
            if !outside[next] && houses_in(next) == 0 {
                outside[next] = true;
                queue.push(next);
            }
        }
    }
    outside
}

impl CityEdge {
    /// Пора показать кнопку возвращения.
    pub fn is_outside(&self) -> bool {
        self.is_outside
    }

    /// `is_free`: игрок идёт, летит, плывёт или едет, и других кнопок нет. `true`: сказать, что дальше город кончается.
    pub fn step(&mut self, dt: f64, ground: &CityGround, [x, y]: [f64; 2], is_free: bool) -> bool {
        self.since_said = self.since_said.map(|since| since + dt);
        self.check_delay -= dt;
        if self.check_delay > 0.0 {
            return false;
        }
        self.check_delay = CHECK_EVERY;
        let houses = |tile: usize| ground.city.buildings.in_tile(Some(tile)).len();
        let outside = self.outside.get_or_insert_with(|| flood_outside(houses));
        let is_surrounded = || {
            let around = (-1..2).flat_map(|row| (-1..2).map(move |column| [f64::from(column) * 400.0, f64::from(row) * 400.0]));
            around.filter_map(|[dx, dy]| tile_index_at(x + dx, y + dy)).all(|tile| outside[tile])
        };
        let distance = distance_outside_city(x, y);
        let margin = if self.is_outside { 380.0 } else { 300.0 };
        let is_outside = is_free && (distance > -margin || is_surrounded() && (distance > 0.0 || !ground.is_water(x, y)));
        let has_changed = is_outside != self.is_outside;
        self.is_outside = is_outside;
        let says = has_changed && is_outside && self.since_said.is_none_or(|since| since > SAY_AGAIN);
        if says {
            self.since_said = Some(0.0);
        }
        says
    }
}
