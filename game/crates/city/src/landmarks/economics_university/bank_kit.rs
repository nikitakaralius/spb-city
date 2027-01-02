//! Цвета, решётки и лепнина бывшего Ассигнационного банка.

use std::f64::consts::PI;

use crate::landmarks::facade_kit::{WindowStyle, add_window};
use shared::geometry::{MeshBuilder, Polygon, Rgb, SlabFaces, WallSlab, add_flat_polygon, add_wall_slab};
use shared::js;
use shared::landmarks::SKEWED_AXIS_DEGREES;
use shared::math::length2;

pub const BANK_ORIGIN: [f64; 2] = [632.7, -912.6];

pub fn bank_to_world([along, across]: [f64; 2]) -> [f64; 2] {
    let angle = SKEWED_AXIS_DEGREES * PI / 180.0;
    let (sin, cos) = (js::sin(angle), js::cos(angle));
    [BANK_ORIGIN[0] + along * cos + across * sin, BANK_ORIGIN[1] + along * sin - across * cos]
}

pub const BANK_YELLOW: Rgb = [236.0, 196.0, 108.0];

pub const BANK_OCHRE: Rgb = [214.0, 172.0, 90.0];

pub const BANK_WHITE: Rgb = [238.0, 235.0, 226.0];

pub const BANK_PLINTH: Rgb = [146.0, 142.0, 136.0];

pub const BANK_GRANITE: Rgb = [126.0, 90.0, 82.0];

pub const WROUGHT_IRON: Rgb = [30.0, 34.0, 34.0];

pub const BANK_ROOF: Rgb = [112.0, 118.0, 116.0];

pub const OAK_BROWN: Rgb = [124.0, 70.0, 36.0];

pub const EMBLEM_GOLD: Rgb = [206.0, 150.0, 52.0];

pub const LETTERING_BRONZE: Rgb = [120.0, 82.0, 34.0];

pub const RAILING_OUTER_ARC: [[f64; 2]; 21] = [
    [93.0, -64.1],
    [89.0, -84.2],
    [83.6, -99.8],
    [73.5, -116.0],
    [62.9, -127.9],
    [51.9, -136.6],
    [40.7, -142.9],
    [28.0, -148.0],
    [15.0, -150.9],
    [1.0, -152.0],
    [-14.2, -150.7],
    [-27.0, -147.4],
    [-39.7, -142.4],
    [-51.8, -135.8],
    [-62.6, -126.7],
    [-71.0, -117.8],
    [-77.3, -107.9],
    [-83.2, -96.9],
    [-87.2, -85.9],
    [-90.0, -72.8],
    [-90.9, -59.7],
];

pub const RAILING_INNER_ARC: [[f64; 2]; 16] = [
    [-58.1, -70.8],
    [-56.5, -78.3],
    [-54.4, -85.4],
    [-48.8, -94.5],
    [-42.2, -102.3],
    [-33.8, -109.4],
    [-24.9, -114.9],
    [-14.3, -119.4],
    [-2.1, -121.1],
    [13.6, -119.0],
    [29.4, -113.2],
    [42.6, -103.1],
    [51.3, -92.6],
    [57.3, -81.7],
    [60.9, -71.4],
    [62.4, -61.1],
];

/// Плоская полоска между двумя точками в плоскости, параллельной фасаду.
pub fn add_flat_strip(builder: &mut MeshBuilder, [from_x, from_y, from_z]: [f64; 3], [to_x, to_y, to_z]: [f64; 3], width: f64, color: Rgb) {
    let (dx, dy) = (to_x - from_x, to_y - from_y);
    let edge_length = js::or(length2(dx, dy), 1.0);
    let normal_x = -dy / edge_length * width / 2.0;
    let normal_y = dx / edge_length * width / 2.0;
    builder.plate(
        [
            [from_x - normal_x, from_y - normal_y, from_z],
            [to_x - normal_x, to_y - normal_y, to_z],
            [to_x + normal_x, to_y + normal_y, to_z],
            [from_x + normal_x, from_y + normal_y, from_z],
        ],
        23.0,
        color,
    );
}

fn add_iron_bar(builder: &mut MeshBuilder, x: f64, y: f64, bar_height: f64, z: f64) {
    const BAR_WIDTH: f64 = 0.035;
    builder
        .plate(
            [
                [x - BAR_WIDTH / 2.0, y, z],
                [x + BAR_WIDTH / 2.0, y, z],
                [x + BAR_WIDTH / 2.0, y + bar_height, z],
                [x - BAR_WIDTH / 2.0, y + bar_height, z],
            ],
            23.0,
            WROUGHT_IRON,
        )
        .plate(
            [
                [x, y, z - BAR_WIDTH / 2.0],
                [x, y, z + BAR_WIDTH / 2.0],
                [x, y + bar_height, z + BAR_WIDTH / 2.0],
                [x, y + bar_height, z - BAR_WIDTH / 2.0],
            ],
            23.0,
            WROUGHT_IRON,
        );
}

