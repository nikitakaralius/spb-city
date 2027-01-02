//! По каким улицам едет кортеж: широкие, прямо, без трамвайных путей, с запасом дороги впереди.

use std::collections::{HashMap, HashSet};

use shared::city::{City, Road};
use shared::js::{max, min};

use crate::traffic::streets::{ArcId, MIDDLE_LANE, StreetArc, Streets};
use crate::traffic::trams::TramRails;

/// Общий для всех машин кортежа маршрут, чтобы он не разъехался.
pub(in crate::traffic) struct ConvoyGuide {
    rails: TramRails,
    /// Идут ли по направлению трамвайные пути.
    on_track: HashMap<ArcId, bool>,
    /// Улицы от места появления до игрока.
    pub(super) arcs: Vec<ArcId>,
    pub(super) chosen: HashMap<ArcId, Option<ArcId>>,
}

impl ConvoyGuide {
    pub fn new(city: &City) -> Self {
        Self { rails: TramRails::new(city), on_track: HashMap::new(), arcs: vec![], chosen: HashMap::new() }
    }

    pub(super) fn is_on_rails(&self, x: f64, y: f64) -> bool {
        self.rails.is_on_rails(x, y)
    }

    /// Куда ехать дальше с направления `arc`.
    pub fn next_arc(&mut self, streets: &mut Streets, arc: ArcId, is_road_shut: &dyn Fn(&Road) -> bool) -> Option<ArcId> {
        if let Some(next) = self.chosen.get(&arc) {
            return *next;
        }
        let planned = self.arcs.iter().position(|known| *known == arc).and_then(|index| self.arcs.get(index + 1)).copied();
        let next = planned.or_else(|| RoadChoice { streets, guide: self, is_road_shut }.best_following(arc));
        self.chosen.insert(arc, next);
        next
    }
}

pub(super) struct RoadChoice<'a> {
    pub streets: &'a mut Streets,
    pub guide: &'a mut ConvoyGuide,
    pub is_road_shut: &'a dyn Fn(&Road) -> bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Incoming,
    Outgoing,
}

impl RoadChoice<'_> {
    pub fn is_major(&self, road: &Road, min_width: f64) -> bool {
        (1..3).contains(&road.class) && road.width >= min_width && road.point_count() >= 2 && !(self.is_road_shut)(road)
    }

    pub fn rank(&self, road: &Road) -> f64 {
        let name = road.name_index.checked_sub(1).map(|index| self.streets.graph.city.names[index].as_str());
        [0.0, 1.5, 0.9][usize::from(road.class)]
            + min(0.8, road.width / 22.0)
            + if name == Some("Невский проспект") { 2.0 } else { 0.0 }
    }

    pub fn is_along_tram_track(&mut self, arc: ArcId) -> bool {
        if let Some(&is_along) = self.guide.on_track.get(&arc) {
            return is_along;
        }
        let lane = self.streets.lane(arc, MIDDLE_LANE);
        let path = self.streets.path(lane);
        let (mut on_track, mut count, mut at) = (0.0, 0.0, 0.0);
        while at < path.length {
            let point = path.at(at);
            count += 1.0;
            if self.guide.is_on_rails(point.x, point.y) {
                on_track += 1.0;
            }
            at += 9.0;
        }
        let is_along = on_track > 1.0 && on_track / count > 0.3;
        self.guide.on_track.insert(arc, is_along);
        is_along
    }

    fn is_unsuitable(&mut self, arc: ArcId, is_relaxed: bool) -> bool {
        let road = self.streets.graph.arc_road(arc);
        if is_relaxed {
            (self.is_road_shut)(road) || road.class > 3 || road.width < 5.0
        } else {
            !self.is_major(road, 7.0) || self.is_along_tram_track(arc)
        }
    }

    /// Соседние улицы с оценкой: чем прямее и важнее, тем лучше.
    fn adjacent(&mut self, arc: ArcId, side: Side, is_relaxed: bool) -> Vec<(f64, ArcId)> {
        let StreetArc { edge, from, to, .. } = *self.streets.graph.arc(arc);
        let (others, heading) = match side {
            Side::Incoming => (self.streets.graph.in_arcs(from), self.streets.graph.heading_at_start(arc)),
            Side::Outgoing => (self.streets.graph.out_arcs(to), self.streets.graph.heading_at_finish(arc)),
        };
        let mut scored = vec![];
        for &other in others.iter() {
            let (first, second) = if side == Side::Incoming { (other, arc) } else { (arc, other) };
            if self.streets.graph.arc(other).edge == edge
                || !self.streets.graph.is_turn_allowed(first, second)
                || self.is_unsuitable(other, is_relaxed)
            {
                continue;
            }
            let graph = &self.streets.graph;
            let other_heading = match side {
                Side::Incoming => graph.heading_at_finish(other),
                Side::Outgoing => graph.heading_at_start(other),
            };
            let alignment = heading[0] * other_heading[0] + heading[1] * other_heading[1];
            if alignment >= if is_relaxed { -0.5 } else { 0.1 } {
                let (road, other_road) = (graph.arc_road(arc), graph.arc_road(other));
                let is_same_street = other_road.name_index != 0 && other_road.name_index == road.name_index;
                // у переулков класса 3 в старой игре ранга нет, такая улица никогда не выигрывала
                let rank = if other_road.class < 3 { self.rank(other_road) } else { f64::NAN };
                scored.push((alignment * 3.0 + rank + if is_same_street { 1.2 } else { 0.0 }, other));
            }
        }
        scored
    }

    /// Сколько метров можно проехать дальше, но не больше `need`.
    pub fn reachable_length(&mut self, arc: ArcId, need: f64, depth: u32, visited: &mut HashSet<ArcId>) -> f64 {
        if need <= 0.0 || depth == 0 || !visited.insert(arc) {
            return 0.0;
        }
        let mut longest = 0.0;
        for (_, following) in self.adjacent(arc, Side::Outgoing, false) {
            let length = self.streets.graph.arc(following).length;
            let reach = length + self.reachable_length(following, need - length, depth - 1, visited);
            longest = max(longest, min(need, reach));
            if longest >= need {
                break;
            }
        }
        longest
    }

    pub fn best_previous(&mut self, arc: ArcId) -> Option<ArcId> {
        best_of(self.adjacent(arc, Side::Incoming, false))
    }

    pub fn best_following(&mut self, arc: ArcId) -> Option<ArcId> {
        let mut scored = self.adjacent(arc, Side::Outgoing, false);
        for (score, candidate) in &mut scored {
            *score += self.reachable_length(*candidate, 700.0, 40, &mut HashSet::from([arc])) / 100.0;
        }
        best_of(scored).or_else(|| best_of(self.adjacent(arc, Side::Outgoing, true)))
    }
}

fn best_of(scored: Vec<(f64, ArcId)>) -> Option<ArcId> {
    let mut best = (-9.0, None);
    for (score, arc) in scored {
        if score > best.0 {
            best = (score, Some(arc));
        }
    }
    best.1
}
