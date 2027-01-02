//! Выбор дороги: куда машина поедет дальше и по какой полосе.

use std::collections::HashMap;
use std::f64::consts::PI;

use shared::city::Road;
use shared::js::{atan2, clamp, max, min};
use shared::random::Random;

use super::car::{Navigation, NextArc, TrafficCar};
use crate::traffic::motorcade::ConvoyGuide;
use crate::traffic::streets::{ArcId, PathId, PathPoint, StopLine, StreetArc, Streets};

/// Всё, что нужно для выбора дороги.
pub(in crate::traffic) struct RouteContext<'a> {
    pub streets: &'a mut Streets,
    /// Сколько машин на каждом направлении.
    pub arc_load: &'a HashMap<ArcId, f64>,
    pub is_road_shut: &'a dyn Fn(&Road) -> bool,
    pub guide: &'a mut ConvoyGuide,
    pub random: &'a mut dyn Random,
}

impl RouteContext<'_> {
    /// Машин уже больше половины того, что направление вмещает.
    fn is_crowded(&self, id: ArcId) -> bool {
        let arc = self.streets.graph.arc(id);
        (self.arc_load.get(&id).copied().unwrap_or(0.0) * 9.0) / (arc.length * f64::from(arc.lane_count) + 12.0) > 0.5
    }

    fn is_open(&self, arc: ArcId) -> bool {
        !(self.is_road_shut)(self.streets.graph.arc_road(arc))
    }

    /// Направления, куда можно свернуть в конце `from`, без разворота.
    fn ways_from(&mut self, from: ArcId) -> Vec<ArcId> {
        let StreetArc { edge, to, .. } = *self.streets.graph.arc(from);
        let out = self.streets.graph.out_arcs(to);
        let graph = &self.streets.graph;
        let fits = |way: &ArcId| graph.arc(*way).edge != edge && self.is_open(*way) && graph.is_turn_allowed(from, *way);
        out.iter().copied().filter(fits).collect()
    }
}

/// Угол от направления `point` до начала следующей дороги: косинус и синус.
fn turn_to(point: PathPoint, heading: [f64; 2]) -> (f64, f64) {
    (point.dx * heading[0] + point.dy * heading[1], point.dx * heading[1] - point.dy * heading[0])
}

/// Насколько поворот привлекателен: прямо и по той же улице охотнее, из неудобной полосы и в тупик почти никогда.
fn turn_weight(context: &mut RouteContext<'_>, car: &TrafficCar, path: PathId, option: ArcId, turn: f64) -> f64 {
    const CLASS_WEIGHT: [f64; 5] = [1.7, 1.5, 1.0, 0.3, 0.6];
    let is_dead_end = context.streets.graph.is_dead_end(option);
    let streets = &*context.streets;
    let (lane, arc) = (streets.path(path).lane, streets.path(path).arc);
    let (road, next_road) = (streets.graph.arc_road(arc), streets.graph.arc_road(option));
    let mut weight = CLASS_WEIGHT[usize::from(next_road.class)];
    if turn.abs() < 0.5 {
        weight *= 3.2;
    }
    if road.name_index != 0 && road.name_index == next_road.name_index {
        weight *= 1.6;
    }
    if is_dead_end {
        weight *= 0.0005;
    }
    if turn < -0.5 && lane > 0 {
        weight *= 0.02;
    }
    if turn > 0.5 && lane < streets.graph.arc(arc).lane_count as i32 - 1 {
        weight *= 0.02;
    }
    if car.is_bus && (next_road.class > 2 || next_road.width < 8.0) {
        weight *= 0.01;
    }
    if context.is_crowded(option) {
        weight *= 0.05;
    }
    weight
}

