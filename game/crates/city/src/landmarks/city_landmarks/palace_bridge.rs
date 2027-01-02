use std::f64::consts::PI;

use crate::landmarks::city_landmarks::kit::PEDESTAL_GRANITE;
use shared::geometry::{LatheOptions, MeshBuilder, Rgb};
use shared::js::{atan2, max, min, pow, round, sin};
use shared::math::length2;

const START_BANK: [f64; 2] = [-507.0, 342.5];
const END_BANK: [f64; 2] = [-353.0, 134.5];
const HALF_WIDTH: f64 = 13.9;
const ROAD_HALF_WIDTH: f64 = 11.0;
const RUNOUT: f64 = 7.0;
const HALF_LEAF: f64 = 28.0;
const IRON_COLOR: Rgb = [92.0, 104.0, 100.0];

/// Высота настила вдоль моста: доля пути от берега до берега и высота.
#[derive(Clone, Debug, Default)]
pub struct HeightProfile(pub Vec<[f64; 2]>);

impl HeightProfile {
    pub fn height(&self, t: f64) -> f64 {
        let (Some(first), Some(last)) = (self.0.first(), self.0.last()) else {
            return 5.0 * sin(PI * min(1.0, max(0.0, t)));
        };
        if t <= first[0] {
            return first[1];
        }
        self.0.windows(2).find(|pair| t < pair[1][0]).map_or(last[1], |pair| {
            let [from, to] = [pair[0], pair[1]];
            from[1] + (to[1] - from[1]) * ((t - from[0]) / (to[0] - from[0]))
        })
    }
}

/// Полоса, которую мост занимает на карте.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BridgeFootprint {
    pub start: [f64; 2],
    pub end: [f64; 2],
    pub half_width: f64,
    pub runout: f64,
}

pub const PALACE_BRIDGE_FOOTPRINT: BridgeFootprint =
    BridgeFootprint { start: START_BANK, end: END_BANK, half_width: ROAD_HALF_WIDTH, runout: RUNOUT };

/// Дворцовый мост: неподвижные пролёты с опорами и два разводных крыла.
pub struct PalaceBridge {
    pub fixed_span: MeshBuilder,
    pub start_leaf: MeshBuilder,
    pub end_leaf: MeshBuilder,
    /// Вокруг чего поворачиваются крылья, в сцене.
    pub start_hinge: [f64; 3],
    pub end_hinge: [f64; 3],
    pub axis: [f64; 3],
    pub start_bank: [f64; 2],
    pub end_bank: [f64; 2],
    pub length: f64,
    /// Расстояние от начала моста до разводного пролёта и до его конца.
    pub leaf_start: f64,
    pub leaf_end: f64,
}

fn empty_bridge_mesh() -> MeshBuilder {
    let heading = (atan2(END_BANK[1] - START_BANK[1], END_BANK[0] - START_BANK[0]) * 180.0) / PI;
    let mut mesh = MeshBuilder::new();
    mesh.at(START_BANK[0], START_BANK[1], heading);
    mesh
}

