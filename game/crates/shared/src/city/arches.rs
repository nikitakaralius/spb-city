//! Арки домов: правка углов и граней, поиск арки по месту.

use std::collections::HashMap;

use super::buildings::{Arch, ArchSpot, Buildings, Passage};
use crate::js;
use crate::math::length2;

/// Контур дома с номером его первого ребра среди всех рёбер дома.
struct RingEdges {
    ring: usize,
    start: usize,
    size: usize,
    first_edge: usize,
}

fn ring_edges(buildings: &Buildings, building: usize) -> Vec<RingEdges> {
    let mut first_edge = 0;
    let describe = |ring| {
        let points = buildings.points_of_ring(ring);
        let edges = RingEdges { ring, start: points.start, size: points.len(), first_edge };
        first_edge += points.len();
        edges
    };
    buildings.rings_of(building).map(describe).collect()
}

/// Что делать с двумя арками, сошедшимися на углу дома.
enum Merge {
    KeepFirst,
    KeepNext,
    Ignore,
}

/// Две арки по разные стороны угла это один проезд: остаётся одна, а угол сдвигается с её пути.
fn merge_pair(buildings: &mut Buildings, edges: &RingEdges, first: &mut Arch, next: &mut Arch) -> Merge {
    let start = edges.start + first.edge - edges.first_edge;
    let corner = edges.start + next.edge - edges.first_edge;
    let end = edges.start + (next.edge - edges.first_edge + 1) % edges.size;
    let [a, b, c] = [start, corner, end].map(|index| buildings.point(index));
    let first_length = length2(b[0] - a[0], b[1] - a[1]);
    let second_length = length2(c[0] - b[0], c[1] - b[1]);
    if first_length - first.offset > 2.6 || next.offset > 2.6 || end == start {
        return Merge::Ignore;
    }
    let chord = length2(c[0] - a[0], c[1] - a[1]);
    let (ux, uy) = ((c[0] - a[0]) / chord, (c[1] - a[1]) / chord);
    let along = (b[0] - a[0]) * ux + (b[1] - a[1]) * uy;
    let across = ((b[0] - a[0]) * uy - (b[1] - a[1]) * ux).abs();
    let is_narrow = first.is_narrow && next.is_narrow && chord < 5.0;
    let half_span = if is_narrow { 1.5 } else { 2.1 };
    if across < 0.6 && along > 0.0 && along < chord && chord > 2.0 * half_span + 0.4 {
        let position = js::min(chord - half_span - 0.2, js::max(half_span + 0.2, along));
        let moved = if position + half_span < chord - 0.6 { position + half_span } else { position - half_span };
        buildings.point_x[corner] = (a[0] + ux * moved) as f32;
        buildings.point_y[corner] = (a[1] + uy * moved) as f32;
        if moved > position {
            first.offset = position;
            first.is_narrow = is_narrow;
            Merge::KeepFirst
        } else {
            next.offset = position - moved;
            next.is_narrow = is_narrow;
            Merge::KeepNext
        }
    } else if first_length > second_length {
        Merge::KeepFirst
    } else {
        Merge::KeepNext
    }
}

/// Объединяет арки на соседних гранях угла дома.
pub(super) fn merge_corner_arches(buildings: &mut Buildings) {
    let mut all = std::mem::take(&mut buildings.arches);
    for (&building, arches) in &mut all {
        let mut slots: Vec<Option<Arch>> = arches.drain(..).map(Some).collect();
        for edges in ring_edges(buildings, building) {
            for i in 0..slots.len() {
                let Some(mut first) = slots[i].clone() else { continue };
                if !(edges.first_edge..edges.first_edge + edges.size).contains(&first.edge) {
                    continue;
                }
                let next_edge = edges.first_edge + (first.edge - edges.first_edge + 1) % edges.size;
                let next_slot = (0..slots.len()).find(|&slot| slot != i && slots[slot].as_ref().is_some_and(|arch| arch.edge == next_edge));
                let Some(next_slot) = next_slot else { continue };
                let Some(mut next) = slots[next_slot].clone() else { continue };
                match merge_pair(buildings, &edges, &mut first, &mut next) {
                    Merge::KeepFirst => (slots[i], slots[next_slot]) = (Some(first), None),
                    Merge::KeepNext => (slots[i], slots[next_slot]) = (None, Some(next)),
                    Merge::Ignore => {}
                }
            }
        }
        arches.extend(slots.into_iter().flatten());
    }
    buildings.arches = all;
}

struct ExtraPoint {
    after: usize,
    at: [f64; 2],
    ring: usize,
}