/// Выбирает случайную дорогу с учётом привлекательности поворотов.
fn wander(context: &mut RouteContext<'_>, car: &TrafficCar, path: PathId) -> Option<NextArc> {
    let (arc, lane) = (context.streets.path(path).arc, context.streets.path(path).lane);
    let options = context.ways_from(arc);
    let end = context.streets.path(path).end();
    let mut total = 0.0;
    let mut fallback = None;
    let mut weighted: Vec<(f64, NextArc)> = vec![];
    for &option in &options {
        let (turn_cos, turn_sin) = turn_to(end, context.streets.graph.heading_at_start(option));
        let next = NextArc { arc: option, turn: atan2(turn_sin, turn_cos) };
        if turn_cos < -0.86 {
            continue;
        }
        let graph = &context.streets.graph;
        let enters_yard = graph.arc_road(option).class == 4 && graph.arc_road(arc).class != 4;
        if enters_yard && context.random.unit() < 0.5 && options.len() > 1 {
            fallback = Some(next);
            continue;
        }
        total += turn_weight(context, car, path, option, next.turn) * context.streets.graph.turn_preference(arc, lane, next.turn);
        weighted.push((total, next));
    }
    if weighted.is_empty() {
        return fallback.or_else(|| turn_back(context, arc));
    }
    let roll = context.random.unit() * total;
    Some(weighted.iter().find(|(sum, _)| *sum >= roll).unwrap_or(&weighted[0]).1)
}

/// Разворот в конце улицы, если он помещается и разрешён.
fn turn_back(context: &mut RouteContext<'_>, arc: ArcId) -> Option<NextArc> {
    let graph = &mut context.streets.graph;
    let StreetArc { edge, direction, length, .. } = *graph.arc(arc);
    let road = graph.arc_road(arc);
    if road.is_one_way || length < 14.0 || road.width < 9.0 {
        return None;
    }
    let back = graph.arc_of(edge, -direction);
    graph.is_turn_allowed(arc, back).then_some(NextArc { arc: back, turn: PI })
}

/// Полоса на следующей дороге: поворот направо в крайнюю правую, налево в левую, прямо в ближайшую.
fn choose_lane(streets: &mut Streets, car: &TrafficCar, path: PathId, next: NextArc) -> i32 {
    if car.is_in_motorcade() {
        return -1;
    }
    let next_count = streets.graph.arc(next.arc).lane_count as i32;
    if car.is_bus || next_count < 2 || next.turn > 2.6 || next.turn < -0.5 {
        return 0;
    }
    if next.turn > 0.5 {
        return next_count - 1;
    }
    let end = streets.path(path).end();
    let (mut best_offset, mut best_lane) = (99.0, 0);
    for lane in 0..next_count {
        let id = streets.lane(next.arc, lane);
        let start = streets.path(id).at(0.0);
        let offset = ((start.x - end.x) * end.dy - (start.y - end.y) * end.dx).abs();
        if offset < best_offset {
            (best_offset, best_lane) = (offset, lane);
        }
    }
    let arc = streets.path(path).arc;
    let &StreetArc { to, lane_count, .. } = streets.graph.arc(arc);
    if streets.graph.junction_cluster(to).is_none() {
        return best_lane;
    }
    let (count, current) = (f64::from(lane_count), max(0.0, f64::from(streets.path(path).lane)));
    let next_count = f64::from(next_count);
    let lane = if count > next_count {
        ((current + 0.5) * next_count) / count
    } else {
        clamp(f64::from(best_lane), current, next_count - count + current)
    };
    lane as i32
}

/// На составном перекрёстке выбирает следующий короткий участок внутри него.
fn choose_inner_arc(context: &mut RouteContext<'_>, car: &TrafficCar, path: PathId, inner: ArcId, options: &[ArcId]) -> Option<ArcId> {
    let heading = context.streets.graph.heading_at_finish(inner);
    let end = context.streets.path(path).end();
    let (lane, arc) = (context.streets.path(path).lane, context.streets.path(path).arc);
    let last_lane = context.streets.graph.arc(arc).lane_count as i32 - 1;
    let mut total = 0.0;
    let mut weighted = vec![];
    for &option in options {
        let option_heading = context.streets.graph.heading_at_start(option);
        let alignment = heading[0] * option_heading[0] + heading[1] * option_heading[1];
        let (turn_cos, turn_sin) = turn_to(end, option_heading);
        let turn = atan2(turn_sin, turn_cos);
        let is_wrong_lane = (turn > 0.6 && lane < last_lane) || (turn < -0.6 && lane > 0);
        let class = context.streets.graph.arc_road(option).class;
        let straightness = if alignment > 0.8 {
            4.0
        } else if alignment > -0.5 {
            1.0
        } else {
            0.03
        };
        let penalty = |applies: bool, factor: f64| if applies { factor } else { 1.0 };
        total += straightness
            * penalty(turn_cos < -0.7, 0.002)
            * penalty(context.streets.graph.is_dead_end(option), 0.0005)
            * penalty(is_wrong_lane, 0.04)
            * penalty(class == 4, 0.4)
            * penalty(car.is_bus && class > 2, 0.02)
            * penalty(context.is_crowded(option), 0.1);
        weighted.push((total, option));
    }
    let roll = context.random.unit() * total;
    weighted.iter().find(|(sum, _)| *sum >= roll).map(|(_, option)| *option)
}

