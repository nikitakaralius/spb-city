//! Дорожный граф: узлы, участки между ними, их направления и перекрёстки. Строится там, где понадобился.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

use shared::city::{City, Road};
use shared::driving::rules::{Lane, TurnSide, is_turn_allowed};
use shared::js::{self, max, min};
use shared::math::length2;

use crate::traffic::lanes::lanes_per_direction;

/// Участок дороги между узлами.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EdgeId(pub(super) u32);

/// Участок в одном направлении.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ArcId(pub(super) u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeId(pub(super) u32);

/// Номер перекрёстка из близких узлов.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ClusterId(pub(super) u32);

#[derive(Clone, Debug)]
pub struct Edge {
    pub road: usize,
    /// Номер первой точки дороги.
    pub first: usize,
    pub last: usize,
    pub length: f64,
    /// Направления: по порядку точек и против.
    arcs: [Option<ArcId>; 2],
    /// Отступы полос от начала и от конца.
    setbacks: [Option<f64>; 2],
}

#[derive(Clone, Debug)]
pub struct StreetArc {
    pub edge: EdgeId,
    pub road: usize,
    /// 1 по порядку точек дороги, -1 против.
    pub direction: i8,
    pub length: f64,
    pub lane_count: u32,
    pub from: NodeId,
    pub to: NodeId,
    inner_cluster: Option<Option<ClusterId>>,
    is_dead_end: Option<bool>,
}

type Stub = (EdgeId, i8);

#[derive(Clone, Debug)]
struct Node {
    key: i64,
    at: [f64; 2],
    out: Option<Arc<[ArcId]>>,
    incoming: Option<Arc<[ArcId]>>,
    stubs: Option<Arc<[Stub]>>,
    cluster: Option<Option<ClusterId>>,
}

/// Перекрёсток: где его первый узел.
#[derive(Clone, Copy, Debug)]
pub struct Cluster {
    pub at: [f64; 2],
}

/// Дороги, которые сходятся в узле, и номера их точек.
type RoadsByNode = HashMap<i64, Vec<(u32, u32)>>;

fn node_key([x, y]: [f64; 2]) -> i64 {
    (js::round(x * 4.0) * 200003.0 + js::round(y * 4.0)) as i64
}

fn index_nodes(city: &City) -> RoadsByNode {
    let mut nodes = RoadsByNode::new();
    for (road_index, road) in city.roads.iter().enumerate().filter(|(_, road)| road.class <= 4) {
        for point in 0..road.point_count() {
            nodes.entry(node_key(road.point(point))).or_default().push((road_index as u32, point as u32));
        }
    }
    nodes
}

/// Направление участка у его конца вдоль дороги: у последней точки при `direction` 1, у первой при -1.
fn heading_at_end(road: &Road, edge: &Edge, direction: i8) -> [f64; 2] {
    let (end, previous) = if direction > 0 { (edge.last, edge.last - 1) } else { (edge.first, edge.first + 1) };
    let (end, previous, d) = (road.point(end), road.point(previous), f64::from(direction));
    let (dx, dy) = ((end[0] - previous[0]) * d, (end[1] - previous[1]) * d);
    let span = js::or(length2(dx, dy), 1.0);
    [dx / span, dy / span]
}

/// Граф вместе со счётчиком номеров: машины и перекрёстки берут их из одного ряда, от чётности зависит, в какой шаг машина думает.
pub struct Graph {
    pub(in crate::traffic) city: Arc<City>,
    roads_by_node: RoadsByNode,
    edges_by_road: HashMap<usize, Range<u32>>,
    edges: Vec<Edge>,
    arcs: Vec<StreetArc>,
    nodes: Vec<Node>,
    node_ids: HashMap<i64, NodeId>,
    clusters: Vec<Cluster>,
    next_id: u32,
}

impl Graph {
    pub(super) fn new(city: Arc<City>) -> Self {
        Self {
            roads_by_node: index_nodes(&city),
            city,
            edges_by_road: HashMap::new(),
            edges: vec![],
            arcs: vec![],
            nodes: vec![],
            node_ids: HashMap::new(),
            clusters: vec![],
            next_id: 1,
        }
    }