/// Добавляет вершины между арками на одной грани: на ребре остаётся по одной арке.
pub(super) fn split_edges_between_arches(buildings: &mut Buildings) {
    let mut extra: Vec<ExtraPoint> = Vec::new();
    let mut all = std::mem::take(&mut buildings.arches);
    for (&building, arches) in &mut all {
        let mut added_edges = 0;
        let mut remapped = Vec::with_capacity(arches.len());
        for edges in ring_edges(buildings, building) {
            for i in 0..edges.size {
                let mut on_edge: Vec<&Arch> = arches.iter().filter(|arch| arch.edge == edges.first_edge + i).collect();
                on_edge.sort_by(|a, b| a.offset.total_cmp(&b.offset));
                let [x, y] = buildings.point(edges.start + i);
                let [next_x, next_y] = buildings.point(edges.start + (i + 1) % edges.size);
                let (dx, dy) = (next_x - x, next_y - y);
                let length = js::or(length2(dx, dy), 1.0);
                let mut cut = 0.0;
                for (k, arch) in on_edge.iter().enumerate() {
                    let edge = edges.first_edge + i + added_edges;
                    remapped.push(Arch { edge, offset: arch.offset - cut, is_narrow: arch.is_narrow });
                    if let Some(following) = on_edge.get(k + 1) {
                        cut = (arch.offset + following.offset) / 2.0;
                        added_edges += 1;
                        extra.push(ExtraPoint {
                            after: edges.start + i,
                            at: [x + (dx * cut) / length, y + (dy * cut) / length],
                            ring: edges.ring,
                        });
                    }
                }
            }
        }
        *arches = remapped;
    }
    buildings.arches = all;
    extra.sort_by_key(|point| point.after);
    insert_points(buildings, &extra);
}

fn insert_points(buildings: &mut Buildings, extra: &[ExtraPoint]) {
    let grow = |old: &[f32], axis: usize| {
        let mut grown = Vec::with_capacity(old.len() + extra.len());
        let mut copied = 0;
        for point in extra {
            grown.extend_from_slice(&old[copied..=point.after]);
            grown.push(point.at[axis] as f32);
            copied = point.after + 1;
        }
        grown.extend_from_slice(&old[copied..]);
        grown
    };
    buildings.point_x = grow(&buildings.point_x, 0);
    buildings.point_y = grow(&buildings.point_y, 1);
    let mut added = vec![0; buildings.ring.len() + 1];
    for point in extra {
        added[point.ring + 1] += 1;
    }
    let mut shift = 0;
    for (start, added) in buildings.ring.iter_mut().zip(added) {
        shift += added;
        *start += shift;
    }
}

const CELL: f64 = 4.0;

/// Все арки города по клеткам 4 на 4 метра.
#[derive(Clone, Debug, Default)]
pub struct ArchIndex {
    cells: HashMap<[i32; 2], Vec<ArchSpot>>,
}

impl ArchIndex {
    pub(super) fn tighten(&mut self) {
        self.cells.values_mut().for_each(Vec::shrink_to_fit);
    }

    fn cell(x: f64, y: f64) -> [i32; 2] {
        [x, y].map(|v| (v / CELL).floor() as i32)
    }

    pub(super) fn new(buildings: &Buildings) -> Self {
        let mut index = Self::default();
        for (&building, arches) in &buildings.arches {
            for edges in ring_edges(buildings, building) {
                for arch in arches {
                    if !(edges.first_edge..edges.first_edge + edges.size).contains(&arch.edge) {
                        continue;
                    }
                    let edge = arch.edge - edges.first_edge;
                    let [x, y] = buildings.point(edges.start + edge);
                    let [next_x, next_y] = buildings.point(edges.start + (edge + 1) % edges.size);
                    let length = js::or(length2(next_x - x, next_y - y), 1.0);
                    let wall = [(next_x - x) / length, (next_y - y) / length];
                    let at = [x + wall[0] * arch.offset, y + wall[1] * arch.offset];
                    index.cells.entry(Self::cell(at[0], at[1])).or_default().push(ArchSpot { building, wall, at });
                }
            }
        }
        index
    }

    /// Арка рядом с точкой, охотнее та, что смотрит поперёк направления.
    pub fn at(&self, x: f64, y: f64, direction: [f64; 2]) -> Option<ArchSpot> {
        let mut best = None;
        let mut best_score = 3.8;
        for k in 0..9 {
            let (step_x, step_y) = (f64::from(k % 3 - 1), f64::from(k / 3 - 1));
            for spot in self.cells.get(&Self::cell(x + step_x * CELL, y + step_y * CELL)).into_iter().flatten() {
                let (dx, dy) = (spot.at[0] - x, spot.at[1] - y);
                let cross = (spot.wall[0] * direction[1] - spot.wall[1] * direction[0]).abs();
                let score = length2(dx, dy) + if cross < 0.3 { 1.6 } else { 0.0 };
                if score < best_score && (cross < 0.3 || (dx * direction[0] + dy * direction[1]).abs() < 2.2) {
                    best_score = score;
                    best = Some(*spot);
                }
            }
        }
        best
    }
}

/// Привязывает концы проездов к аркам.
pub(super) fn attach_passages(index: &ArchIndex, passages: &mut [Passage]) {
    for passage in passages {
        let points = &mut passage.path;
        let size = points.len();
        passage.arches = [[0, 2], [size - 2, size - 4]].map(|[end, inner]| {
            let (dx, dy) = (points[end] - points[inner], points[end + 1] - points[inner + 1]);
            let length = js::or(length2(dx, dy), 1.0);
            index.at(points[end], points[end + 1], [dx / length, dy / length])
        });
        for (arch, [end, inner]) in passage.arches.iter().zip([[0, 2], [size - 2, size - 4]]) {
            let Some(arch) = arch else { continue };
            let (dx, dy) = (points[end] - points[inner], points[end + 1] - points[inner + 1]);
            if (arch.wall[0] * dy - arch.wall[1] * dx).abs() > 0.3 * length2(dx, dy) {
                points[end] = arch.at[0];
                points[end + 1] = arch.at[1];
            }
        }
    }
}
