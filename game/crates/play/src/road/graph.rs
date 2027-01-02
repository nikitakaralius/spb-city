use std::collections::HashMap;

use shared::js::{hypot, max, round};

const CAR_HALF: f64 = 0.95;
const PARKED: f64 = 2.1;
const KERB: f64 = 0.3;
const SHORTEST: f64 = 0.05;

/// Прямой участок улицы между узлами `a` и `b`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoadPart {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub length: f64,
    pub width: f64,
    /// Сколько метров от оси может проехать машина.
    pub half: f64,
    pub along: [f64; 2],
    /// То же, но мимо стоящих у края.
    pub clean: f64,
    pub a: usize,
    pub b: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RoadNode {
    pub x: f64,
    pub y: f64,
    /// Сосед и длина до него.
    pub links: Vec<(usize, f64)>,
}

/// Улица, как её видит погоня.
#[derive(Clone, Copy, Debug)]
pub struct Street<'a> {
    /// Точки подряд: x, y, x, y.
    pub points: &'a [f32],
    pub width: f64,
    pub class: u8,
}

fn node_key(x: f64, y: f64) -> i64 {
    round(x * 4.0) as i64 * 200_003 + round(y * 4.0) as i64
}

#[derive(Default)]
struct Nodes {
    nodes: Vec<RoadNode>,
    by_key: HashMap<i64, usize>,
}

impl Nodes {
    fn at(&mut self, [x, y]: [f64; 2]) -> usize {
        *self.by_key.entry(node_key(x, y)).or_insert_with(|| {
            self.nodes.push(RoadNode { x, y, links: Vec::new() });
            self.nodes.len() - 1
        })
    }
}

/// Граф улиц: прямые участки и перекрёстки.
pub fn build_graph<'a>(streets: impl IntoIterator<Item = Street<'a>>) -> (Vec<RoadNode>, Vec<RoadPart>) {
    let mut nodes = Nodes::default();
    let mut parts = Vec::new();
    for Street { points, width, class } in streets {
        let places: Vec<[f64; 2]> = points.as_chunks::<2>().0.iter().map(|&[x, y]| [x.into(), y.into()]).collect();
        for (&from, &to) in places.iter().zip(places.iter().skip(1)) {
            let length = hypot(&[to[0] - from[0], to[1] - from[1]]);
            if length < SHORTEST {
                continue;
            }
            let half = max(0.5, width / 2.0 - CAR_HALF);
            let clean = max(0.5, half - if class >= 2 && width >= 7.0 { PARKED } else { KERB });
            let along = [(to[0] - from[0]) / length, (to[1] - from[1]) / length];
            let (a, b) = (nodes.at(from), nodes.at(to));
            parts.push(RoadPart { from, to, length, width, half, along, clean, a, b });
            nodes.nodes[a].links.push((b, length));
            nodes.nodes[b].links.push((a, length));
        }
    }
    (nodes.nodes, parts)
}
