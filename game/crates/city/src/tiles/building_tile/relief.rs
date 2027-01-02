use std::f64::consts::PI;

use shared::geometry::Rgb;
use shared::js::{cos, max, min, sin};
use shared::math::length2;
use shared::people::pick_at;

use super::edge::Edge;
use super::shape::Shape;
use super::walls::WallWriter;
use crate::geometry::FacadeGrid;
use crate::geometry::houses::{
    BayWindow, CORNER_TURRET_RADIUS, DomeShape, add_dome, bay_windows, corner_turret_center, has_portico, is_street_facade,
};
use crate::tiles::{RoadSegment, TileMeshBuilder};

const FACADE: i16 = 9;
const METAL: i16 = 3;
const UP: [f64; 3] = [0.0, 1.0, 0.0];

/// Стена, на которой строятся объёмные части.
struct Relief<'a> {
    mesh: &'a mut TileMeshBuilder,
    shape: &'a Shape<'a>,
    edge: &'a Edge,
    walls: &'a WallWriter<'a>,
    grid: FacadeGrid,
}

/// Угол части: вдоль стены, от стены и высота.
type Corner = [f64; 3];

/// Объёмные части старого фасада: эркеры, портик, аттик, угловая башня. Возвращает верх башни.
pub(super) fn add_relief(
    mesh: &mut TileMeshBuilder,
    shape: &Shape<'_>,
    edge: &Edge,
    walls: &WallWriter<'_>,
    roads: &[RoadSegment],
    is_next_edge_drawn: bool,
) -> Option<f64> {
    let Some(cover) = &shape.cover else { return None };
    let height = shape.eave - shape.base;
    let is_covered = |x: f64, y: f64| cover.neighbours.height_at(x, y) > 0.0;
    let ring = &shape.rings[edge.ring];
    let grid = FacadeGrid::new(edge.width, height, shape.base_style, shape.roll, 0);
    let is_street = shape.base_style != 1 || is_street_facade(ring, edge.number, roads);
    let windows =
        if is_street { bay_windows(shape.house, ring, edge.number, [edge.width, height], shape.base_style, is_covered) } else { vec![] };
    let has_portico = || {
        let [x, y] = edge.point(edge.width / 2.0, 1.2);
        is_street && edge.arch == 0 && has_portico(shape.house, shape.base_style, edge.width, &grid) && !is_covered(x, y)
    };
    let adds_portico = windows.is_empty() && has_portico();
    let mut relief = Relief { mesh, shape, edge, walls, grid };
    windows.iter().for_each(|window| relief.add_bay_window(window));
    if adds_portico {
        relief.add_portico();
    }
    if windows.is_empty() {
        relief.add_attic();
    }
    (shape.turret_edge == Some(edge.number) && !is_next_edge_drawn).then(|| relief.add_corner_turret())
}

