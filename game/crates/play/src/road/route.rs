use shared::js::{hypot, min};
use shared::random::Random;

use super::graph::{RoadNode, RoadPart};
use super::nearby::RoadSpot;

const TURN_BACK: f64 = 30.0;
const TRIES: usize = 12;

pub const UNREACHABLE: f64 = 1e9;

/// Двоичная куча: отдаёт самую дешёвую пару «цена, узел».
#[derive(Default)]
struct Heap {
    items: Vec<(f64, usize)>,
}

impl Heap {
    fn push(&mut self, cost: f64, node: usize) {
        let mut at = self.items.len();
        self.items.push((cost, node));
        while at > 0 && self.items[(at - 1) / 2].0 > self.items[at].0 {
            self.items.swap((at - 1) / 2, at);
            at = (at - 1) / 2;
        }
    }

    fn pop(&mut self) -> Option<(f64, usize)> {
        let last = self.items.pop()?;
        let Some(first) = self.items.first_mut() else { return Some(last) };
        let top = std::mem::replace(first, last);
        let mut at = 0;
        loop {
            let children = [at * 2 + 1, at * 2 + 2].into_iter().filter(|&child| child < self.items.len());
            let least = children.fold(at, |least, child| if self.items[child].0 < self.items[least].0 { child } else { least });
            if least == at {
                return Some(top);
            }
            self.items.swap(least, at);
            at = least;
        }
    }
}

/// Точка пути и участок, по которому к ней едут.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathPoint {
    pub place: [f64; 2],
    pub part: usize,
}

/// Пути от всех перекрёстков к цели.
#[derive(Clone, Debug)]
pub struct Route {
    pub goal: RoadSpot,
    /// Длина пути от перекрёстка.
    pub far: Vec<f64>,
    /// Следующий перекрёсток. Пусто у концов участка с целью.
    next: Vec<Option<usize>>,
    /// Перекрёстки от ближних к дальним.
    pub reached: Vec<usize>,
}

impl Route {
    pub(super) fn new(nodes: &[RoadNode], parts: &[RoadPart], goal: RoadSpot, limit: f64) -> Self {
        let mut far = vec![UNREACHABLE; nodes.len()];
        let mut next = vec![None; nodes.len()];
        let mut reached = Vec::new();
        let mut heap = Heap::default();
        let mut reach = |heap: &mut Heap, far: &mut Vec<f64>, node: usize, cost: f64, from: Option<usize>| {
            if cost < far[node] {
                (far[node], next[node]) = (cost, from);
                heap.push(cost, node);
            }
        };
        let part = &parts[goal.part];
        reach(&mut heap, &mut far, part.a, goal.at, None);
        reach(&mut heap, &mut far, part.b, part.length - goal.at, None);
        while let Some((cost, node)) = heap.pop() {
            if cost > far[node] || cost > limit {
                continue;
            }
            reached.push(node);
            for &(to, length) in &nodes[node].links {
                reach(&mut heap, &mut far, to, cost + length, Some(node));
            }
        }
        Self { goal, far, next, reached }
    }

    pub(super) fn distance_left(&self, parts: &[RoadPart], spot: &RoadSpot) -> f64 {
        if spot.part == self.goal.part {
            return (spot.at - self.goal.at).abs();
        }
        let part = &parts[spot.part];
        min(self.far[part.a] + spot.at, self.far[part.b] + part.length - spot.at)
    }

    /// Первый перекрёсток на пути. Разворачиваться невыгодно. Пусто, если цель на этом же участке.
    fn first_node(&self, parts: &[RoadPart], spot: &RoadSpot, heading: Option<[f64; 2]>) -> Option<usize> {
        if spot.part == self.goal.part {
            return None;
        }
        let &RoadPart { a, b, length, along, .. } = &parts[spot.part];
        let forward = heading.map_or(0.0, |heading| heading[0] * along[0] + heading[1] * along[1]);
        let price = |cost: f64, facing: f64| if facing < -0.3 { cost + TURN_BACK } else { cost };
        let back = (a, b, price(self.far[a] + spot.at, -forward));
        let ahead = (b, a, price(self.far[b] + length - spot.at, forward));
        let (best, spare) = if ahead.2 < back.2 { (ahead, back) } else { (back, ahead) };
        Some(if self.next[best.0] == Some(best.1) && spare.2 < UNREACHABLE { spare.0 } else { best.0 })
    }

    pub(super) fn path_along(
        &self,
        nodes: &[RoadNode],
        parts: &[RoadPart],
        from: &RoadSpot,
        heading: Option<[f64; 2]>,
        length: f64,
    ) -> Vec<PathPoint> {
        let mut points = vec![PathPoint { place: from.place, part: from.part }];
        let mut last = from.place;
        let mut node = self.first_node(parts, from, heading);
        let mut left = length;
        while let Some(at) = node.filter(|_| left > 0.0) {
            let place = [nodes[at].x, nodes[at].y];
            let gap = hypot(&[place[0] - last[0], place[1] - last[1]]);
            if gap > 0.4 {
                points.push(PathPoint { place, part: from.part });
                last = place;
            }
            left -= gap;
            node = self.next[at];
        }
        if left > 0.0 {
            points.push(PathPoint { place: self.goal.place, part: self.goal.part });
        }
        points
    }

    pub(super) fn sample(&self, nodes: &[RoadNode], near: f64, far: f64, random: &mut dyn Random) -> Option<[f64; 2]> {
        for _ in 0..TRIES {
            let node = *self.reached.get((random.unit() * self.reached.len() as f64) as usize)?;
            let links = &nodes[node].links;
            let (to, _) = links[(random.unit() * links.len() as f64) as usize];
            let share = random.unit();
            let cost = self.far[node] + (self.far[to] - self.far[node]) * share;
            if cost >= near && cost <= far {
                let (start, end) = (&nodes[node], &nodes[to]);
                return Some([start.x + (end.x - start.x) * share, start.y + (end.y - start.y) * share]);
            }
        }
        None
    }
}