pub fn add_iron_arc(
    builder: &mut MeshBuilder,
    [x, y, z]: [f64; 3],
    radius: f64,
    from_angle: f64,
    to_angle: f64,
    segments: u32,
    strip_width: f64,
) {
    for i in 0..segments {
        let start = from_angle + (to_angle - from_angle) * f64::from(i) / f64::from(segments);
        let end = from_angle + (to_angle - from_angle) * (f64::from(i) + 1.0) / f64::from(segments);
        add_flat_strip(
            builder,
            [x + js::cos(start) * radius, y + js::sin(start) * radius, z],
            [x + js::cos(end) * radius, y + js::sin(end) * radius, z],
            strip_width,
            WROUGHT_IRON,
        );
    }
}

pub fn add_iron_railing(builder: &mut MeshBuilder, from_x: f64, to_x: f64, y: f64, rail_height: f64, z: f64, spacing: f64) {
    let count = js::max(1.0, js::round((to_x - from_x) / spacing));
    for i in 0..count as u32 {
        let x = from_x + (f64::from(i) + 0.5) * (to_x - from_x) / count;
        add_iron_bar(builder, x, y, rail_height, z);
        builder.plate(
            [
                [x - 0.055, y + rail_height, z],
                [x, y + rail_height - 0.06, z],
                [x + 0.055, y + rail_height, z],
                [x, y + rail_height + 0.17, z],
            ],
            23.0,
            WROUGHT_IRON,
        );
    }
    for rail_y in [0.12, rail_height * 0.36, rail_height * 0.86] {
        builder.block((from_x + to_x) / 2.0, y + rail_y, z, to_x - from_x, 0.05, 0.05, 23.0, WROUGHT_IRON);
    }
}

pub fn add_griffin_emblem(builder: &mut MeshBuilder, [x, y, z]: [f64; 3], scale: f64, color: Rgb) {
    for outline in [
        &[[-0.3, 0.0], [0.35, 0.0], [0.3, 0.35], [0.15, 0.7], [-0.05, 0.65], [-0.25, 0.35]][..],
        &[[0.1, 0.65], [0.42, 0.72], [0.4, 0.86], [0.2, 1.0], [0.05, 0.85]],
        &[[-0.02, 0.4], [0.05, 0.6], [-0.25, 1.15], [-0.45, 1.1], [-0.3, 0.6]],
    ] {
        let points: Vec<[f64; 2]> = outline.iter().map(|[px, py]| [x + px * scale, y + py * scale]).collect();
        add_flat_polygon(builder, Polygon::new(&points, z, color).of(11.0));
    }
}

pub fn add_dentils(builder: &mut MeshBuilder, from_x: f64, to_x: f64, y: f64, z: f64) {
    const SPACING: f64 = 0.62;
    let count = js::round((to_x - from_x) / SPACING);
    for i in 0..count as u32 {
        add_wall_slab(
            builder,
            WallSlab::new(from_x + (f64::from(i) + 0.5) * (to_x - from_x) / count, y, SPACING * 0.5, 0.22, z, z + 0.3, BANK_WHITE)
                .showing(SlabFaces::SIDES | SlabFaces::BOTTOM),
        );
    }
}

pub fn add_arched_door(builder: &mut MeshBuilder, x: f64, y: f64, door_width: f64, door_height: f64, z: f64) {
    add_window(
        builder,
        x,
        y,
        door_width,
        door_height,
        z,
        WindowStyle { arch_rise: door_width / 2.0, frame_color: BANK_WHITE, segments: 8, panes: [4.0, 6.0], ..WindowStyle::default() },
    );
    add_wall_slab(
        builder,
        WallSlab::new(x, y, door_width - 0.1, door_height - door_width / 2.0 - 0.1, z, z + 0.24, OAK_BROWN)
            .showing(SlabFaces::SIDES | SlabFaces::TOP),
    );
    for side in [-1.0, 1.0] {
        for panel_y in [0.3, 1.5] {
            add_wall_slab(
                builder,
                WallSlab::new(
                    x + side * door_width * 0.24,
                    y + panel_y,
                    door_width * 0.32,
                    if panel_y > 1.0 { door_height - door_width / 2.0 - 1.9 } else { 0.9 },
                    z + 0.2,
                    z + 0.29,
                    [98.0, 52.0, 26.0],
                )
                .showing(SlabFaces::FRONT_ONLY),
            );
        }
    }
}

/// Кованая решётка с веерным верхом
pub fn add_fan_gate(builder: &mut MeshBuilder, x: f64, z: f64, half_width: f64) {
    for y in [0.36, 0.5, 0.92] {
        add_flat_strip(builder, [x - half_width, y, z], [x + half_width, y, z], 0.045, WROUGHT_IRON);
    }
    let count = js::round(half_width * 2.0 / 0.42);
    for i in 0..count as u32 {
        add_iron_arc(builder, [x - half_width + (f64::from(i) + 0.5) * 2.0 * half_width / count, 0.71, z], 0.18, 0.0, 2.0 * PI, 6, 0.035);
    }
    for i in 1..14 {
        let angle = f64::from(i) / 14.0 * PI;
        add_flat_strip(
            builder,
            [x + js::cos(angle) * 0.5, 0.95 + js::sin(angle) * 0.5, z],
            [x + js::cos(angle) * (half_width - 0.03), 0.95 + js::sin(angle) * (half_width - 0.03), z],
            0.035,
            WROUGHT_IRON,
        );
    }
    for (radius, segments) in [(0.5, 6), (half_width * 0.52, 8), (half_width - 0.08, 12)] {
        add_iron_arc(builder, [x, 0.95, z], radius, 0.0, PI, segments, 0.045);
    }
}
