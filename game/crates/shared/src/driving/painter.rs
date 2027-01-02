//! Что нарисовать на улицах плитки: разделители, стрелки, переходы, и куда поставить знаки.
//!
//! Место хранится как восток и север в метрах. Направление дороги всегда по порядку её точек.

use std::collections::HashMap;

use super::lines::{RoadRun, StripRole, draw_lines, open_runs};
use super::posts::{PostGroup, PostKind, PostSite};
use super::rules::RoadRules;
use super::signs::{RoadSignFace, road_arrow};
use super::strips::{BridgeDeck, Segment, StripBatch, deck_masks};
use super::track::{LaneLayout, RoadTrack};
use crate::city::Road;
use crate::js::{atan2, hypot, max, min};

/// Что за краска.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MarkKind {
    Dash(StripRole),
    Solid(StripRole),
    /// Кусок стрелки на полосе, выпуклый.
    Arrow,
    /// Переход: сдвиг каждого угла поперёк дороги, есть ли жёлтые полосы, середина.
    Crossing {
        across: [f64; 4],
        is_yellow: bool,
        anchor: [f64; 2],
    },
}

/// Пятно краски: углы как восток, север, высота.
#[derive(Clone, Copy, Debug)]
pub struct Mark<'a> {
    pub points: &'a [[f64; 3]],
    pub road: &'a Road,
    pub kind: MarkKind,
}

/// Поперечник перехода, который надо уместить между бортами.
#[derive(Clone, Copy, Debug)]
pub struct CrossingSpan {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub dx: f64,
    pub dy: f64,
    pub half_length: f64,
    pub half_width: f64,
}

/// Улицы плитки и вопросы к её окружению.
#[derive(Clone, Copy)]
pub struct StreetLayer<'a> {
    pub roads: &'a [&'a Road],
    /// Разрывы разметки у переходов: место и радиус, их считает `controls::crossing_gaps`.
    pub crossings: &'a [[f64; 3]],
    /// Трамвайные пути: восток, север, высота.
    pub tracks: &'a [Vec<[f64; 3]>],
    pub is_junction: &'a dyn Fn(f64, f64) -> bool,
    /// Нельзя ли поставить столб: восток, север, высота.
    pub is_blocked: &'a dyn Fn(f64, f64, f64) -> bool,
    /// Где у перехода борта, `None`: переход во всю ширину дороги.
    pub curb: Option<&'a dyn Fn(CrossingSpan) -> [f64; 2]>,
}

/// Разметка улиц. Помнит мосты, которые рисуют свою разметку сами.
#[derive(Default)]
pub struct RoadPainter {
    decks: HashMap<usize, (f64, Vec<Segment>)>,
}

impl RoadPainter {
    /// Поверх этого моста краска не ляжет. `source`: дорога, у которой берётся высота.
    pub fn prepare_deck(&mut self, deck: BridgeDeck, source: &Road) {
        let masks = deck_masks(deck, source);
        if !masks.is_empty() {
            self.decks.insert(source.index, (deck.half_width, masks));
        }
    }

