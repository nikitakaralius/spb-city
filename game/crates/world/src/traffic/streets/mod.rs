//! Улицы для машин: граф дорог, полосы и повороты. Всё строится при первом обращении и остаётся.

mod bus_stops;
mod graph;
mod path;

use std::collections::HashMap;
use std::sync::Arc;

pub use graph::{ArcId, Cluster, ClusterId, Edge, EdgeId, Graph, NodeId, StreetArc};
pub use path::{CarPath, Connector, PathId, PathPoint, SpeedLimit, StopLine};
use shared::city::{City, Road};
use shared::js::{self, atan2, clamp};
use shared::math::length2;
use shared::traffic::{RoadStop, SignalPost, TrafficSignals};

use self::bus_stops::BusStopIndex;
use self::path::{PathOwner, fit_turn_line, offset_edge_line, round_corners};
use super::lanes::lane_offset;

/// Середина проезжей части вместо полосы: так едет кортеж.
pub const MIDDLE_LANE: i32 = -1;

/// Стоп-линии города: по дорогам и по клеткам.
struct StopLines {
    by_road: HashMap<usize, Vec<RoadStop>>,
    cells: HashMap<[i32; 2], Vec<SignalPost>>,
}

fn stop_line_cell(x: f64, y: f64) -> [i32; 2] {
    [x, y].map(|axis| (axis / 8.0).floor() as i32)
}

impl StopLines {
    fn new(signals: &TrafficSignals) -> Self {
        let mut cells: HashMap<_, Vec<_>> = HashMap::new();
        for post in &signals.posts {
            cells.entry(stop_line_cell(post.x, post.y)).or_default().push(*post);
        }
        Self { by_road: signals.stops.clone(), cells }
    }

    fn near(&self, x: f64, y: f64) -> impl Iterator<Item = &SignalPost> {
        let steps = [-1.0, 0.0, 1.0];
        let cells = steps.into_iter().flat_map(move |dx| steps.map(|dy| stop_line_cell(x + dx * 8.0, y + dy * 8.0)));
        cells.filter_map(|cell| self.cells.get(&cell)).flatten()
    }
}

/// Граф дорог вместе с построенными путями.
pub struct Streets {
    pub graph: Graph,
    paths: Vec<CarPath>,
    lanes: HashMap<(ArcId, i32), PathId>,
    connectors: HashMap<(PathId, PathId), PathId>,
    bus_stops: BusStopIndex,
    stop_lines: StopLines,
}

impl Streets {
    pub fn new(city: Arc<City>, signals: &TrafficSignals) -> Self {
        Self {
            bus_stops: BusStopIndex::new(&city),
            stop_lines: StopLines::new(signals),
            graph: Graph::new(city),
            paths: vec![],
            lanes: HashMap::new(),
            connectors: HashMap::new(),
        }
    }

    pub fn path(&self, id: PathId) -> &CarPath {
        &self.paths[id.index()]
    }

    pub fn path_road(&self, id: PathId) -> &Road {
        self.graph.road(self.path(id).road)
    }

    fn add_path(&mut self, path: CarPath) -> PathId {
        self.paths.push(path);
        PathId(self.paths.len() as u32 - 1)
    }

    /// Полоса направления по номеру от правого края, [`MIDDLE_LANE`] это середина проезжей части.
    pub fn lane(&mut self, arc: ArcId, lane: i32) -> PathId {
        if let Some(&path) = self.lanes.get(&(arc, lane)) {
            return path;
        }
        let path = self.build_lane(arc, lane);
        let id = self.add_path(path);
        self.lanes.insert((arc, lane), id);
        id
    }

    fn build_lane(&mut self, id: ArcId, lane: i32) -> CarPath {
        let StreetArc { edge, road, direction, .. } = *self.graph.arc(id);
        let trims = [self.graph.junction_setback(edge, -1), self.graph.junction_setback(edge, 1)];
        let length = self.graph.edge(edge).length;
        let offset = if lane < 0 { 0.0 } else { lane_offset(self.graph.road(road), direction, f64::from(lane)) };
        let mut line = offset_edge_line(self.graph.road(road), self.graph.edge(edge), [trims[0], length - trims[1]], offset);
        if direction < 0 {
            line.reverse();
        }
        let cluster = self.graph.inner_cluster(id);
        let mut path = CarPath::new(&round_corners(&line), PathOwner { arc: id, road, lane, cluster }, None);
        self.add_road_signals(&mut path, direction, trims);
        if cluster.is_none() {
            self.add_nearby_signals(&mut path);
        }
        let class = self.graph.road(road).class;
        if class != 0 && class < 3 && cluster.is_none() && lane == 0 && path.length > 30.0 {
            self.add_bus_stops(&mut path, direction, trims);
        }
        path
    }

