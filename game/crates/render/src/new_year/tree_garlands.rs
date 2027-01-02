use super::garland::{Bulbs, fraction};
use indexmap::IndexMap;
use shared::js;
use shared::math::Vec3;
use std::f64::consts::TAU;

/// Пород, на которых висят гирлянды.
pub const TREE_KINDS: usize = 5;
/// Столько деревьев одной породы светится сразу.
pub const TREES_AT_ONCE: usize = 500;
const FIR: usize = 4;

/// Площади, где деревья в гирляндах: середина и радиус.
const LIT_SQUARES: [[f64; 3]; 12] = [
    [-430., -330., 330.],
    [840., -215., 120.],
    [-470., -640., 170.],
    [-900., -640., 130.],
    [-1200., -790., 150.],
    [1390., -320., 130.],
    [1230., -700., 130.],
    [-420., 500., 150.],
    [590., -450., 120.],
    [2567., -904., 120.],
    [330., 60., 60.],
    [570., -60., 75.],
];

/// Ветка дерева: ломаная и толщина у ствола. Первая ветка это сам ствол.
#[derive(Clone, Debug, PartialEq)]
pub struct Branch {
    pub points: Vec<Vec3>,
    pub radius: f64,
}

/// Деревья одной плитки.
#[derive(Clone, Copy, Debug)]
pub struct TreeTile<'a> {
    pub origin: [f64; 2],
    /// по четыре числа: x, высота, z, поворот
    pub places: &'a [f32],
    /// по четыре числа: рост, запас, порода, случайное число
    pub looks: &'a [f32],
}

/// Деревья в гирляндах вокруг игрока.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LitTrees {
    /// место и поворот каждого дерева, по породам
    pub places: [Vec<[f32; 4]>; TREE_KINDS],
    /// рост и случайное число
    pub looks: [Vec<[f32; 2]>; TREE_KINDS],
    /// точки, где деревья освещают землю
    pub glows: Vec<[f64; 2]>,
}

/// Горят ли здесь гирлянды на деревьях: вдоль Невского и в кругах у площадей.
pub fn is_in_garland_zone(x: f64, y: f64) -> bool {
    let nevsky = -416. - 0.2509 * (x - 581.);
    let square = |number: f64| number * number;
    (x > -250. && x < 2560. && (y - nevsky).abs() < 42.)
        || LIT_SQUARES.iter().any(|zone| square(x - zone[0]) + square(y - zone[1]) < square(zone[2]))
}

/// Лампочки на дереве одной породы. У ели веток нет, на ней спираль.
pub fn tree_bulbs(kind: usize, branches: &[Branch]) -> Bulbs {
    let mut bulbs = Bulbs::default();
    let mut add = |place: [f64; 3], phase: f64| {
        let mode = if bulbs.count() % 6 == 5 { 2. } else { 0. };
        bulbs.add(place, [0., fraction(phase) * 255., mode, 60.]);
    };
    if kind == FIR {
        for t in (0..210).map(|i| f64::from(i) / 210.) {
            let y = 1. + 8.4 * t;
            let angle = t * TAU * 8.5;
            let radius = (3. * js::pow(1. - y / 10.4, 0.85) + 0.25) * 0.93;
            add([js::cos(angle) * radius, y - radius * 0.34, js::sin(angle) * radius], t * 5.);
        }
        return bulbs;
    }
    for (number, Branch { points, radius }) in branches.iter().enumerate() {
        let is_trunk = number == 0;
        let length = points.windows(2).fold(0., |length, pair| length + pair[1].distance(pair[0]));
        let (mut distance, gap, end) = if is_trunk { (0.45, 0.13, js::min(length * 0.42, 3.6)) } else { (0.25, 0.27, length * 0.97) };
        let mut bulb = 0.;
        while distance < end {
            let mut rest = distance;
            let mut segment = 1;
            while segment < points.len() - 1 && rest > points[segment].distance(points[segment - 1]) {
                rest -= points[segment].distance(points[segment - 1]);
                segment += 1;
            }
            let (from, to) = (points[segment - 1], points[segment]);
            let point = from.lerp(to, js::min(1., rest / to.distance(from)));
            let angle = if is_trunk { bulb * 0.62 } else { bulb * 2.4 };
            let around = if is_trunk { radius * 1.12 + 0.03 } else { radius * (1. - 0.8 * distance / length) + 0.025 };
            let (rise, depth) = if is_trunk { (0., 1.) } else { (js::sin(angle) * around, 0.5) };
            let place = [point.x + js::cos(angle) * around, point.y + rise, point.z + js::sin(angle) * around * depth];
            add(place, number as f64 * 0.37 + distance * 0.12);
            bulb += 1.;
            distance += gap;
        }
    }
    bulbs
}

impl LitTrees {
    /// Развешивает гирлянды по деревьям рядом с этим местом.
    pub fn around<'a>(tiles: impl IntoIterator<Item = TreeTile<'a>>, [x, y]: [f64; 2]) -> Self {
        let mut trees = Self::default();
        let mut cells = IndexMap::new();
        for TreeTile { origin: [origin_x, origin_y], places, looks } in tiles {
            if (origin_x + 250. - x).abs() > 950. || (origin_y + 250. - y).abs() > 950. {
                continue;
            }
            for (place, look) in places.as_chunks::<4>().0.iter().zip(looks.as_chunks::<4>().0) {
                let tree_x = f64::from(place[0]) + origin_x;
                let tree_y = origin_y - f64::from(place[2]);
                let (dx, dy) = (tree_x - x, tree_y - y);
                let kind = look[2] as usize;
                let is_lit = kind < TREE_KINDS
                    && look[0] > 3.
                    && trees.places[kind].len() < TREES_AT_ONCE
                    && dx * dx + dy * dy < 490000.
                    && is_in_garland_zone(tree_x, tree_y);
                if !is_lit {
                    continue;
                }
                trees.places[kind].push([tree_x as f32, 0.02, -tree_y as f32, place[3]]);
                trees.looks[kind].push([look[0], look[3]]);
                if dx.abs() < 520. && dy.abs() < 520. {
                    let cell = (tree_x / 8.) as i32 * 8192 + (tree_y / 8.) as i32;
                    cells.insert(cell, [tree_x, tree_y]);
                }
            }
        }
        trees.glows = cells.into_values().collect();
        trees
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_in_garland_zone_around_nevsky_and_squares_matches_old_game() {
        // Arrange
        let places = [(1800., -700., true), (1800., -640., false), (330., 60., true), (330., 121., false)];

        // Act
        let found = places.map(|(x, y, _)| is_in_garland_zone(x, y));

        // Assert
        assert_eq!(found, places.map(|(.., expected)| expected));
    }
}
