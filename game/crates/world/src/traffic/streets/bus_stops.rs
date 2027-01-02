//! Автобусные остановки вдоль участка дороги.

use std::collections::HashMap;

use shared::city::{City, Road};
use shared::js;
use shared::math::length2;

use super::graph::Edge;

const BUS_STOP: u8 = 2;
const CELL: f64 = 30.0;

fn cell(x: f64, y: f64) -> [i32; 2] {
    [x, y].map(|axis| (axis / CELL).floor() as i32)
}

#[derive(Clone, Copy)]
struct Stop {
    /// Номер среди мелочей улицы.
    node: usize,
    at: [f64; 2],
}

pub(super) struct BusStopIndex {
    cells: HashMap<[i32; 2], Vec<Stop>>,
}

impl BusStopIndex {
    pub fn new(city: &City) -> Self {
        let mut cells: HashMap<_, Vec<_>> = HashMap::new();
        for (index, node) in city.street_nodes.iter().enumerate().filter(|(_, node)| node.kind == BUS_STOP) {
            cells.entry(cell(node.x, node.y)).or_default().push(Stop { node: index, at: [node.x, node.y] });
        }
        Self { cells }
    }

    fn near(&self, x: f64, y: f64) -> impl Iterator<Item = Stop> + '_ {
        let steps = [-1.0, 0.0, 1.0];
        let cells = steps.into_iter().flat_map(move |dx| steps.map(|dy| cell(x + dx * CELL, y + dy * CELL)));
        cells.filter_map(|cell| self.cells.get(&cell)).flatten().copied()
    }

    /// Расстояния остановок от начала участка, на стороне движения.
    pub fn along(&self, road: &Road, edge: &Edge, direction: i8) -> Vec<f64> {
        let mut stops: Vec<f64> = vec![];
        let mut seen: Vec<usize> = vec![];
        let mut along = 0.0;
        for i in edge.first..edge.last {
            let (a, b) = (road.point(i), road.point(i + 1));
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let length = js::or(length2(dx, dy), 1.0);
            let mut step = 0.0;
            while step <= length + 15.0 {
                for stop in self.near(a[0] + (dx / length) * step, a[1] + (dy / length) * step) {
                    let (x, y) = (stop.at[0] - a[0], stop.at[1] - a[1]);
                    let on_segment = (x * dx + y * dy) / length;
                    let side = ((x * dy - y * dx) / length) * f64::from(direction);
                    let is_here =
                        on_segment >= 0.0 && on_segment < length && side > road.width / 2.0 - 2.0 && side < road.width / 2.0 + 8.0;
                    if !is_here || seen.contains(&stop.node) {
                        continue;
                    }
                    seen.push(stop.node);
                    if !stops.iter().any(|known| (known - along - on_segment).abs() < 30.0) {
                        stops.push(along + on_segment);
                    }
                }
                step += 15.0;
            }
            along += length;
        }
        stops
    }
}
