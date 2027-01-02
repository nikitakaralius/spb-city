use shared::math::length2;

use super::outline::edge_at;
use super::{COVER_CELL, House, Ring, cells_under};
use crate::geometry::is_inside_rings;

struct Neighbour {
    bounds: [f64; 4],
    rings: Vec<Ring>,
    height: f64,
}

/// Дома вплотную к этому: какой высоты сосед накрывает точку.
pub struct NeighbourCover {
    neighbours: Vec<Neighbour>,
}

impl NeighbourCover {
    pub fn around(house: House<'_>) -> Self {
        let [x0, y0, x1, y1] = house.bounds();
        let own = [x0 - 3.0, y0 - 3.0, x1 + 3.0, y1 + 3.0];
        let mut numbers: Vec<u32> =
            cells_under(own, COVER_CELL, 0).filter_map(|cell| house.index.covers.get(&cell)).flatten().copied().collect();
        numbers.sort_unstable();
        numbers.dedup();
        let others = numbers.into_iter().map(|number| House { number: number as usize, ..house }).filter(|other| {
            let [ox0, oy0, ox1, oy1] = other.bounds();
            other.number != house.number && ox0 < own[2] && ox1 > own[0] && oy0 < own[3] && oy1 > own[1]
        });
        Self { neighbours: others.map(|other| Neighbour { bounds: other.bounds(), rings: other.rings(), height: other.top() }).collect() }
    }

    /// Высота самого высокого соседа над точкой, 0: открыто.
    pub fn height_at(&self, x: f64, y: f64) -> f64 {
        self.neighbours.iter().fold(0.0, |highest, neighbour| {
            let [x0, y0, x1, y1] = neighbour.bounds;
            let is_higher = neighbour.height > highest && x >= x0 && x <= x1 && y >= y0 && y <= y1;
            if is_higher && is_inside_rings(&neighbour.rings, [x, y]) { neighbour.height } else { highest }
        })
    }
}

/// Точка в полуметре перед стеной, доля длины стены `t`.
fn in_front(ring: &[[f64; 2]], edge: usize) -> (f64, impl Fn(f64) -> [f64; 2]) {
    let (a, b) = edge_at(ring, edge);
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let length = shared::js::or(length2(dx, dy), 1.0);
    (length, move |t| [a[0] + dx * t + (dy / length) * 0.5, a[1] + dy * t - (dx / length) * 0.5])
}

/// Закрыта ли стена почти целиком.
pub fn is_edge_covered(is_covered: impl Fn(f64, f64) -> bool, ring: &[[f64; 2]], edge: usize) -> bool {
    let (_, place) = in_front(ring, edge);
    [0.2, 0.5, 0.8].into_iter().map(place).filter(|&[x, y]| is_covered(x, y)).count() > 1
}

/// Кусок стены в долях длины.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EdgeSpan {
    pub from: f64,
    pub to: f64,
    pub is_covered: bool,
}

/// Делит стену на закрытые соседом и открытые куски.
pub fn split_edge_by_cover(cover: &NeighbourCover, ring: &[[f64; 2]], edge: usize) -> Vec<EdgeSpan> {
    let (length, place) = in_front(ring, edge);
    let is_covered_at = |t: f64| {
        let [x, y] = place(t);
        cover.height_at(x, y) > 0.0
    };
    let samples = [0.03, 0.27, 0.5, 0.73, 0.97].map(is_covered_at);
    if samples.iter().all(|&sample| sample == samples[0]) {
        return vec![EdgeSpan { from: 0.0, to: 1.0, is_covered: samples[0] }];
    }
    let steps = length.ceil().min(60.0);
    let mut spans: Vec<EdgeSpan> = Vec::new();
    for i in 0..steps as usize {
        let (from, to) = (i as f64 / steps, (i as f64 + 1.0) / steps);
        let is_covered = is_covered_at((i as f64 + 0.5) / steps);
        match spans.last_mut() {
            Some(last) if last.is_covered == is_covered => last.to = to,
            _ => spans.push(EdgeSpan { from, to, is_covered }),
        }
    }
    drop_short_spans(&mut spans, length);
    let mut i = 1;
    while i < spans.len() {
        if spans[i].is_covered == spans[i - 1].is_covered {
            spans[i - 1].to = spans[i].to;
            spans.remove(i);
            continue;
        }
        let (mut low, mut high) = (spans[i].from - 1.5 / steps, spans[i].from + 1.5 / steps);
        let is_low_covered = is_covered_at(low);
        if is_low_covered != is_covered_at(high) {
            for _ in 0..6 {
                let middle = (low + high) / 2.0;
                if is_covered_at(middle) == is_low_covered { low = middle } else { high = middle }
            }
        }
        let border = (low + high) / 2.0;
        spans[i].from = border;
        spans[i - 1].to = border;
        i += 1;
    }
    spans
}

/// Куски короче двух с половиной метров отдаёт соседнему.
fn drop_short_spans(spans: &mut Vec<EdgeSpan>, length: f64) {
    let mut i = 0;
    while i < spans.len() && spans.len() > 1 {
        if (spans[i].to - spans[i].from) * length >= 2.5 {
            i += 1;
            continue;
        }
        if i > 0 {
            spans[i - 1].to = spans[i].to;
        } else {
            spans[1].from = 0.0;
        }
        spans.remove(i);
    }
}
