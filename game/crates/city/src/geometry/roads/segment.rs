use shared::city::BridgeCeiling;
use shared::geometry::Rgb;
use shared::js::or;
use shared::math::length2;

use super::crossings::{NearbySegment, nearby_segments};
use super::deck::{Deck, Node};
use crate::tiles::{CityPlan, TileMeshBuilder, tile_origin};

/// Чем закрашена вершина и куда смотрит.
#[derive(Clone, Copy, Debug)]
pub(super) struct Paint {
    pub material: i16,
    pub normal: [f64; 3],
    pub color: Rgb,
}

/// Что на краю дороги.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Cover {
    Open,
    /// Тротуар соседней дороги.
    Pavement,
    /// Проезжая часть соседней дороги.
    Road,
}

/// Отрезок дороги между двумя узлами.
pub(super) struct Segment<'a> {
    pub deck: &'a Deck<'a>,
    pub from: Node,
    pub to: Node,
    pub length: f64,
    pub direction: [f64; 2],
    pub up: [f64; 3],
    pub nearby: Vec<NearbySegment<'a>>,
    pub origin: [f64; 2],
    steps: usize,
    ceiling: Option<&'a BridgeCeiling>,
}

impl<'a> Segment<'a> {
    pub fn new(plan: &'a CityPlan, tile: usize, deck: &'a Deck<'a>, [from, to]: [Node; 2], ceiling: Option<&'a BridgeCeiling>) -> Self {
        let length = or(to.along - from.along, 1.0);
        let direction = [(to.x - from.x) / length, (to.y - from.y) / length];
        let slope = (to.z - from.z) / length;
        let slope_length = length2(1.0, slope);
        let reach = deck.outer_half + 24.0;
        let nearby = if deck.road.is_bridge || deck.road.nevsky_half == 0 {
            let low = [from.x.min(to.x) - reach, from.y.min(to.y) - reach];
            let high = [from.x.max(to.x) + reach, from.y.max(to.y) + reach];
            nearby_segments(plan, tile, deck.road, low, high)
        } else {
            vec![]
        };
        Self {
            deck,
            from,
            to,
            length,
            direction,
            up: [(-direction[0] * slope) / slope_length, 1.0 / slope_length, (direction[1] * slope) / slope_length],
            steps: if nearby.is_empty() { 1 } else { (length / 1.5).ceil().clamp(1.0, 60.0) as usize },
            nearby,
            origin: tile_origin(tile),
            ceiling,
        }
    }

    /// Вершина сбоку от оси. Высота опускается вместе с мостом там, где он прижат к берегу.
    pub fn vertex(&self, mesh: &mut TileMeshBuilder, node: Node, offset: f64, height: f64, paint: Paint, uv: [f64; 2]) -> u32 {
        let (x, y) = (node.x + node.normal[0] * offset, node.y + node.normal[1] * offset);
        let height = self.ceiling.map_or(height, |ceiling| height + ceiling.limit(x, y, node.z) - node.z);
        mesh.add_vertex([x - self.origin[0], height, -(y - self.origin[1])], paint.material, paint.normal, paint.color, uv)
    }

    pub fn at(&self, t: f64) -> Node {
        Node::between(self.from, self.to, t)
    }

    /// Полоса вдоль отрезка от одного отступа до другого.
    pub fn add_strip(&self, mesh: &mut TileMeshBuilder, ends: [Node; 2], [from, to]: [f64; 2], lift: f64, material: i16, color: Rgb) {
        let is_lowered = self.ceiling.is_some_and(|ceiling| {
            to - from > 4.0
                && [0.0, 0.25, 0.5, 0.75, 1.0].into_iter().any(|share| {
                    let offset = from + (to - from) * share;
                    ends.iter().any(|node| {
                        let (x, y) = (node.x + node.normal[0] * offset, node.y + node.normal[1] * offset);
                        node.z - ceiling.limit(x, y, node.z) > 0.01
                    })
                })
        });
        let paint = Paint { material, normal: self.up, color };
        let mut add = |from: f64, to: f64| {
            let corners = [(ends[0], from), (ends[1], from), (ends[1], to), (ends[0], to)];
            let [a, b, c, d] = corners.map(|(node, offset)| self.vertex(mesh, node, offset, node.z + lift, paint, [node.along, offset]));
            mesh.add_quad(a, b, c, d);
        };
        if is_lowered {
            let pieces = ((to - from) / 1.8).ceil();
            for k in 0..pieces as usize {
                add(from + ((to - from) * k as f64) / pieces, from + ((to - from) * (k + 1) as f64) / pieces);
            }
        } else {
            add(from, to);
        }
    }

    /// Делит отрезок на куски с одним и тем же ответом.
    pub fn runs(&self, cover_at: impl Fn(Node) -> Cover) -> Vec<(Node, Node, Cover)> {
        let steps = self.steps as f64;
        let covers: Vec<Cover> = (0..self.steps).map(|k| cover_at(self.at((k as f64 + 0.5) / steps))).collect();
        let mut start = 0;
        let mut run = |chunk: &[Cover]| {
            let end = start + chunk.len();
            let ends = (self.at(start as f64 / steps), self.at(end as f64 / steps), chunk[0]);
            start = end;
            ends
        };
        covers.chunk_by(|a, b| a == b).map(&mut run).collect()
    }
}