fn add_deck(mesh: &mut MeshBuilder, [from, to]: [f64; 2], deck_height_at: impl Fn(f64) -> f64, girder_depth_at: impl Fn(f64) -> f64) {
    let segments = max(1.0, round((to - from) / 7.0));
    for i in (0..segments as i32).map(f64::from) {
        let x0 = from + ((to - from) * i) / segments;
        let x1 = from + ((to - from) * (i + 1.0)) / segments;
        let y0 = deck_height_at(x0);
        let y1 = deck_height_at(x1);
        let slope = (y1 - y0) / (x1 - x0);
        let deck_normal = [-slope, 1.0, 0.0];
        let add_strip = |mesh: &mut MeshBuilder, z0: f64, z1: f64, lift: f64, material: f64, color: Rgb| {
            let quad = [
                mesh.add_vertex([x0, y0 + lift, z0], deck_normal, material, color, [x0, z0]),
                mesh.add_vertex([x0, y0 + lift, z1], deck_normal, material, color, [x0, z1]),
                mesh.add_vertex([x1, y1 + lift, z1], deck_normal, material, color, [x1, z1]),
                mesh.add_vertex([x1, y1 + lift, z0], deck_normal, material, color, [x1, z0]),
            ];
            mesh.add_quad(quad);
        };
        add_strip(mesh, -ROAD_HALF_WIDTH, ROAD_HALF_WIDTH, 0.05, 42.0, [88.0, 90.0, 93.0]);
        for side in [1.0, -1.0] {
            add_strip(mesh, side * ROAD_HALF_WIDTH, side * HALF_WIDTH, 0.22, 2.0, [150.0, 146.0, 140.0]);
            let quad = [
                mesh.add_vertex([x0, y0 + 0.05, side * ROAD_HALF_WIDTH], [0.0, 0.0, -side], 2.0, IRON_COLOR, [x0, 0.0]),
                mesh.add_vertex([x1, y1 + 0.05, side * ROAD_HALF_WIDTH], [0.0, 0.0, -side], 2.0, IRON_COLOR, [x1, 0.0]),
                mesh.add_vertex([x1, y1 + 0.22, side * ROAD_HALF_WIDTH], [0.0, 0.0, -side], 2.0, IRON_COLOR, [x1, 0.2]),
                mesh.add_vertex([x0, y0 + 0.22, side * ROAD_HALF_WIDTH], [0.0, 0.0, -side], 2.0, IRON_COLOR, [x0, 0.2]),
            ];
            mesh.add_quad(quad);
            let bottom0 = y0 - girder_depth_at(x0);
            let bottom1 = y1 - girder_depth_at(x1);
            let quad = [
                mesh.add_vertex([x0, bottom0, side * HALF_WIDTH], [0.0, 0.0, side], 40.0, IRON_COLOR, [x0, 0.0]),
                mesh.add_vertex([x1, bottom1, side * HALF_WIDTH], [0.0, 0.0, side], 40.0, IRON_COLOR, [x1, 0.0]),
                mesh.add_vertex([x1, y1 + 0.24, side * HALF_WIDTH], [0.0, 0.0, side], 40.0, IRON_COLOR, [x1, 2.0]),
                mesh.add_vertex([x0, y0 + 0.24, side * HALF_WIDTH], [0.0, 0.0, side], 40.0, IRON_COLOR, [x0, 2.0]),
            ];
            mesh.add_quad(quad);
            let quad = [
                mesh.add_vertex([x0, y0 + 0.22, side * (HALF_WIDTH - 0.15)], [0.0, 0.0, side], 10.0, [36.0, 44.0, 42.0], [x0, 0.0]),
                mesh.add_vertex([x1, y1 + 0.22, side * (HALF_WIDTH - 0.15)], [0.0, 0.0, side], 10.0, [36.0, 44.0, 42.0], [x1, 0.0]),
                mesh.add_vertex([x1, y1 + 1.35, side * (HALF_WIDTH - 0.15)], [0.0, 0.0, side], 10.0, [36.0, 44.0, 42.0], [x1, 1.05]),
                mesh.add_vertex([x0, y0 + 1.35, side * (HALF_WIDTH - 0.15)], [0.0, 0.0, side], 10.0, [36.0, 44.0, 42.0], [x0, 1.05]),
            ];
            mesh.add_quad(quad);
        }
        let quad = [
            mesh.add_vertex([x0, y0 - girder_depth_at(x0), -HALF_WIDTH], [0.0, -1.0, 0.0], 15.0, IRON_COLOR, [x0, 0.0]),
            mesh.add_vertex([x1, y1 - girder_depth_at(x1), -HALF_WIDTH], [0.0, -1.0, 0.0], 15.0, IRON_COLOR, [x1, 0.0]),
            mesh.add_vertex([x1, y1 - girder_depth_at(x1), HALF_WIDTH], [0.0, -1.0, 0.0], 15.0, IRON_COLOR, [x1, 9.0]),
            mesh.add_vertex([x0, y0 - girder_depth_at(x0), HALF_WIDTH], [0.0, -1.0, 0.0], 15.0, IRON_COLOR, [x0, 9.0]),
        ];
        mesh.add_quad(quad);
    }
    let mut lamp_x = (from / 24.0).ceil() * 24.0 + 4.0;
    while lamp_x < to - 2.0 {
        for side in [1.0, -1.0] {
            let lamp_y = deck_height_at(lamp_x) + 0.2;
            mesh.lathe(
                lamp_x,
                lamp_y,
                side * (HALF_WIDTH - 0.7),
                &[[0.22, 0.0], [0.2, 0.9], [0.09, 1.2], [0.07, 6.4]],
                23.0,
                [40.0, 48.0, 46.0],
                LatheOptions::segments(8),
            );
            for lantern_offset in [-0.55, 0.0, 0.55] {
                mesh.ball(
                    lamp_x + lantern_offset,
                    lamp_y + 6.5 + (if lantern_offset != 0.0 { 0.0 } else { 0.5 }),
                    side * (HALF_WIDTH - 0.7),
                    [0.24, 0.28, 0.24],
                    19.0,
                    [255.0, 206.0, 140.0],
                    8,
                );
            }
            mesh.block(lamp_x, lamp_y + 6.2, side * (HALF_WIDTH - 0.7), 1.2, 0.07, 0.07, 23.0, [40.0, 48.0, 46.0]);
        }
        lamp_x += 24.0;
    }
}