impl Relief<'_> {
    fn vertex(&mut self, [x, y]: [f64; 2], height: f64, normal: [f64; 3], color: Rgb, material: i16) -> u32 {
        let [left, bottom] = self.walls.origin;
        self.mesh.add_vertex([x - left, height, -(y - bottom)], material, normal, color, [0.0; 2])
    }

    fn quad(&mut self, corners: [Corner; 4], normal: [f64; 3], color: Rgb, material: i16) {
        let [a, b, c, d] = corners.map(|[along, out, height]| self.vertex(self.edge.point(along, out), height, normal, color, material));
        self.mesh.add_quad(a, b, c, d);
    }

    /// Стоячая грань между двумя местами: вдоль стены и от стены.
    fn face(&mut self, [from, to]: [[f64; 2]; 2], [low, high]: [f64; 2], normal: [f64; 3], color: Rgb) {
        self.quad([[from[0], from[1], low], [to[0], to[1], low], [to[0], to[1], high], [from[0], from[1], high]], normal, color, FACADE);
    }

    /// Нормали: от стены, вдоль неё.
    fn normals(&self) -> [[f64; 3]; 2] {
        let ([nx, ny], [dx, dy]) = (self.edge.normal, self.edge.direction);
        [[nx, 0.0, -ny], [dx, 0.0, -dy]]
    }

    fn add_bay_window(&mut self, window: &BayWindow) {
        const STONE: Rgb = [206.0, 196.0, 176.0];
        const DEPTH: f64 = 0.95;
        let (start, end) = (window.start, window.start + window.width);
        let (low, high) = (self.grid.first_floor + self.grid.floor_height, self.shape.eave);
        let chamfer = if window.span > 1 && self.shape.house.roll(34.0) < 0.5 { 0.75 } else { 0.0 };
        let turn = if chamfer > 0.0 { 28.0 } else { 60.0 };
        let [root_left, front_left, front_right, root_right] = [[start, 0.0], [start + chamfer, DEPTH], [end - chamfer, DEPTH], [end, 0.0]];
        for (ends, flags, joints) in [
            ([root_left, front_left], 6, [0.0, turn]),
            ([front_left, front_right], 7, [turn, turn]),
            ([front_right, root_right], 5, [turn, 0.0]),
        ] {
            let ends = ends.map(|[along, out]| self.edge.point(along, out));
            self.walls.add_piece(self.mesh, ends, [low, high], flags, joints);
        }

        let ([nx, ny], [dx, dy]) = (self.edge.normal, self.edge.direction);
        let corbel = low - 0.75;
        let [corbel_left, corbel_right] = [[start + 0.35, 0.02, corbel], [end - 0.35, 0.02, corbel]];
        let raised = |[along, out]: [f64; 2], height: f64| [along, out, height];
        let (left, right) = ([-dx, -0.5, dy], [dx, -0.5, -dy]);
        let (front_left_low, front_right_low) = (raised(front_left, low), raised(front_right, low));
        self.quad([corbel_left, corbel_right, front_right_low, front_left_low], [nx, -0.6, -ny], STONE, FACADE);
        self.quad([raised(root_left, low), corbel_left, front_left_low, front_left_low], left, STONE, FACADE);
        self.quad([corbel_right, raised(root_right, low), front_right_low, front_right_low], right, STONE, FACADE);

        let out = DEPTH + 0.5;
        let back_left = [start - 0.3, -1.3];
        let cap_left = [start + chamfer - 0.3, out];
        let cap_right = [end - chamfer + 0.3, out];
        let back_right = [end + 0.3, -1.3];
        let (cap_low, cap_high) = (high + 0.06, high + 0.62);
        let cap = [raised(cap_left, cap_low), raised(cap_right, cap_low), raised(back_right, cap_high), raised(back_left, cap_high)];
        self.quad(cap, [nx * 0.3, 0.9, -ny * 0.3], self.shape.roof_color, METAL);
        for (back, front) in [(back_left, cap_left), (back_right, cap_right)] {
            self.quad([raised(back, high), raised(front, high), raised(front, cap_low), raised(back, cap_high)], left, STONE, FACADE);
        }
    }

    /// Портик с колоннами на плитах.
    fn add_portico(&mut self) {
        const STONE: Rgb = [222.0, 214.0, 198.0];
        const RADIUS: f64 = 0.36;
        let FacadeGrid { bay_count, bay_width, first_floor, floor_height, floor_count, .. } = self.grid;
        let columns = if bay_count % 2 == 1 {
            5
        } else if bay_count > 9 {
            6
        } else {
            4
        };
        let side_bays = (f64::from(bay_count) - f64::from(columns)) / 2.0;
        let base = self.shape.base;
        let low = base + first_floor + 2.0 * floor_height + 0.06;
        let high = base + first_floor + (f64::from(floor_count) - 1.0) * floor_height - 0.12;
        let start = max(0.0, side_bays * bay_width - 0.7);
        let end = min(self.edge.width, (side_bays + f64::from(columns)) * bay_width + 0.7);
        self.add_slab([start, end - start], 0.62, [low - 0.24, 0.24], STONE);
        self.add_slab([start, end - start], 0.5, [high, 0.42], STONE);
        self.add_slab([start - 0.08, end - start + 0.16], 0.66, [high + 0.42, 0.14], STONE);
        for column in 0..=columns {
            let center = (side_bays + f64::from(column)) * bay_width;
            self.add_slab([center - 0.48, 0.96], 0.54, [low, 0.2], STONE);
            self.add_slab([center - 0.46, 0.92], 0.52, [high - 0.16, 0.16], STONE);
            for k in 0..6 {
                let angles = [f64::from(k), f64::from(k + 1)].map(|k| (k / 6.0 - 0.5) * PI);
                for (radii, heights) in [
                    ([RADIUS * 1.22, RADIUS * 1.02], [low + 0.2, low + 0.42]),
                    ([RADIUS, RADIUS * 0.86], [low + 0.42, high - 0.5]),
                    ([RADIUS * 0.88, RADIUS * 1.25], [high - 0.5, high - 0.16]),
                ] {
                    let corners = [(0, 0), (1, 0), (1, 1), (0, 1)];
                    let [a, b, c, d] =
                        corners.map(|(side, level)| self.column_vertex(center, angles[side], heights[level], radii[level], STONE));
                    self.mesh.add_quad(a, b, c, d);
                }
            }
        }
    }

    fn column_vertex(&mut self, center: f64, angle: f64, height: f64, radius: f64, color: Rgb) -> u32 {
        let (s, c) = (sin(angle), cos(angle));
        let ([nx, ny], [dx, dy]) = (self.edge.normal, self.edge.direction);
        let at = self.edge.point(center + s * radius, c * radius + 0.02);
        self.vertex(at, height, [dx * s + nx * c, 0.0, -(dy * s + ny * c)], color, FACADE)
    }

    /// Плита у стены: начало и длина, вылет, низ и толщина.
    fn add_slab(&mut self, [start, span]: [f64; 2], depth: f64, [y, height]: [f64; 2], color: Rgb) {
        let end = start + span;
        let [front_start, front_end, back_end, back_start] = [[start, depth], [end, depth], [end, 0.0], [start, 0.0]];
        let [out, along] = self.normals();
        let back = [-self.edge.direction[0], 0.0, self.edge.direction[1]];
        let span = [y, y + height];
        self.face([front_start, front_end], span, out, color);
        self.face([front_end, back_end], span, along, color);
        self.face([back_start, front_start], span, back, color);
        let level = |corners: [[f64; 2]; 4], y: f64| corners.map(|[along, out]| [along, out, y]);
        self.quad(level([front_start, front_end, back_end, back_start], y + height), UP, color, FACADE);
        self.quad(level([back_start, back_end, front_end, front_start], y), [0.0, -1.0, 0.0], color, FACADE);
    }

    /// Аттик над карнизом, на нём гребень или тумбы.
    fn add_attic(&mut self) {
        const TRIM: Rgb = [212.0, 206.0, 192.0];
        let (shape, width, grid) = (self.shape, self.edge.width, self.grid);
        let (house, eave) = (shape.house, shape.eave);
        let suits = self.edge.is_shop_front && shape.turret_edge.is_none() && shape.base_style < 2 && width > 13.0 && eave > 9.0;
        if !suits || house.roll(35.0) >= 0.32 {
            return;
        }
        let tint = shape.color.map(|channel| channel * 0.55 + 100.0);
        let bays = if grid.bay_count % 2 == 1 {
            3.0
        } else if grid.bay_count > 7 {
            4.0
        } else {
            2.0
        };
        let attic_width = min(bays * grid.bay_width + 0.5, width * 0.6);
        let start = (width - attic_width) / 2.0;
        let height = 0.9 + house.roll(36.0) * 0.6;
        self.add_attic_block([start, attic_width], [-0.5, 0.12], [eave - 0.1, height + 0.1], tint);
        self.add_attic_block([start - 0.1, attic_width + 0.2], [-0.58, 0.24], [eave + height, 0.14], TRIM);
        if house.roll(37.0) < 0.5 {
            let crest = attic_width * 0.42;
            let start = (width - crest) / 2.0;
            self.add_attic_block([start, crest], [-0.45, 0.1], [eave + height + 0.14, 0.55], tint);
            self.add_attic_block([start - 0.08, crest + 0.16], [-0.52, 0.2], [eave + height + 0.69, 0.1], TRIM);
        } else {
            for start in [start - 0.05, start + attic_width - 0.65] {
                self.add_attic_block([start, 0.7], [-0.5, 0.2], [eave + height + 0.14, 0.4], TRIM);
            }
        }
    }

    /// Блок на карнизе: начало и длина, задний и передний край, низ и высота.
    fn add_attic_block(&mut self, [start, span]: [f64; 2], [front, back]: [f64; 2], [y, height]: [f64; 2], color: Rgb) {
        let end = start + span;
        let [back_start, back_end, front_end, front_start] = [[start, back], [end, back], [end, front], [start, front]];
        let ([nx, ny], [dx, dy]) = (self.edge.normal, self.edge.direction);
        let [out, along] = self.normals();
        let span = [y, y + height];
        self.face([back_start, back_end], span, out, color);
        self.face([front_end, front_start], span, [-nx, 0.0, ny], color);
        self.face([back_end, front_end], span, along, color);
        self.face([front_start, back_start], span, [-dx, 0.0, dy], color);
        self.quad([back_start, back_end, front_end, front_start].map(|[along, out]| [along, out, y + height]), UP, color, FACADE);
    }

    /// Угловая башня с куполом, возвращает высоту её верха.
    fn add_corner_turret(&mut self) -> f64 {
        const DOMES: [Rgb; 4] = [[96.0, 112.0, 104.0], [104.0, 106.0, 110.0], [88.0, 92.0, 98.0], [112.0, 86.0, 74.0]];
        let (shape, origin) = (self.shape, self.walls.origin);
        let middle = corner_turret_center(&shape.rings[self.edge.ring], self.edge.number);
        let (low, high) = (self.grid.first_floor + self.grid.floor_height, shape.eave + 3.2);
        let octagon: [[f64; 2]; 8] = std::array::from_fn(|k| {
            let angle = (k as f64 * PI) / 4.0 + 0.39;
            [middle[0] + cos(angle) * CORNER_TURRET_RADIUS, middle[1] + sin(angle) * CORNER_TURRET_RADIUS]
        });
        for i in 0..8 {
            self.walls.add_piece(self.mesh, [octagon[i], octagon[(i + 1) % 8]], [low, high], 7, [25.0, 25.0]);
        }
        let center = [middle[0] - origin[0], middle[1] - origin[1]];
        let scaled =
            |scale: f64| octagon.map(|point| [0, 1].map(|axis| center[axis] + (point[axis] - origin[axis] - center[axis]) * scale));
        self.add_turret_foot(center, scaled(1.045), scaled(0.97), low);
        let color = *pick_at(&DOMES, shape.house.roll(62.0));
        let roll = shape.house.roll(63.0);
        let mut dome = |scale: f64, span: [f64; 2], form: DomeShape| add_dome(self.mesh, &scaled(scale), span, form, color, METAL, 255.0);
        if roll < 0.45 {
            dome(1.12, [high, 3.1], DomeShape::Round);
            dome(0.22, [high + 3.0, 3.6], DomeShape::Cone);
        } else if roll < 0.75 {
            dome(1.12, [high, 6.5], DomeShape::Cone);
        } else {
            dome(0.86, [high, 5.6], DomeShape::Onion);
        }
        high + 7.0
    }

    /// Пояс под башней и воронка от него к стене. Точки уже от угла плитки.
    fn add_turret_foot(&mut self, center: [f64; 2], outer: [[f64; 2]; 8], inner: [[f64; 2]; 8], floor: f64) {
        let corbel = self.shape.color.map(|channel| channel * 0.5 + 98.0);
        let shade = self.shape.color.map(|channel| channel * 0.9);
        let (low, high) = (floor - 0.2, floor + 0.1);
        for i in 0..8 {
            let (a, b) = (outer[i], outer[(i + 1) % 8]);
            let (x, y) = ((a[0] + b[0]) / 2.0 - center[0], (a[1] + b[1]) / 2.0 - center[1]);
            let distance = length2(x, y);
            let (nx, nz) = (x / distance, -y / distance);
            let mut quad = |corners: [([f64; 2], f64); 4], normal: [f64; 3], color: Rgb| {
                let [a, b, c, d] = corners.map(|([x, y], height)| self.mesh.add_vertex([x, height, -y], FACADE, normal, color, [0.0; 2]));
                self.mesh.add_quad(a, b, c, d);
            };
            quad([(a, low), (b, low), (b, high), (a, high)], [nx, 0.0, nz], corbel);
            quad([(a, high), (b, high), (inner[(i + 1) % 8], high), (inner[i], high)], UP, corbel);
            let tip = (center, low - 1.5);
            quad([tip, (a, low), (b, low), tip], [nx * 0.6, -0.8, nz * 0.6], shade);
        }
    }
}
