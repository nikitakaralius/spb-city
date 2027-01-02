use render::water::{Sea, sin_hash};
use shared::geometry::PropMesh;
use shared::js::{cos, sin};
use shared::math::fract;

use super::Sitter;
use crate::people::clips::Clip;
use crate::people::crowd::person::{Act, People, Person};
use crate::people::street::StreetWorld;

fn hash2(x: f64, y: f64) -> f64 {
    let (a, b) = (fract(x * 0.1031), fract(y * 0.1031));
    let mix = a * (b + 33.33) + b * (a + 33.33) + a * (a + 33.33);
    fract((a + mix + (b + mix)) * (a + mix))
}

/// Расстояние до трещины льда по ячейкам Вороного.
fn ice_crack_edge(x: f64, y: f64) -> f64 {
    let (x, y) = (x * 0.075, y * 0.095);
    let (cell_x, cell_y) = (x.floor(), y.floor());
    let (mut nearest, mut second) = (8.0, 8.0);
    for row in -1..2 {
        for column in -1..2 {
            let (column, row) = (cell_x + f64::from(column), cell_y + f64::from(row));
            let dx = column + hash2(column, row) * 0.8 + 0.1 - x;
            let dy = row + hash2(column + 41.3, row + 41.3) * 0.8 + 0.1 - y;
            let distance_sq = dx * dx + dy * dy;
            if distance_sq < nearest {
                second = nearest;
                nearest = distance_sq;
            } else if distance_sq < second {
                second = distance_sq;
            }
        }
    }
    f64::sqrt(second) - f64::sqrt(nearest)
}

/// Расставляет рыбаков на крепком льду рядом.
pub fn ice_fishers_near(people: &mut People, [x, y]: [f64; 2], ice_height: f64, world: &dyn StreetWorld, sea: &Sea) -> Vec<Sitter> {
    let is_good_ice = |x: f64, y: f64| {
        world.is_water(x, y)
            && ice_crack_edge(x, y) > 0.24
            && [[9.0, 0.0], [-9.0, 0.0], [0.0, 9.0], [0.0, -9.0]].iter().all(|[dx, dy]| world.is_water(x + dx, y + dy))
            && sea.openness(x, y) > 0.12
            && sea.ice_cover(x, y) > 0.9
            && [[5.0, 0.0], [-5.0, 0.0], [0.0, 5.0], [0.0, -5.0]].iter().all(|[dx, dy]| sea.ice_cover(x + dx, y + dy) > 0.55)
    };
    let mut fishers = Vec::new();
    let (cell_x, cell_y) = ((x / 30.0).floor(), (y / 30.0).floor());
    for row in -6..=6 {
        for column in -6..=6 {
            let (row, column) = (cell_y + f64::from(row), cell_x + f64::from(column));
            let random = sin_hash(column, row);
            if random > 0.45 {
                continue;
            }
            let x = (column + 0.2 + 0.6 * sin_hash(row, column)) * 30.0;
            let y = (row + 0.2 + 0.6 * sin_hash(column + 3.0, row)) * 30.0;
            if !is_good_ice(x, y) {
                continue;
            }
            let group = 1 + ((random * 77.0) % 3.0).floor() as i32;
            let heading = sin_hash(column, row + 9.0) * FULL_TURN;
            for number in 0..group {
                let angle = heading + f64::from(number) * 2.3;
                let [x, y] = if number == 0 { [x, y] } else { [x + sin(angle) * 4.5, y + cos(angle) * 4.5] };
                if number > 0 && !is_good_ice(x, y) {
                    continue;
                }
                let act = Some(Act::forever(Clip::IceFish));
                let person = Person { is_sitting: true, is_ice_fisher: true, act, ..Person::new(sin_hash(x, y), 0.94) };
                let threshold = sin_hash(f64::from(number) + 1.0, random) * 0.32;
                fishers.push(Sitter::new(people, person.at(x, y, ice_height + 0.05 - 0.31, angle * 1.7), threshold));
            }
        }
    }
    fishers
}

/// Полный оборот с точностью старой игры.
#[allow(clippy::approx_constant)]
const FULL_TURN: f64 = 6.28;

const STEEL: [f64; 4] = [0.8, 0.84, 0.9, 0.5];
const WATER: [f64; 4] = [0.012, 0.03, 0.045, 0.55];
const CASE: [f64; 4] = [0.62, 0.2, 0.05, 0.55];
const AUGER: [f64; 4] = [0.32, 0.35, 0.38, 0.55];
const ORANGE: [f64; 4] = [0.75, 0.5, 0.05, 0.55];
const FISH: [f64; 4] = [0.42, 0.46, 0.48, 0.55];

/// Снасти рыбака: ящик, лунка, ледобур, удочка, рыба, термос.
pub fn ice_fisher_gear() -> PropMesh {
    let mut m = PropMesh::default();
    m.block([0.0, 0.0, -0.06], [0.44, 0.36, 0.34], CASE);
    m.block([0.0, 0.36, -0.06], [0.46, 0.03, 0.36], [0.09, 0.1, 0.12, 0.55]);
    m.block([0.0, 0.16, 0.112], [0.3, 0.04, 0.01], ORANGE);
    m.cylinder([0.0, 0.0, 0.98], &[[0.4, 0.0], [0.3, 0.05], [0.19, 0.07], [0.145, 0.02]], STEEL, 14, [1.0; 2]);
    m.cylinder([0.0, 0.008, 0.98], &[[0.15, 0.0], [0.001, 0.004]], WATER, 14, [1.0; 2]);
    m.block([-0.17, 0.52, 0.6], [0.012, 0.012, 0.34], [0.05, 0.05, 0.06, 0.55]);
    for i in 0..5 {
        let i = f64::from(i);
        m.block([-0.17 + i * 0.034, 0.52 - i * 0.012, 0.77 + i * 0.045], [0.006, 0.006, 0.05], [0.9, 0.35, 0.05, 0.6]);
    }
    m.block([-0.02, 0.02, 0.99], [0.003, 0.45, 0.003], STEEL);
    m.cylinder([0.75, 0.0, 0.5], &[[0.02, 0.0], [0.02, 1.05]], AUGER, 7, [1.0; 2]);
    for i in 0..9 {
        let i = f64::from(i);
        let angle = i * 1.1;
        m.block([0.75 + cos(angle) * 0.05, 0.02 + i * 0.055, 0.5 + sin(angle) * 0.05], [0.09, 0.012, 0.09], AUGER);
    }
    m.block([0.75, 1.05, 0.5], [0.26, 0.03, 0.03], AUGER);
    m.block([0.87, 1.05, 0.5], [0.03, 0.14, 0.03], ORANGE);
    for i in 0..4 {
        let base = [-0.5 + f64::from(i) * 0.09, 0.005, 0.72 + f64::from(i % 2) * 0.12];
        m.tapered_block(base, [0.045, 0.03, 0.2 + f64::from(i % 3) * 0.03], FISH, [0.35, 1.0]);
    }
    let thermos = [[0.045, 0.0], [0.045, 0.24], [0.03, 0.26], [0.03, 0.31], [0.0, 0.31]];
    m.cylinder([-0.42, 0.0, 0.05], &thermos, [0.05, 0.18, 0.12, 0.55], 9, [1.0; 2]);
    m
}
