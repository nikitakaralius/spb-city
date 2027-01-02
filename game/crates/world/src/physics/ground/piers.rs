use std::collections::HashMap;

use shared::city::{City, Road, is_pier_excluded, is_troitsky_bridge};
use shared::js;
use shared::math::length2;

const CELL_SIZE: f64 = 32.0;

/// Опора моста: прямоугольник вдоль направления моста.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pier {
    pub x: f64,
    pub y: f64,
    pub direction: [f64; 2],
    pub half_along: f64,
    pub half_across: f64,
}

/// Опоры мостов и проверка, занята ли ими точка воды.
pub struct PierIndex {
    pub all: Vec<Pier>,
    cells: HashMap<[i32; 2], Vec<u32>>,
}

/// Опора на оси моста: где на ней, половины размеров и сдвиг в сторону.
type Station = [f64; 4];

/// Части мостов, у которых опоры стоят по чертежу, а не через равные пролёты.
fn add_drawn(index: &mut PierIndex) {
    let troitsky: Vec<Station> = (0..8).map(|i| [22.0 + (f64::from(i) * 486.0) / 7.0, 2.3, 13.5, -0.55]).collect();
    index.add_line([751.0, 848.0], [543.0, 1337.0], |_| troitsky);
    index.add_line([-507.0, 342.5], [-353.0, 134.5], |length| {
        let (left, right) = (length / 2.0 - 28.0, length / 2.0 + 28.0);
        vec![
            [left - 86.0, 2.3, 17.0, 0.0],
            [left - 43.0, 2.3, 17.0, 0.0],
            [left - 3.0, 4.5, 17.8, 0.0],
            [right + 3.0, 4.5, 17.8, 0.0],
            [right + 43.0, 2.3, 17.0, 0.0],
            [right + 86.0, 2.3, 17.0, 0.0],
        ]
    });
    index.add_line([121.8, 1115.6], [219.0, 1200.4], |length| vec![[length / 2.0, 4.8, 11.0, -14.0]]);
    index.add_line([4662.0, 402.5], [4862.0, 402.5], |_| vec![[76.0, 3.6, 19.0, 0.0], [124.0, 3.6, 19.0, 0.0]]);
    // борта «Авроры»
    let angle = -((66.0 * std::f64::consts::PI) / 180.0);
    let direction = [js::cos(angle), js::sin(angle)];
    for side in [-1.0, 1.0] {
        let [x, y] = [1227.3 + direction[0] * 28.0 * side, 1823.5 + direction[1] * 28.0 * side];
        index.add(Pier { x, y, direction, half_along: 32.0, half_across: 7.0 });
    }
}

/// Опоры обычного моста через равные пролёты.
fn add_spans(index: &mut PierIndex, road: &Road) {
    let mut distances = vec![0.0];
    for point in 1..road.point_count() {
        let (from, to) = (road.point(point - 1), road.point(point));
        distances.push(distances[point - 1] + length2(to[0] - from[0], to[1] - from[1]));
    }
    let total = distances[distances.len() - 1];
    let spans = if total > 90.0 { js::max(1.0, js::round(total / 48.0)) as usize } else { 1 };
    let half_width = half_deck(road);
    let is_highway = road.class == 0;
    let mut segment = 0;
    for span in 1..spans {
        let distance = (total * span as f64) / spans as f64;
        while segment < road.point_count() - 2 && distances[segment + 1] <= distance {
            segment += 1;
        }
        let length = js::or(distances[segment + 1] - distances[segment], 1.0);
        let t = (distance - distances[segment]) / length;
        let (from, to) = (road.point(segment), road.point(segment + 1));
        let direction = [(to[0] - from[0]) / length, (to[1] - from[1]) / length];
        let (x, y) = (from[0] + direction[0] * length * t, from[1] + direction[1] * length * t);
        if !is_pier_excluded(road, x, y) {
            let half_along = if is_highway { 1.1 } else { 1.7 };
            let half_across = if is_highway { js::min(half_width * 0.6, 4.6) } else { half_width + 0.8 };
            index.add(Pier { x, y, direction, half_along, half_across });
        }
    }
}

/// Половина ширины моста вместе с тротуаром.
pub(super) fn half_deck(road: &Road) -> f64 {
    let sidewalk = match road.class {
        6 => 0.0,
        5 => 0.6,
        _ => 2.2,
    };
    road.width / 2.0 + sidewalk
}

impl PierIndex {
    pub fn new(city: &City) -> Self {
        let mut index = Self { all: Vec::new(), cells: HashMap::new() };
        let palace = city.name_index("Дворцовый мост");
        for road in &city.roads {
            let is_palace = palace != 0 && road.name_index == palace;
            if road.is_over_water && road.is_bridge && !is_palace && !is_troitsky_bridge(city, road) {
                add_spans(&mut index, road);
            }
        }
        add_drawn(&mut index);
        index
    }

    fn add(&mut self, pier: Pier) {
        let reach = length2(pier.half_along, pier.half_across);
        let cells = |middle: f64| ((middle - reach) / CELL_SIZE).floor() as i32..=((middle + reach) / CELL_SIZE).floor() as i32;
        for column in cells(pier.x) {
            for row in cells(pier.y) {
                self.cells.entry([column, row]).or_default().push(self.all.len() as u32);
            }
        }
        self.all.push(pier);
    }

    fn add_line(&mut self, from: [f64; 2], to: [f64; 2], stations: impl FnOnce(f64) -> Vec<Station>) {
        let length = length2(to[0] - from[0], to[1] - from[1]);
        let direction = [(to[0] - from[0]) / length, (to[1] - from[1]) / length];
        for [along, half_along, half_across, shift] in stations(length) {
            let x = from[0] + direction[0] * along - direction[1] * shift;
            let y = from[1] + direction[1] * along + direction[0] * shift;
            self.add(Pier { x, y, direction, half_along, half_across });
        }
    }

    /// Стоит ли в точке опора.
    pub fn contains(&self, x: f64, y: f64) -> bool {
        let cell = [(x / CELL_SIZE).floor() as i32, (y / CELL_SIZE).floor() as i32];
        self.cells.get(&cell).is_some_and(|piers| piers.iter().any(|&pier| self.all[pier as usize].contains(x, y)))
    }
}

impl Pier {
    fn contains(&self, x: f64, y: f64) -> bool {
        let (dx, dy, [along, across]) = (x - self.x, y - self.y, self.direction);
        (dx * along + dy * across).abs() < self.half_along && (dy * along - dx * across).abs() < self.half_across
    }
}