    /// Рисует разделители и стрелки, отдаёт места для знаков из узлов дорог.
    pub fn paint_tile(&self, layer: &StreetLayer, paint: &mut dyn FnMut(Mark)) -> Vec<PostGroup> {
        let StreetLayer { roads, crossings, tracks, is_junction, is_blocked, .. } = *layer;
        let mut batch = StripBatch::new(tracks, roads, &self.decks);
        let mut posts = vec![];
        let by_index: HashMap<usize, &Road> = roads.iter().map(|&road| (road.index, road)).collect();
        let mut peer_runs = |index: usize| -> Vec<RoadRun> {
            let Some(&peer) = by_index.get(&index) else { return vec![] };
            let lines = peer.rules.as_ref().and_then(|rules| rules.lines.as_ref());
            let is_paired = lines.is_some_and(|lines| lines.inset.is_some() || lines.is_partial_pair);
            if !is_paired || LaneLayout::of(peer).is_none() {
                return vec![];
            }
            open_runs(peer, &RoadTrack::new(peer), is_junction, crossings)
        };
        for &road in roads {
            let Some(rules) = &road.rules else { continue };
            let is_unmarked = rules.lines.as_ref().is_some_and(|lines| lines.is_unmarked);
            let has_turns = [&rules.turn_forward, &rules.turn_backward].into_iter().flatten().any(|turns| !turns.is_empty());
            let has_arrows = !is_unmarked && (has_turns || rules.bus_forward != 0 || rules.bus_backward != 0);
            let layout = LaneLayout::of(road);
            let has_dividers = rules.lines.is_some() && !is_unmarked && layout.is_some();
            let has_signs = rules.nodes.iter().any(|node| node.one_way != 0 || node.no_entry != 0 || !node.restrictions.is_empty());
            if !(has_dividers || has_arrows || has_signs) {
                continue;
            }
            let track = RoadTrack::new(road);
            place_signs(road, rules, &track, is_junction, is_blocked, &mut posts);
            if has_dividers {
                let runs = open_runs(road, &track, is_junction, crossings);
                draw_lines(road, &track, &runs, &mut peer_runs, &mut |stripe| batch.add(stripe, road));
            }
            if let Some(layout) = layout.filter(|_| has_arrows) {
                ArrowPainter { road, track: &track, layout, is_junction, crossings, paint }.paint_all(rules);
            }
        }
        batch.flush(paint);
        posts
    }
}

/// Не мешает ли столбу переход этой дороги.
pub(super) fn is_on_crossing(road: &Road, x: f64, y: f64, margin: f64) -> bool {
    road.controls.crossings.iter().any(|crossing| hypot(&[x - crossing.x, y - crossing.y]) < crossing.span / 2.0 + margin)
}

fn place_signs(
    road: &Road,
    rules: &RoadRules,
    track: &RoadTrack,
    is_junction: &dyn Fn(f64, f64) -> bool,
    is_blocked: &dyn Fn(f64, f64, f64) -> bool,
    posts: &mut Vec<PostGroup>,
) {
    for (node_index, node) in rules.nodes.iter().enumerate() {
        if node.one_way == 0 && node.no_entry == 0 && node.restrictions.is_empty() {
            continue;
        }
        let (mut index, mut nearest) = (None, 1.5);
        for i in 0..road.point_count() {
            let [x, y] = road.point(i);
            let distance = hypot(&[node.x - x, node.y - y]);
            if distance < nearest {
                index = Some(i);
                nearest = distance;
            }
        }
        // кольцевая дорога заканчивается в своём первом узле
        if node_index + 1 == rules.nodes.len() && [node.x, node.y] == road.last_point() {
            index = Some(road.point_count() - 1);
        }
        let Some(index) = index else { continue };
        let start = track.distances[index];
        let mut place = |face: RoadSignFace, direction: i8, is_approach: bool| {
            if direction.abs() != 1 {
                return;
            }
            let d = f64::from(direction);
            let step = if is_approach { -d } else { d };
            let neighbor = |i: usize| if step > 0.0 { Some(i + 1).filter(|&i| i < road.point_count()) } else { i.checked_sub(1) };
            let mut options = vec![];
            let mut next = neighbor(index);
            // знак сдвигается по тротуару за переход, но не дальше соседнего перекрёстка
            let from = max(3.0, node.setback.unwrap_or(0.0));
            let mut inset = from;
            'places: while inset <= min(from + 9.0, 21.0) {
                let along = start + step * inset;
                inset += 1.5;
                let Some(point) = track.sample(road, along, d) else { break };
                while let Some(i) = next.filter(|&i| (along - track.distances[i]) * step >= 0.0) {
                    let [x, y] = road.point(i);
                    if is_junction(x, y) {
                        break 'places;
                    }
                    next = neighbor(i);
                }
                if is_on_crossing(road, point.x, point.y, 0.65) {
                    continue;
                }
                let offset = road.width / 2.0 + 0.76;
                let (east, north) = (point.x + point.dy * offset, point.y - point.dx * offset);
                if !is_blocked(east, north, point.height) {
                    let yaw = atan2(-point.dx, point.dy);
                    options.push(PostSite { kind: PostKind::Sign(face), x: east, y: north, height: point.height, yaw, phase: 0.0 });
                }
            }
            posts.extend(PostGroup::new(options));
        };
        place(RoadSignFace::NoEntry, node.no_entry, false);
        place(RoadSignFace::OneWay, node.one_way, false);
        for turn in &node.restrictions {
            let Some(face) = RoadSignFace::parse(&turn.restriction) else { continue };
            place(face, turn.direction, true);
        }
    }
}