    /// Светофоры, поставленные на саму дорогу.
    fn add_road_signals(&self, path: &mut CarPath, direction: i8, [trim_start, trim_end]: [f64; 2]) {
        let Some(stops) = self.stop_lines.by_road.get(&path.road) else { return };
        let edge = self.graph.edge(self.graph.arc(path.arc).edge);
        let road = self.graph.road(path.road);
        let length_up_to = |point: usize| {
            (edge.first + 1..=point).fold(0.0, |total, i| {
                let (a, b) = (road.point(i - 1), road.point(i));
                total + length2(b[0] - a[0], b[1] - a[1])
            })
        };
        let d = f64::from(direction);
        for stop in stops {
            let is_ours = if direction > 0 { stop.stops_forward } else { stop.stops_backward };
            if !(edge.first..edge.last).contains(&stop.segment) || !is_ours {
                continue;
            }
            let along_edge = length_up_to(stop.segment) + stop.along;
            let (a, b) = (road.point(stop.segment), road.point(stop.segment + 1));
            let length = js::or(length2(b[0] - a[0], b[1] - a[1]), 1.0);
            let (dx, dy) = (((b[0] - a[0]) / length) * d, ((b[1] - a[1]) / length) * d);
            let setback = if direction > 0 { stop.forward_distance } else { stop.backward_distance };
            let x = a[0] + dx * d * stop.along - dx * setback;
            let y = a[1] + dy * d * stop.along - dy * setback;
            let mut at = if direction > 0 {
                along_edge - stop.forward_distance - trim_start
            } else {
                edge.length - along_edge - stop.backward_distance - trim_end
            };
            if at > 0.0 && at < path.length {
                for _ in 0..2 {
                    let sample = path.at(clamp(at, 0.0, path.length));
                    let error = (sample.x - x) * dx + (sample.y - y) * dy;
                    if error.abs() < 6.0 {
                        at -= error;
                    }
                }
            }
            path.stop_lines.push(StopLine { at, phase: stop.phase });
        }
    }

    /// Светофоры соседних дорог, чья стоп-линия пересекает полосу.
    fn add_nearby_signals(&self, path: &mut CarPath) {
        for i in 0..path.samples.len() {
            let sample = path.samples[i];
            for post in self.stop_lines.near(sample.x, sample.y) {
                let [dx, dy] = post.direction;
                let ahead = (post.x - sample.x) * dx + (post.y - sample.y) * dy;
                let is_apart = ahead < 0.0
                    || ahead > 1.35
                    || sample.dx * dx + sample.dy * dy < 0.85
                    || ((sample.x - post.x) * dy - (sample.y - post.y) * dx).abs() > post.side
                    || (sample.height - post.height).abs() > 2.0;
                if is_apart {
                    continue;
                }
                let at = path.sample_distance(i) + ahead;
                if !path.stop_lines.iter().any(|known| (known.at - at).abs() < 3.0) {
                    path.stop_lines.push(StopLine { at, phase: post.phase });
                }
            }
        }
    }

    fn add_bus_stops(&self, path: &mut CarPath, direction: i8, [trim_start, trim_end]: [f64; 2]) {
        let edge = self.graph.edge(self.graph.arc(path.arc).edge);
        for along in self.bus_stops.along(self.graph.road(path.road), edge, direction) {
            let at = if direction > 0 { along - trim_start } else { edge.length - along - trim_end };
            if at > 16.0 && at < path.length - 3.0 {
                path.bus_stops.push(at);
            }
        }
    }

    pub(super) fn has_connector(&self, from: PathId, to: PathId) -> bool {
        self.connectors.contains_key(&(from, to))
    }

    /// Поворот через перекрёсток с полосы на полосу.
    pub fn connect(&mut self, from: PathId, to: PathId) -> PathId {
        if let Some(&connector) = self.connectors.get(&(from, to)) {
            return connector;
        }
        let (start, end) = (self.path(from).end(), self.path(to).at(0.0));
        let cross = start.dx * end.dy - start.dy * end.dx;
        let dot = start.dx * end.dx + start.dy * end.dy;
        let (line, turn_radius) = fit_turn_line(start, end, cross, dot);
        let cluster = self.graph.junction_cluster(self.graph.arc(self.path(from).arc).to);
        let &CarPath { arc, road, lane, .. } = self.path(to);
        let connector = Connector { from, turn: atan2(cross, dot), turn_radius };
        let id = self.add_path(CarPath::new(&line, PathOwner { arc, road, lane, cluster }, Some(connector)));
        self.connectors.insert((from, to), id);
        id
    }

    pub(super) fn carry_stop_line(&mut self, connector: PathId, line: StopLine) {
        self.paths[connector.index()].stop_lines.push(line);
    }
}
