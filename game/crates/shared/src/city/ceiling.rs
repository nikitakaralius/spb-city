//! Потолок под низкими мостами: дороги и набережные рядом с мостом не поднимаются выше его настила.

use std::collections::HashMap;

use super::roads::Road;
use crate::js;
use crate::math::length2;

const CLEARANCE_SLOPE: f64 = 0.12;
const CELL: f64 = 20.0;

#[derive(Clone, Copy, Debug)]
struct DeckSegment {
    half_width: f64,
    start: [f64; 2],
    step: [f64; 2],
    start_height: f64,
    end_height: f64,
}

impl DeckSegment {
    fn limit(&self, x: f64, y: f64, height: f64) -> f64 {
        let [dx, dy] = self.step;
        let (px, py) = (x - self.start[0], y - self.start[1]);
        let length = js::or(length2(dx, dy), 0.01);
        let along = (px * dx + py * dy) / length;
        let across = (px * dy - py * dx).abs() / length;
        let beyond = js::max(js::max(0.0, -along), along - length);
        let deck = self.start_height + (self.end_height - self.start_height) * js::clamp(along / length, 0.0, 1.0);
        deck + CLEARANCE_SLOPE * length2(beyond, js::max(0.0, across - self.half_width)) + 3.0 * js::max(0.0, height - deck - 0.7)
    }
}

#[derive(Clone, Debug)]
pub struct BridgeCeiling {
    cells: HashMap<[i32; 2], Vec<DeckSegment>>,
}

fn cell_at(v: f64) -> i32 {
    (v / CELL).floor() as i32
}

impl BridgeCeiling {
    /// `None`, если низких мостов нет.
    pub fn new(roads: &[Road]) -> Option<Self> {
        let mut ceiling = Self { cells: HashMap::new() };
        for road in roads.iter().filter(|road| Self::is_low_bridge(road)) {
            ceiling.add(road, false);
        }
        if ceiling.cells.is_empty() {
            return None;
        }
        // соседние улицы добавляются только в клетки, где уже есть мост
        let has_bridge: Vec<&Road> = roads
            .iter()
            .filter(|road| !road.is_bridge && (1..5).contains(&road.class) && !road.has_own_deck)
            .filter(|road| (0..road.point_count()).any(|i| ceiling.cells.contains_key(&road.point(i).map(cell_at))))
            .collect();
        for road in has_bridge {
            ceiling.add(road, true);
        }
        Some(ceiling)
    }

    pub(super) fn is_low_bridge(road: &Road) -> bool {
        let is_kept = (1..5).contains(&road.class) || road.is_extra_deck;
        road.is_bridge && road.is_over_water && !road.has_own_deck && is_kept && !road.is_high_bridge()
    }

    fn add(&mut self, road: &Road, only_existing: bool) {
        let reach = road.width / 2.0 + 7.0;
        for i in 1..road.point_count() {
            let (a, b) = (road.point(i - 1), road.point(i));
            let segment = DeckSegment {
                half_width: road.width / 2.0,
                start: a,
                step: [b[0] - a[0], b[1] - a[1]],
                start_height: road.height(i - 1),
                end_height: road.height(i),
            };
            let range = |axis: usize| cell_at(js::min(a[axis], b[axis]) - reach)..=cell_at(js::max(a[axis], b[axis]) + reach);
            for cell_x in range(0) {
                for cell_y in range(1) {
                    if only_existing {
                        if let Some(cell) = self.cells.get_mut(&[cell_x, cell_y]) {
                            cell.push(segment);
                        }
                    } else {
                        self.cells.entry([cell_x, cell_y]).or_default().push(segment);
                    }
                }
            }
        }
    }

    /// Высота, опущенная под потолок.
    pub fn limit(&self, x: f64, y: f64, height: f64) -> f64 {
        let cell = self.cells.get(&[cell_at(x), cell_at(y)]);
        cell.into_iter().flatten().fold(height, |limited, segment| {
            let ceiling = segment.limit(x, y, height);
            if ceiling < limited { ceiling } else { limited }
        })
    }
}