/// Проходит составной перекрёсток насквозь: первая дорога за ним и первая стоп-линия, встреченная внутри.
fn cross_inner_arcs(context: &mut RouteContext<'_>, car: &TrafficCar, path: PathId, first: ArcId) -> (ArcId, Option<StopLine>) {
    let arc = context.streets.path(path).arc;
    let StreetArc { edge, direction, to, .. } = *context.streets.graph.arc(arc);
    let cluster = context.streets.graph.junction_cluster(to);
    let (mut next, mut carried) = (first, None);
    if cluster.is_none() || !matches!(car.navigation, Navigation::Wander) {
        return (next, carried);
    }
    let mut skipped = 0.0;
    while context.streets.graph.inner_cluster(next) == cluster && skipped < 40.0 {
        let options = context.ways_from(next);
        if options.is_empty() {
            break;
        }
        let Some(following) = choose_inner_arc(context, car, path, next, &options) else { break };
        let lane = context.streets.lane(next, 0);
        let inner = context.streets.graph.arc(next).clone();
        let base = context.streets.graph.junction_setback(edge, direction)
            + skipped
            + context.streets.graph.junction_setback(inner.edge, -inner.direction);
        let line = context.streets.path(lane).stop_lines.first();
        carried = carried.or(line.map(|line| StopLine { at: base + line.at, phase: line.phase }));
        skipped += inner.length;
        next = following;
    }
    (next, carried)
}

fn choose_next(context: &mut RouteContext<'_>, car: &TrafficCar, path: PathId) -> Option<NextArc> {
    let arc = context.streets.path(path).arc;
    match &car.navigation {
        Navigation::Wander => wander(context, car, path),
        Navigation::Fixed(turns) => turns.iter().find(|(from, _)| *from == arc).map(|(_, next)| *next),
        Navigation::Convoy => {
            let next = context.guide.next_arc(context.streets, arc, context.is_road_shut);
            next.map(|arc| NextArc { arc, turn: 0.0 })
        }
    }
}

/// Достраивает маршрут, пока впереди меньше `horizon` метров.
pub(super) fn extend_route(context: &mut RouteContext<'_>, car: &mut TrafficCar, horizon: f64) {
    let mut remaining = car.route.iter().fold(-car.route_distance, |sum, &path| sum + context.streets.path(path).length);
    let is_wandering = matches!(car.navigation, Navigation::Wander);
    for _ in 0..14 {
        let last = car.route[car.route.len() - 1];
        let is_enough = remaining >= horizon && !(is_wandering && context.streets.path(last).length < 25.0);
        if is_enough || car.is_route_final {
            break;
        }
        let Some(mut next) = choose_next(context, car, last) else {
            car.is_route_final = true;
            break;
        };
        let (arc, carried) = cross_inner_arcs(context, car, last, next.arc);
        if arc != next.arc {
            let heading = context.streets.graph.heading_at_start(arc);
            let (turn_cos, turn_sin) = turn_to(context.streets.path(last).end(), heading);
            next = NextArc { arc, turn: atan2(turn_sin, turn_cos) };
        }
        let streets = &mut *context.streets;
        let preferred = choose_lane(streets, car, last, next);
        let lane = streets.graph.rules_lane(arc).allowed_lane(preferred, car.is_bus);
        let lane = streets.lane(arc, lane);
        let is_new = !streets.has_connector(last, lane);
        let connector = streets.connect(last, lane);
        let last_path = streets.path(last);
        let has_line_at_end = last_path.stop_lines.iter().any(|line| last_path.length - line.at < 26.0);
        if let Some(line) = carried.filter(|_| is_new && !has_line_at_end) {
            streets.carry_stop_line(connector, StopLine { at: min(0.0, line.at), phase: line.phase });
        }
        car.route.extend([connector, lane]);
        remaining += streets.path(connector).length + streets.path(lane).length;
    }
}
