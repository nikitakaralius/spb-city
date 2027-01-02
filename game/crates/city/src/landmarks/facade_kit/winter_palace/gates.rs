use std::f64::consts::PI;

use shared::geometry::{
    GILT_COLOR, Medallion, MeshBuilder, Polygon, Rgb, SlabFaces, WallSlab, add_flat_polygon, add_medallion, add_wall_slab,
};
use shared::js::{self, cos, sin};

use super::layout::{Arch, FacadeLayout};
use super::{IRON_MATERIAL, WALL_DEPTH};
use crate::landmarks::facade_kit::{Capital, ColumnStyle, TRIM_WHITE, add_column};

const GATE_Z: f64 = WALL_DEPTH + 0.45;
const EAGLE_WING: [[f64; 2]; 12] = [
    [0.0, 0.1],
    [0.0, -0.55],
    [0.35, -0.75],
    [0.3, -0.2],
    [0.75, -0.35],
    [1.05, 0.1],
    [1.15, 0.7],
    [0.7, 0.5],
    [0.3, 0.5],
    [0.42, 1.0],
    [0.12, 1.05],
    [0.0, 0.8],
];

impl Arch {
    fn radius(self) -> f64 {
        self.width / 2.0
    }

    /// Левые ворота с калиткой.
    fn has_wicket(self) -> bool {
        self.x < -1.0
    }
}

/// Скруглённый верх проёма с белой каймой.
fn add_curve(builder: &mut MeshBuilder, arch: Arch) {
    const STEPS: u32 = 8;
    let (radius, soffit_z) = (arch.radius(), WALL_DEPTH + 0.02);
    let mut add = |corners: [([f64; 2], f64, f64); 4], normal: [f64; 3]| {
        let quad = corners.map(|([x, _], y, z)| builder.add_vertex([x, y, z], normal, 15.0, TRIM_WHITE, [x, y]));
        builder.add_quad(quad);
    };
    let facing = [0.0, 0.0, 1.0];
    for i in 0..STEPS {
        let angles = [i, i + 1].map(|step| f64::from(step) / f64::from(STEPS) * PI);
        let point = |angle: f64, radius_out: f64| [arch.x + cos(angle) * radius_out, arch.top - radius + sin(angle) * radius_out];
        let [from, to] = angles.map(|angle| point(angle, radius));
        let [rim_from, rim_to] = angles.map(|angle| point(angle, radius + 0.45));
        add([(from, from[1], soffit_z), (from, 9.1, soffit_z), (to, 9.1, soffit_z), (to, to[1], soffit_z)], facing);
        let inward = [-cos(angles[0]), -sin(angles[0]), 0.0];
        add([(from, from[1], 0.05), (from, from[1], soffit_z), (to, to[1], soffit_z), (to, to[1], 0.05)], inward);
        let rim_z = soffit_z + 0.2;
        add([(from, from[1], rim_z), (rim_from, rim_from[1], rim_z), (rim_to, rim_to[1], rim_z), (to, to[1], rim_z)], facing);
    }
}

/// Тёмная глубина проёма.
fn add_back(builder: &mut MeshBuilder, arch: Arch) {
    const DARKNESS: Rgb = [20.0, 22.0, 24.0];
    let (left, right) = (arch.x - arch.radius(), arch.x + arch.radius());
    let mut panel = |left: f64, right: f64, bottom: f64| {
        let outline = [[left, bottom], [right, bottom], [right, arch.top], [left, arch.top]];
        add_flat_polygon(builder, Polygon::new(&outline, 0.06, DARKNESS));
    };
    if arch.has_wicket() {
        panel(left, arch.x - 1.2, 0.0);
        panel(arch.x + 1.2, right, 0.0);
        panel(arch.x - 1.2, arch.x + 1.2, 3.0);
    } else {
        panel(left, right, 0.0);
    }
}

fn add_bars(builder: &mut MeshBuilder, arch: Arch) {
    const IRON: Rgb = [30.0, 32.0, 34.0];
    let radius = arch.radius();
    let door_bottom = if arch.has_wicket() { 3.3 } else { 0.15 };
    let mut slab = |x: f64, y: f64, width: f64, height: f64, out: f64| {
        let bar = WallSlab::new(x, y, width, height, GATE_Z - 0.04, GATE_Z + out, IRON);
        add_wall_slab(builder, bar.of(IRON_MATERIAL).showing(SlabFaces::FRONT_ONLY));
    };
    let mut offset = -radius + 0.2;
    while offset <= radius - 0.19 {
        let top = arch.top - radius + js::max(0.0, radius * radius - offset * offset).sqrt() - 0.7;
        let is_over_wicket = arch.has_wicket() && offset.abs() < 1.3;
        if is_over_wicket || top > 0.3 {
            let bottom = if is_over_wicket { door_bottom } else { 0.15 };
            slab(arch.x + offset, bottom, 0.08, js::max(0.2, top - bottom), 0.04);
        }
        offset += 0.42;
    }
    for y in [door_bottom, arch.top - radius - 0.2] {
        slab(arch.x, y, arch.width - 0.2, 0.14, 0.05);
    }
}

/// Золотой двуглавый орёл.
fn add_eagle(builder: &mut MeshBuilder, arch: Arch) {
    let (scale, drop) = if arch.x == 0.0 { (1.0, 2.4) } else { (0.8, 2.1) };
    let y = arch.top - drop;
    for side in [1.0, -1.0] {
        let mut wing = EAGLE_WING.map(|[px, py]| [arch.x + side * px * scale, y + py * scale]);
        if side < 0.0 {
            wing[1..].reverse();
        }
        add_flat_polygon(builder, Polygon::new(&wing, GATE_Z + 0.07, GILT_COLOR));
    }
    add_medallion(builder, [arch.x, y + 1.35 * scale, GATE_Z + 0.06], [0.25 * scale; 2], Medallion::GiltEmblem, 0.1, 10);
}

/// Трое ворот главного фасада.
pub fn add_gates(builder: &mut MeshBuilder, facade: &FacadeLayout) {
    for &arch in &facade.arches {
        add_curve(builder, arch);
        add_back(builder, arch);
        add_bars(builder, arch);
        add_eagle(builder, arch);
        add_medallion(builder, [arch.x, arch.top + 0.2, WALL_DEPTH + 0.25], [0.65, 0.55], Medallion::GiltEmblem, 0.1, 10);
        for side in [1.0, -1.0] {
            let style = ColumnStyle { color: TRIM_WHITE, capital: Capital::Gilt, sides: 5 };
            let x = arch.x + side * (arch.radius() + 0.28);
            add_column(builder, x, 0.0, WALL_DEPTH + 0.1, 0.24, arch.top - arch.radius(), style);
        }
    }
}
