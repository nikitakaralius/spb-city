use shared::city::{City, Road, is_pier_excluded, is_troitsky_bridge};
use shared::geometry::Rgb;
use shared::js::{or, pow, round};
use shared::landmarks::nevsky_bridge as nevsky;
use shared::math::{clamp01, length2};

use super::crossings::bridge_sidewalk_width;

/// Точка оси дороги.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Node {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    /// Сколько метров от начала дороги.
    pub along: f64,
    pub normal: [f64; 2],
}

impl Node {
    /// Место на отрезке, доля 0..1.
    pub fn between(a: Self, b: Self, t: f64) -> Self {
        let mix = |a: f64, b: f64| a + (b - a) * t;
        Self {
            x: mix(a.x, b.x),
            y: mix(a.y, b.y),
            z: mix(a.z, b.z),
            along: mix(a.along, b.along),
            normal: [mix(a.normal[0], b.normal[0]), mix(a.normal[1], b.normal[1])],
        }
    }
}

/// Узлы дороги и её длина. Короткие мосты через воду разбиты мельче, чтобы арка вышла гладкой.
pub(super) fn road_nodes(city: &City, road: &Road) -> (Vec<Node>, f64) {
    let mut nodes: Vec<Node> = Vec::with_capacity(road.point_count());
    let mut length = 0.0;
    for i in 0..road.point_count() {
        let [x, y] = road.point(i);
        if let Some(before) = nodes.last() {
            length += length2(x - before.x, y - before.y);
        }
        nodes.push(Node { x, y, z: road.height(i), along: length, normal: [0.0, 0.0] });
    }
    let is_short = length > 5.0 && length <= 90.0;
    if road.is_bridge && road.is_over_water && road.class > 0 && is_short && !is_troitsky_bridge(city, road) {
        let mut dense = vec![nodes[0]];
        for pair in nodes.windows(2) {
            let pieces = ((pair[1].along - pair[0].along) / 2.2).ceil().min(12.0);
            dense.extend((1..pieces as usize).map(|k| Node::between(pair[0], pair[1], k as f64 / pieces)));
            if pieces > 0.0 {
                dense.push(pair[1]);
            }
        }
        nodes = dense;
    }
    for i in 0..nodes.len() {
        let (before, after) = (nodes[i.saturating_sub(1)], nodes[(i + 1).min(nodes.len() - 1)]);
        let span = or(length2(after.x - before.x, after.y - before.y), 1.0);
        nodes[i].normal = road.join_at(i).unwrap_or([-(after.y - before.y) / span, (after.x - before.x) / span]);
    }
    (nodes, length)
}

/// Ширина, материалы и толщина полотна.
pub(super) struct Deck<'a> {
    pub road: &'a Road,
    pub road_length: f64,
    pub is_footway: bool,
    pub sidewalk: f64,
    pub half_width: f64,
    /// Половина ширины вместе с тротуаром.
    pub outer_half: f64,
    pub arch_count: f64,
    pub is_stone: bool,
    pub is_central: bool,
    pub is_water_bridge: bool,
    pub is_troitsky: bool,
    pub underside_material: i16,
    pub color: Rgb,
}

impl<'a> Deck<'a> {
    pub fn new(city: &City, road: &'a Road, road_length: f64) -> Self {
        let is_footway = road.class == 6;
        let sidewalk = if is_footway || !road.is_bridge { 0.0 } else { bridge_sidewalk_width(road) };
        let half_width = road.width / 2.0;
        let arch_count = match road.is_over_water {
            true if road_length > 90.0 => round(road_length / 48.0).max(1.0),
            true => 1.0,
            false => round(road_length / 32.0).max(1.0),
        };
        let is_stone = road.class == 0 || (!is_footway && !road.is_over_water && road.is_bridge);
        let [x, y] = road.first_point();
        let is_central = length2(x, y) < 6500.0;
        let is_troitsky = is_troitsky_bridge(city, road);
        let color = if is_troitsky {
            [84.0, 112.0, 98.0]
        } else if is_stone {
            [172.0, 172.0, 168.0]
        } else if is_footway {
            [120.0, 122.0, 120.0]
        } else if road.is_over_water {
            [150.0, 142.0, 136.0]
        } else {
            [158.0, 156.0, 150.0]
        };
        Self {
            road,
            road_length,
            is_footway,
            sidewalk,
            half_width,
            outer_half: half_width + sidewalk,
            arch_count,
            is_stone,
            is_central,
            is_water_bridge: road.is_over_water && !is_stone,
            is_troitsky,
            underside_material: if is_stone || !is_central { 15 } else { 2 },
            color,
        }
    }

