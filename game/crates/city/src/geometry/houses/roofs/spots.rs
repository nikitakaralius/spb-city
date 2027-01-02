use std::f64::consts::PI;

use shared::city::hash01;
use shared::js::{atan2, round};
use shared::math::{clamp01, length2};

use super::super::outline::{edges, longest_edge};
use super::super::{House, Ring};
use crate::geometry::is_inside_rings;
use crate::tiles::bounds_of;

/// Место на крыше и поворот вдоль стены.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spot {
    pub at: [f64; 2],
    pub angle: f64,
}

fn half_turn(angle: f64) -> f64 {
    ((angle % PI) + PI) % PI
}

fn is_clear(spots: &[Spot], x: f64, y: f64, distance: f64) -> bool {
    !spots.iter().any(|spot| length2(spot.at[0] - x, spot.at[1] - y) < distance)
}

/// Расстояние до края крыши, снаружи минус один.
fn depth_inside(rings: &[Ring], x: f64, y: f64) -> f64 {
    if !is_inside_rings(rings, [x, y]) {
        return -1.0;
    }
    let to_edge = |(a, b): ([f64; 2], [f64; 2])| {
        let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
        let t = clamp01(((x - a[0]) * ex + (y - a[1]) * ey) / (ex * ex + ey * ey + 0.000001));
        length2(a[0] + ex * t - x, a[1] + ey * t - y)
    };
    rings.iter().flat_map(|ring| edges(ring)).map(to_edge).fold(1e9, f64::min)
}

/// Случайные места вдали от краёв и от частей, которые стоят на крыше.
pub(super) fn scatter_over_roof(house: House<'_>, rings: &[Ring], wanted: usize) -> Vec<Spot> {
    let angle = longest_edge(&rings[0]).map_or(0.0, |(_, [dx, dy])| atan2(dy, dx));
    let [x0, y0, x1, y1] = bounds_of(rings[0].iter().copied());
    let raised: Vec<Vec<Ring>> = house.raised_neighbours().iter().map(House::rings).collect();
    let number = house.number as f64;
    let mut spots: Vec<Spot> = Vec::new();
    for attempt in 0..wanted * 14 {
        if spots.len() == wanted {
            break;
        }
        let placed = spots.len() as f64;
        let x = x0 + (x1 - x0) * hash01(number * 3.0 + placed, attempt as f64 + 300.0);
        let y = y0 + (y1 - y0) * hash01(number * 5.0 + placed, attempt as f64 + 700.0);
        let is_covered = || raised.iter().any(|rings| is_inside_rings(rings, [x, y]));
        if depth_inside(rings, x, y) >= 2.9 && is_clear(&spots, x, y, 15.0) && !is_covered() {
            spots.push(Spot { at: [x, y], angle: half_turn(angle) });
        }
    }
    spots
}

/// Места вдоль кромки крыши, в четырёх метрах от неё.
pub(super) fn scatter_along_edges(rings: &[Ring], taken: &[Spot]) -> Vec<Spot> {
    let mut spots: Vec<Spot> = Vec::new();
    for (a, b) in rings.iter().flat_map(|ring| edges(ring)) {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let length = length2(dx, dy);
        if length < 16.0 {
            continue;
        }
        let count = round(length / 12.0);
        for k in 0..count as usize {
            let t = (k as f64 + 0.5) / count;
            let x = a[0] + dx * t - (dy / length) * 4.1;
            let y = a[1] + dy * t + (dx / length) * 4.1;
            if spots.len() < 18 && depth_inside(rings, x, y) >= 2.2 && is_clear(taken, x, y, 6.0) && is_clear(&spots, x, y, 3.4) {
                spots.push(Spot { at: [x, y], angle: half_turn(atan2(dy, dx)) });
            }
        }
    }
    spots
}