/// Ставит мост. Профиль пустой, если дорога моста не нашлась: тогда настил выгнут дугой.
pub fn build_palace_bridge(deck_profile: &HeightProfile) -> PalaceBridge {
    let length = length2(END_BANK[0] - START_BANK[0], END_BANK[1] - START_BANK[1]);
    let leaf_start = length / 2.0 - HALF_LEAF;
    let leaf_end = length / 2.0 + HALF_LEAF;
    let deck_height = |x: f64| deck_profile.height(x / length);
    let piers: Vec<f64> = [leaf_start - 86.0, leaf_start - 43.0, leaf_start, leaf_end, leaf_end + 43.0, leaf_end + 86.0]
        .into_iter()
        .filter(|&x| x > 10.0 && x < length - 10.0)
        .collect();
    let girder_depth = |x: f64| {
        let nearest = [0.0, length].iter().chain(&piers).fold(99.0, |nearest, pier_x| min(nearest, (x - pier_x).abs()));
        1.3 + 2.4 * pow(max(0.0, 1.0 - nearest / 21.0), 2.0)
    };
    let mut fixed_span = empty_bridge_mesh();
    add_deck(&mut fixed_span, [-RUNOUT, leaf_start], deck_height, girder_depth);
    add_deck(&mut fixed_span, [leaf_end, length + RUNOUT], deck_height, girder_depth);
    for &pier_x in &piers {
        let leaf_shift = if pier_x == leaf_start {
            Some(-3.0)
        } else if pier_x == leaf_end {
            Some(3.0)
        } else {
            None
        };
        add_pier(&mut fixed_span, pier_x, leaf_shift, deck_height(pier_x));
    }
    let leaf_girder_depth = |hinge_x: f64| move |x: f64| 1.2 + 2.1 * max(0.0, 1.0 - (x - hinge_x).abs() / 28.0);
    let mut start_leaf = empty_bridge_mesh();
    let mut end_leaf = empty_bridge_mesh();
    add_deck(&mut start_leaf, [leaf_start, length / 2.0 - 0.06], deck_height, leaf_girder_depth(leaf_start));
    add_deck(&mut end_leaf, [length / 2.0 + 0.06, leaf_end], deck_height, leaf_girder_depth(leaf_end));
    let hinge = |x: f64| {
        let [world_x, world_z] = fixed_span.to_scene(x, 0.0);
        [world_x, deck_height(x) - 0.6, world_z]
    };
    let (start_hinge, end_hinge) = (hinge(leaf_start), hinge(leaf_end));
    let [tip_x, tip_z] = fixed_span.to_scene(0.0, 1.0);
    let [origin_x, origin_z] = fixed_span.to_scene(0.0, 0.0);
    PalaceBridge {
        fixed_span,
        start_leaf,
        end_leaf,
        start_hinge,
        end_hinge,
        axis: [tip_x - origin_x, 0.0, tip_z - origin_z],
        start_bank: START_BANK,
        end_bank: END_BANK,
        length,
        leaf_start,
        leaf_end,
    }
}

/// Опора. У разводного пролёта она шире, сдвинута от крыла и с башенками.
fn add_pier(mesh: &mut MeshBuilder, pier_x: f64, leaf_shift: Option<f64>, deck_height: f64) {
    let pier_width = if leaf_shift.is_some() { 9.0 } else { 4.6 };
    let pier_center = pier_x + leaf_shift.unwrap_or(0.0);
    mesh.block(pier_center, -5.0, 0.0, pier_width, 5.0 + deck_height - 1.6, HALF_WIDTH * 2.0 + 1.0, 2.0, PEDESTAL_GRANITE);
    for side in [1.0, -1.0] {
        mesh.lathe(
            pier_center,
            -5.0,
            side * (HALF_WIDTH + 0.5),
            &[[pier_width / 2.0, 0.0], [pier_width / 2.0, 4.0 + deck_height * 0.4], [pier_width * 0.3, 5.0 + deck_height * 0.5]],
            2.0,
            PEDESTAL_GRANITE,
            LatheOptions::segments(16),
        );
    }
    if leaf_shift.is_some() {
        for side in [1.0, -1.0] {
            mesh.block(pier_center, deck_height - 2.0, side * (HALF_WIDTH + 1.4), 5.0, 3.4, 3.4, 2.0, PEDESTAL_GRANITE)
                .block(pier_center, deck_height + 1.4, side * (HALF_WIDTH + 1.4), 3.0, 2.6, 2.4, 15.0, [150.0, 146.0, 138.0])
                .block(pier_center, deck_height + 4.0, side * (HALF_WIDTH + 1.4), 3.4, 0.3, 2.8, 3.0, [90.0, 96.0, 94.0]);
        }
    }
}
