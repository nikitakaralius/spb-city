use std::f64::consts::{FRAC_PI_2, PI};

use shared::city::hash01;
use shared::geometry::Rgb;
use shared::js::{atan2, cos, or, round, sin};
use shared::math::length2;

use super::site::{Side, Site};
use crate::geometry::houses::{Front, street_front};
use crate::geometry::{TileBox, add_box};
use crate::tiles::TileMeshBuilder;

const IRON: Rgb = [26.0, 30.0, 30.0];
const METAL: i16 = 9;

/// Распахнутые кованые ворота в арках домов.
pub(super) fn add_arch_gates(solids: &mut TileMeshBuilder, site: &Site<'_>) {
    for house in site.plan.buildings_in(site.tile).map(|number| site.plan.house(number)) {
        if !matches!(house.style(), 0 | 1 | 6) || house.arches().is_empty() {
            continue;
        }
        let outline = house.outline();
        for arch in house.arches().iter().filter(|arch| arch.edge < outline.len()) {
            let wall = Side::of(&outline, arch.edge);
            let [x, y] = wall.from;
            let is_shut = hash01(round(x + arch.offset), round(y)) > 0.62;
            if wall.length <= 3.0 || is_shut || street_front(&outline, arch.edge, &site.segments) == Front::Blind {
                continue;
            }
            if leads_into_yard(site, &wall, wall.point(arch.offset)) {
                let half_width = if arch.is_narrow { 1.2 } else { 1.8 } - 0.08;
                add_gate(solids, site, &wall, arch.offset, half_width);
            }
        }
    }
}

/// Начинается ли здесь проезд, идущий поперёк стены.
fn leads_into_yard(site: &Site<'_>, wall: &Side, [x, y]: [f64; 2]) -> bool {
    let [dx, dy] = wall.direction;
    let faces_arch = |from: [f64; 2], to: [f64; 2]| {
        let (ux, uy) = (to[0] - from[0], to[1] - from[1]);
        length2(from[0] - x, from[1] - y) < 2.5 && (-ux * dy + uy * dx) / or(length2(ux, uy), 1.0) > 0.95
    };
    site.plan.passages_in(site.tile).any(|passage| {
        let path = passage.path.as_chunks::<2>().0;
        let last = path.len() - 1;
        faces_arch(path[0], path[1]) || faces_arch(path[last], path[last - 1])
    })
}

/// Две створки: по две перекладины и прутья выше к середине.
fn add_gate(solids: &mut TileMeshBuilder, site: &Site<'_>, wall: &Side, offset: f64, half_width: f64) {
    const BARS: u32 = 6;
    let leaf = half_width - 0.1;
    for side in [-1.0, 1.0] {
        let place = wall.point(offset + side * half_width);
        let hinge = [place[0] - site.origin[0], place[1] - site.origin[1]];
        if !site.is_in_tile([hinge[0] + site.origin[0], hinge[1] + site.origin[1]]) {
            continue;
        }
        let angle = atan2(wall.direction[1], wall.direction[0]) + FRAC_PI_2 + side * 0.3;
        let (cos, sin) = (cos(angle), sin(angle));
        let mut add_bar = |along: f64, base_y: f64, half: [f64; 2], height: f64| {
            let center = [hinge[0] + cos * along, hinge[1] + sin * along];
            add_box(solids, &TileBox { center, base_y, angle, half, height, color: IRON, material: METAL });
        };
        for rail in [0.35, 2.3] {
            add_bar(leaf / 2.0 + 0.5, rail, [leaf / 2.0, 0.02], 0.05);
        }
        for k in (0..=BARS).map(f64::from) {
            let rise = 0.3 * shared::js::sin(((k / f64::from(BARS)) * PI) / 2.0);
            add_bar(0.5 + (leaf * k) / f64::from(BARS), 0.2, [0.014, 0.014], 2.2 + rise);
        }
    }
}