    pub(in crate::traffic) fn take_id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id - 1
    }

    pub fn road(&self, index: usize) -> &Road {
        &self.city.roads[index]
    }

    pub fn edge(&self, id: EdgeId) -> &Edge {
        &self.edges[id.0 as usize]
    }

    pub fn arc(&self, id: ArcId) -> &StreetArc {
        &self.arcs[id.0 as usize]
    }

    #[cfg(test)]
    pub(in crate::traffic) fn set_lane_count(&mut self, arc: ArcId, lane_count: u32) {
        self.arcs[arc.0 as usize].lane_count = lane_count;
    }

    pub fn arc_road(&self, id: ArcId) -> &Road {
        self.road(self.arc(id).road)
    }

    pub fn cluster(&self, id: ClusterId) -> &Cluster {
        &self.clusters[id.0 as usize]
    }

    /// Участок направлением для правил движения.
    pub(in crate::traffic) fn rules_lane(&self, arc: ArcId) -> Lane<'_> {
        let &StreetArc { road, direction, lane_count, .. } = self.arc(arc);
        Lane { road: self.road(road), direction, lane_count }
    }

    /// Насколько поворот на угол `angle` уместен с этой полосы.
    pub(in crate::traffic) fn turn_preference(&self, arc: ArcId, lane: i32, angle: f64) -> f64 {
        self.rules_lane(arc).turn_preference(lane, self.node(self.arc(arc).to).at, angle)
    }

    /// Можно ли свернуть с одного направления на другое.
    pub(in crate::traffic) fn is_turn_allowed(&self, from: ArcId, to: ArcId) -> bool {
        let side = |id| {
            let arc = self.arc(id);
            TurnSide { road: self.road(arc.road), direction: arc.direction, edge: arc.edge.0 as usize }
        };
        is_turn_allowed(side(from), side(to), self.node(self.arc(from).to).at)
    }

    pub(in crate::traffic) fn heading_at_end(&self, edge: EdgeId, direction: i8) -> [f64; 2] {
        let edge = self.edge(edge);
        heading_at_end(self.road(edge.road), edge, direction)
    }

    /// Куда смотрит начало направления, по ходу движения.
    pub(in crate::traffic) fn heading_at_start(&self, arc: ArcId) -> [f64; 2] {
        let &StreetArc { edge, direction, .. } = self.arc(arc);
        let heading = self.heading_at_end(edge, -direction);
        heading.map(|axis| axis * f64::from(direction))
    }

    /// Куда смотрит конец направления, по ходу движения.
    pub(in crate::traffic) fn heading_at_finish(&self, arc: ArcId) -> [f64; 2] {
        let &StreetArc { edge, direction, .. } = self.arc(arc);
        self.heading_at_end(edge, direction).map(|axis| axis * f64::from(direction))
    }

    /// Участки дороги между узлами.
    pub fn road_edges(&mut self, road_index: usize) -> impl ExactSizeIterator<Item = EdgeId> + use<> {
        let range = match self.edges_by_road.get(&road_index) {
            Some(range) => range.clone(),
            None => {
                let range = self.split_road(road_index);
                self.edges_by_road.insert(road_index, range.clone());
                range
            }
        };
        (range.start..range.end).map(EdgeId)
    }

    fn split_road(&mut self, road_index: usize) -> Range<u32> {
        let road = &self.city.roads[road_index];
        let count = road.point_count();
        let first_edge = self.edges.len() as u32;
        let (mut start, mut length) = (0, 0.0);
        for i in 1..count {
            let (from, to) = (road.point(i - 1), road.point(i));
            length += length2(to[0] - from[0], to[1] - from[1]);
            if i < count - 1 && self.roads_by_node.get(&node_key(to)).map_or(0, Vec::len) < 2 {
                continue;
            }
            if length > 0.02 {
                self.edges.push(Edge { road: road_index, first: start, last: i, length, arcs: [None; 2], setbacks: [None; 2] });
            }
            (start, length) = (i, 0.0);
        }
        first_edge..self.edges.len() as u32
    }

    fn node(&self, id: NodeId) -> &Node {
        &self.nodes[id.0 as usize]
    }

    fn node_mut(&mut self, id: NodeId) -> &mut Node {
        &mut self.nodes[id.0 as usize]
    }

    pub fn node_at(&mut self, at: [f64; 2]) -> NodeId {
        let key = node_key(at);
        if let Some(&id) = self.node_ids.get(&key) {
            return id;
        }
        let id = NodeId(self.nodes.len() as u32);
        self.nodes.push(Node { key, at, out: None, incoming: None, stubs: None, cluster: None });
        self.node_ids.insert(key, id);
        id
    }

    fn end_point(&self, edge: EdgeId, direction: i8) -> [f64; 2] {
        let edge = self.edge(edge);
        self.road(edge.road).point(if direction > 0 { edge.last } else { edge.first })
    }

    /// Участки, выходящие из узла, с направлением от него.
    fn stubs(&mut self, node: NodeId) -> Arc<[Stub]> {
        if let Some(stubs) = &self.node(node).stubs {
            return stubs.clone();
        }
        let mut stubs: Vec<Stub> = vec![];
        for (road_index, point) in self.roads_by_node.get(&self.node(node).key).cloned().unwrap_or_default() {
            if self.road(road_index as usize).point_count() < 2 {
                continue;
            }
            for id in self.road_edges(road_index as usize) {
                let edge = self.edge(id);
                let (starts, ends) = (edge.first == point as usize, edge.last == point as usize);
                if starts && !stubs.contains(&(id, 1)) {
                    stubs.push((id, 1));
                }
                if ends && !stubs.contains(&(id, -1)) {
                    stubs.push((id, -1));
                }
            }
        }
        let stubs: Arc<[Stub]> = stubs.into();
        self.node_mut(node).stubs = Some(stubs.clone());
        stubs
    }

    /// Направление участка, заводится при первом обращении.
    pub fn arc_of(&mut self, edge: EdgeId, direction: i8) -> ArcId {
        let side = usize::from(direction < 0);
        if let Some(arc) = self.edge(edge).arcs[side] {
            return arc;
        }
        let &Edge { road: road_index, length, .. } = self.edge(edge);
        let road = self.road(road_index);
        let planned = road.rules.as_ref().and_then(|rules| rules.lanes);
        let lane_count = match planned {
            Some(lanes) if direction > 0 => lanes.forward,
            Some(lanes) => lanes.backward,
            None => lanes_per_direction(road),
        };
        let (from, to) = (self.end_point(edge, -direction), self.end_point(edge, direction));
        let (from, to) = (self.node_at(from), self.node_at(to));
        let id = ArcId(self.arcs.len() as u32);
        self.take_id();
        self.arcs.push(StreetArc {
            edge,
            road: road_index,
            direction,
            length,
            lane_count,
            from,
            to,
            inner_cluster: None,
            is_dead_end: None,
        });
        self.edges[edge.0 as usize].arcs[side] = Some(id);
        id
    }

    fn arcs_at(&mut self, node: NodeId, side: i8) -> Arc<[ArcId]> {
        let stubs = self.stubs(node);
        let mut arcs = vec![];
        for &(edge, direction) in &*stubs {
            if self.road(self.edge(edge).road).permits(direction * side) {
                arcs.push(self.arc_of(edge, direction * side));
            }
        }
        arcs.into()
    }

    /// Направления, по которым можно выехать из узла.
    pub fn out_arcs(&mut self, node: NodeId) -> Arc<[ArcId]> {
        if let Some(arcs) = &self.node(node).out {
            return arcs.clone();
        }
        let arcs = self.arcs_at(node, 1);
        self.node_mut(node).out = Some(arcs.clone());
        arcs
    }

    /// Направления, которые ведут в узел.
    pub fn in_arcs(&mut self, node: NodeId) -> Arc<[ArcId]> {
        if let Some(arcs) = &self.node(node).incoming {
            return arcs.clone();
        }
        let arcs = self.arcs_at(node, -1);
        self.node_mut(node).incoming = Some(arcs.clone());
        arcs
    }

    /// Отступ полосы от узла, чтобы поворот поместился на перекрёстке.
    pub(in crate::traffic) fn junction_setback(&mut self, id: EdgeId, direction: i8) -> f64 {
        let side = usize::from(direction > 0);
        if let Some(setback) = self.edge(id).setbacks[side] {
            return setback;
        }
        let at = self.end_point(id, direction);
        let node = self.node_at(at);
        let stubs = self.stubs(node);
        let heading = self.heading_at_end(id, direction);
        let width = self.road(self.edge(id).road).width;
        let mut setback = match stubs.len() {
            0 | 1 => 1.0,
            2 => 4.0,
            _ => 5.0,
        };
        for &(other, other_direction) in stubs.iter().filter(|(other, _)| *other != id) {
            let other_width = self.road(self.edge(other).road).width;
            if stubs.len() == 2 && (other_width - width).abs() > 2.0 {
                setback = max(setback, 11.0);
            }
            let other_heading = self.heading_at_end(other, -other_direction);
            let cross = (heading[0] * other_heading[1] - heading[1] * other_heading[0]).abs();
            if cross > 0.35 {
                let room = if stubs.len() > 2 { 4.2 } else { 2.5 };
                setback = max(setback, min(17.0, other_width / 2.0 / max(0.6, cross) + room));
            }
        }
        setback = min(setback, self.edge(id).length * 0.42);
        self.edges[id.0 as usize].setbacks[side] = Some(setback);
        setback
    }

    /// Перекрёсток: узлы с развилкой ближе 26 метров друг к другу считаются одним.
    pub fn junction_cluster(&mut self, node: NodeId) -> Option<ClusterId> {
        if let Some(cluster) = self.node(node).cluster {
            return cluster;
        }
        if self.stubs(node).len() < 3 {
            self.node_mut(node).cluster = Some(None);
            return None;
        }
        let center = self.node(node).at;
        let id = ClusterId(self.clusters.len() as u32);
        self.take_id();
        self.clusters.push(Cluster { at: center });
        self.node_mut(node).cluster = Some(Some(id));
        let mut stack = vec![(node, 0.0)];
        let mut visited = HashSet::from([node]);
        while let Some((current, travelled)) = stack.pop() {
            for &(edge, _) in &*self.stubs(current) {
                let length = self.edge(edge).length;
                if travelled + length > 26.0 {
                    continue;
                }
                for direction in [-1, 1] {
                    let at = self.end_point(edge, direction);
                    let neighbor = self.node_at(at);
                    let Node { at, cluster, .. } = *self.node(neighbor);
                    if visited.contains(&neighbor) || cluster.is_some() || length2(at[0] - center[0], at[1] - center[1]) > 46.0 {
                        continue;
                    }
                    visited.insert(neighbor);
                    match self.stubs(neighbor).len() {
                        0 | 1 => {}
                        2 => stack.push((neighbor, travelled + length)),
                        _ => {
                            self.node_mut(neighbor).cluster = Some(Some(id));
                            stack.push((neighbor, 0.0));
                        }
                    }
                }
            }
        }
        Some(id)
    }

    /// Перекрёсток, внутри которого целиком лежит короткий участок.
    pub(in crate::traffic) fn inner_cluster(&mut self, id: ArcId) -> Option<ClusterId> {
        let &StreetArc { length, from, to, inner_cluster, .. } = self.arc(id);
        if let Some(cluster) = inner_cluster {
            return cluster;
        }
        let near = if length < 27.0 { self.junction_cluster(from) } else { None };
        let cluster = near.filter(|_| self.junction_cluster(to) == near);
        self.arcs[id.0 as usize].inner_cluster = Some(cluster);
        cluster
    }

    /// Ведёт ли направление в тупик, где придётся разворачиваться.
    pub(in crate::traffic) fn is_dead_end(&mut self, arc: ArcId) -> bool {
        self.is_dead_end_within(arc, 7)
    }

    fn is_dead_end_within(&mut self, id: ArcId, depth: u32) -> bool {
        let &StreetArc { edge, to, is_dead_end, .. } = self.arc(id);
        if let Some(is_dead_end) = is_dead_end {
            return is_dead_end;
        }
        if depth < 1 {
            return false;
        }
        let heading = self.heading_at_finish(id);
        let is_dead_end = self.out_arcs(to).iter().all(|&following| {
            if self.arc(following).edge == edge || !self.is_turn_allowed(id, following) {
                return true;
            }
            let next = self.heading_at_start(following);
            heading[0] * next[0] + heading[1] * next[1] < -0.86 || self.is_dead_end_within(following, depth - 1)
        });
        if is_dead_end || depth > 6 {
            self.arcs[id.0 as usize].is_dead_end = Some(is_dead_end);
        }
        is_dead_end
    }
}
