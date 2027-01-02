//! Маршрут кортежа: улица возле игрока, подъезд к ней и продолжение.

use std::collections::HashSet;

use shared::js::{cos, max, min, sin};
use shared::math::length2;

use super::road_choice::RoadChoice;
use super::{LINEUP, SPACING};
use crate::traffic::cars::Viewer;
use crate::traffic::streets::{ArcId, EdgeId, MIDDLE_LANE, PathId};

/// Где искать улицу для кортежа и с какого расстояния его пускать.
#[derive(Clone, Copy, Debug)]
pub struct MotorcadeCall {
    /// Едет навстречу взгляду, а не вдоль него.
    pub faces_player: bool,
    pub search_radius: f64,
    pub lead_distance: f64,
}

impl Default for MotorcadeCall {
    fn default() -> Self {
        Self { faces_player: false, search_radius: 170.0, lead_distance: 300.0 }
    }
}

/// Улица игрока, путь кортежа и место первой машины на нём.
pub(super) struct RoutePlan {
    pub arc: ArcId,
    /// Улицы от появления до игрока.
    pub arcs: Vec<ArcId>,
    pub route: Vec<PathId>,
    pub lead_at: f64,
}

impl RoadChoice<'_> {
    fn edge_near(&mut self, viewer: &Viewer, roads: &[usize], call: &MotorcadeCall) -> Option<EdgeId> {
        let mut best_score = if call.faces_player { 170.0 } else { 110.0 };
        let mut best = None;
        let city = self.streets.graph.city.clone();
        for &road_index in roads {
            let road = &city.roads[road_index];
            if !self.is_major(road, 9.0) || road.directions(1).next().is_none() {
                continue;
            }
            for edge in self.streets.graph.road_edges(road_index) {
                let length = self.streets.graph.edge(edge).length;
                let mut at = 0.0;
                while at <= length {
                    let arc = self.streets.graph.arc_of(edge, if road.permits(1) { 1 } else { -1 });
                    let lane = self.streets.lane(arc, MIDDLE_LANE);
                    let path = self.streets.path(lane);
                    let point = path.at(min(at, path.length));
                    let distance = length2(point.x - viewer.x, point.y - viewer.y);
                    let score = distance - self.rank(road) * 22.0;
                    if distance < call.search_radius && score < best_score && length > 25.0 && !self.is_along_tram_track(arc) {
                        (best_score, best) = (score, Some(edge));
                    }
                    at += 20.0;
                }
            }
        }
        best
    }

    /// Улицы от места появления до улицы игрока, `None`: подъезд или продолжение коротки.
    fn collect_approach(&mut self, arc: ArcId, lead_distance: f64) -> Option<Vec<ArcId>> {
        let mut length = self.streets.graph.arc(arc).length / 2.0;
        let mut arcs = vec![arc];
        while length < lead_distance + SPACING * LINEUP.len() as f64 && arcs.len() < 40 {
            let Some(previous) = self.best_previous(arcs[0]).filter(|previous| !arcs.contains(previous)) else { break };
            arcs.insert(0, previous);
            length += self.streets.graph.arc(previous).length;
        }
        let is_short = length < 150.0 || self.reachable_length(arc, 400.0, 40, &mut HashSet::new()) < 120.0;
        (!is_short).then_some(arcs)
    }

    fn connect_arcs(&mut self, arcs: &[ArcId]) -> Vec<PathId> {
        let mut route = vec![self.streets.lane(arcs[0], MIDDLE_LANE)];
        for &arc in &arcs[1..] {
            let lane = self.streets.lane(arc, MIDDLE_LANE);
            let connector = self.streets.connect(route[route.len() - 1], lane);
            route.extend([connector, lane]);
        }
        route
    }

    fn plan_along(&mut self, arc: ArcId, lead_distance: f64) -> Option<RoutePlan> {
        let arcs = self.collect_approach(arc, lead_distance)?;
        let route = self.connect_arcs(&arcs);
        let center = self.streets.lane(arc, MIDDLE_LANE);
        let length = |path: &PathId| self.streets.path(*path).length;
        let to_center = route.iter().take_while(|path| **path != center).fold(0.0, |sum, path| sum + length(path));
        let lead_at = max(SPACING * LINEUP.len() as f64 + 4.0, to_center + length(&center) / 2.0 - lead_distance);
        let total = route.iter().fold(0.0, |sum, path| sum + length(path));
        (total >= lead_at + 4.0).then_some(RoutePlan { arc, arcs, route, lead_at })
    }

    pub fn plan_route(&mut self, viewer: &Viewer, roads: &[usize], call: &MotorcadeCall) -> Option<RoutePlan> {
        let edge = self.edge_near(viewer, roads, call)?;
        let heading = self.streets.graph.heading_at_end(edge, 1);
        let along_view = if heading[0] * sin(viewer.yaw) + heading[1] * cos(viewer.yaw) > 0.0 { 1 } else { -1 };
        let preferred = if call.faces_player { -along_view } else { along_view };
        let road = self.streets.graph.edge(edge).road;
        let directions: Vec<i8> = self.streets.graph.road(road).directions(preferred).collect();
        directions.into_iter().find_map(|direction| {
            let arc = self.streets.graph.arc_of(edge, direction);
            self.plan_along(arc, call.lead_distance)
        })
    }
}