    /// Низ балки под узлом.
    pub fn girder_bottom(&self, node: Node) -> f64 {
        let road = self.road;
        if !road.is_bridge {
            return -0.2;
        }
        if road.nevsky_half > 0 {
            return node.z - nevsky_deck_depth(node.x, node.y);
        }
        if self.is_troitsky {
            return node.z - if self.is_footway { 0.9 } else { 1.25 };
        }
        if road.is_dry && node.z < 4.35 {
            return node.z - 1.3;
        }
        let span = (node.along / self.road_length) * self.arch_count;
        let from_pier = ((span % 1.0) * 2.0 - 1.0).abs();
        let thickness = if self.is_stone {
            if is_pier_excluded(road, node.x, node.y) { 2.9 } else { 2.1 }
        } else if !road.is_over_water {
            1.3
        } else if self.arch_count > 1.0 {
            1.1 + 2.4 * from_pier * from_pier
        } else {
            (0.5 + 2.2 * from_pier * from_pier * from_pier).min(node.z + 2.6)
        };
        node.z - if self.is_footway { (0.35 + from_pier * from_pier * 0.5).min(thickness) } else { thickness }
    }
}

/// Ширина обочины моста Александра Невского.
pub fn nevsky_roadside_width(road: &Road, x: f64, y: f64) -> f64 {
    if road.nevsky_half > 1 {
        return 0.1;
    }
    let [along, _] = nevsky::to_local(x, y);
    nevsky::deck_width(along) - nevsky::side_shift(along) - 10.9
}

/// Толщина полотна моста Александра Невского.
pub fn nevsky_deck_depth(x: f64, y: f64) -> f64 {
    let [along, _] = nevsky::to_local(x, y);
    if along > nevsky::FIRST_PIER_U {
        return 1.2 + 2.3 * pow(1.0 - clamp01((along - nevsky::FIRST_PIER_U) / 3.6), 2.0);
    }
    let from_last = along - nevsky::FAR_END_U - nevsky::PIER_STEP * 11.0;
    let phase = if along > nevsky::FAR_END_U + nevsky::PIER_STEP * 11.0 {
        from_last / (nevsky::FIRST_PIER_U - nevsky::FAR_END_U - nevsky::PIER_STEP * 11.0)
    } else {
        ((along - nevsky::FAR_END_U) / nevsky::PIER_STEP) % 1.0
    };
    let from_middle = (phase * 2.0 - 1.0).abs();
    1.1 + 2.4 * from_middle * from_middle
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nodes_of_plain_road_keep_points_and_average_normals() {
        // Arrange
        let road = Road { points: vec![0.0, 0.0, 3.0, 0.0, 3.0, 4.0], width: 8.0, ..Road::default() };

        // Act
        let (nodes, length) = road_nodes(&City::default(), &road);

        // Assert
        let rows: Vec<_> = nodes.iter().map(|node| [node.x, node.y, node.along, node.normal[0] + 0.0, node.normal[1]]).collect();
        assert_eq!(length, 7.0);
        assert_eq!(rows, [[0.0, 0.0, 0.0, 0.0, 1.0], [3.0, 0.0, 3.0, -0.8, 0.6], [3.0, 4.0, 7.0, -1.0, 0.0]]);
    }

    #[test]
    fn nodes_of_short_bridge_over_water_split_spans_and_heights() {
        // Arrange
        let road = Road {
            points: vec![0.0, 0.0, 3.0, 0.0, 3.0, 4.0],
            heights: Some(vec![0.0, 1.0, 3.0]),
            is_bridge: true,
            is_over_water: true,
            class: 3,
            width: 8.0,
            ..Road::default()
        };

        // Act
        let (nodes, _) = road_nodes(&City::default(), &road);

        // Assert
        let rows: Vec<_> = nodes.iter().map(|node| [node.along, node.z]).collect();
        assert_eq!(rows, [[0.0, 0.0], [1.5, 0.5], [3.0, 1.0], [5.0, 2.0], [7.0, 3.0]]);
    }
}