/// Стрелки и буквы автобусных полос.
struct ArrowPainter<'a, 'p> {
    road: &'a Road,
    track: &'a RoadTrack,
    layout: LaneLayout,
    is_junction: &'a dyn Fn(f64, f64) -> bool,
    crossings: &'a [[f64; 3]],
    paint: &'p mut dyn FnMut(Mark),
}

impl ArrowPainter<'_, '_> {
    fn paint_all(&mut self, rules: &RoadRules) {
        let Some(lanes) = rules.lanes else { return };
        for (d, turns, reserved, count) in
            [(1.0, &rules.turn_forward, rules.bus_forward, lanes.forward), (-1.0, &rules.turn_backward, rules.bus_backward, lanes.backward)]
        {
            let turns = turns.as_deref().filter(|turns| !turns.is_empty());
            let end = if d > 0.0 { self.track.length() } else { 0.0 };
            if let Some(turns) = turns
                && f64::from(rules.direction.unwrap_or(0)) * d >= 0.0
            {
                self.paint_row(&turns.split('|').collect::<Vec<_>>(), count, d, end, &[16.0, 22.0, 12.0, 9.0]);
            }
            if reserved != 0 {
                let lanes: Vec<&str> = (0..count).rev().map(|lane| if reserved & 1 << lane != 0 { "psv" } else { "" }).collect();
                let setbacks = if turns.is_some() { [34.0, 42.0, 28.0] } else { [22.0, 16.0, 12.0] };
                self.paint_row(&lanes, count, d, end, &setbacks);
            }
        }
    }

    /// Ставит ряд на первом подходящем расстоянии от перекрёстка. Полосы слева направо глазами водителя.
    fn paint_row(&mut self, lanes: &[&str], count: u32, d: f64, end: f64, setbacks: &[f64]) {
        if lanes.len() != count as usize {
            return;
        }
        let (road, distances) = (self.road, &self.track.distances);
        let is_inner_junction = |&i: &usize| (self.is_junction)(road.point(i)[0], road.point(i)[1]);
        let approach = (1..distances.len() - 1)
            .filter(is_inner_junction)
            .fold(self.track.length(), |approach, i| min(approach, (end - distances[i]).abs()));
        for setback in setbacks {
            if setback + 3.0 <= approach && self.paint_lanes(lanes, end - d * setback, d) {
                return;
            }
        }
    }

    fn paint_lanes(&mut self, lanes: &[&str], distance: f64, d: f64) -> bool {
        let road = self.road;
        let Some(center) = self.track.sample(road, distance, d) else { return false };
        let (x, y, dx, dy) = (center.x, center.y, center.dx, center.dy);
        if self.crossings.iter().any(|&[a, b, _]| hypot(&[a - x, b - y]) < 5.0) {
            return false;
        }
        // на крутом изгибе стрелка легла бы на бортик
        let is_bent = |t: f64| self.track.sample(road, distance + t * d, d).is_some_and(|point| point.dx * dx + point.dy * dy < 0.985);
        if is_bent(-2.5) || is_bent(2.5) {
            return false;
        }
        let lane_width = self.layout.lane_width;
        for (i, lane) in lanes.iter().enumerate() {
            let offset = road.width / 2.0 - (lanes.len() as f64 - i as f64 - 0.5) * lane_width;
            let width = min(1.02, 0.38 * lane_width);
            for shape in lane.split(';').flat_map(|token| road_arrow(token.trim())) {
                let points: Vec<[f64; 3]> = shape
                    .iter()
                    .map(|[u, v]| {
                        let (along, right) = (v * 2.1, offset + width * u);
                        [x + dx * along + dy * right, y + dy * along - dx * right, center.height + center.slope * along]
                    })
                    .collect();
                (self.paint)(Mark { points: &points, road, kind: MarkKind::Arrow });
            }
        }
        true
    }
}
