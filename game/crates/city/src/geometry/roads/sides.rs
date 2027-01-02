use shared::city::is_on_extra_deck;
use shared::geometry::Rgb;
use shared::math::length2;

use super::crossings::{RoadsideHit, probe_crossings};
use super::deck::Node;
use super::{ASPHALT, Cover, Paint, Segment};
use crate::tiles::TileMeshBuilder;

/// Ограда моста.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RailingStyle {
    pub color: Rgb,
    /// Номер узора, -1: каменный парапет.
    pub pattern: f64,
}

/// Какая ограда у мостов в этом месте.
pub fn railing_style_at(x: f64, y: f64) -> RailingStyle {
    const ZONES: [([f64; 2], f64, RailingStyle); 6] = [
        ([583.0, -430.0], 30.0, RailingStyle { color: [156.0, 128.0, 116.0], pattern: -1.0 }),
        ([-385.0, -820.0], 62.0, RailingStyle { color: [18.0, 74.0, 150.0], pattern: 1.0 }),
        ([-27.0, -670.0], 42.0, RailingStyle { color: [72.0, 14.0, 18.0], pattern: 1.0 }),
        ([215.0, -317.0], 40.0, RailingStyle { color: [20.0, 40.0, 34.0], pattern: 1.0 }),
        ([195.0, 112.0], 34.0, RailingStyle { color: [24.0, 46.0, 38.0], pattern: 0.0 }),
        ([1538.0, -646.0], 50.0, RailingStyle { color: [70.0, 92.0, 80.0], pattern: 0.0 }),
    ];
    let zone = ZONES.iter().find(|([zone_x, zone_y], reach, _)| (x - zone_x).abs() < *reach && (y - zone_y).abs() < *reach);
    zone.map_or(RailingStyle { color: [40.0, 46.0, 44.0], pattern: 0.0 }, |&(_, _, style)| style)
}

/// Четырёхугольник, лицом к нужной стороне дороги.
fn add_face(mesh: &mut TileMeshBuilder, [a, b, c, d]: [u32; 4], is_flipped: bool) {
    if is_flipped { mesh.add_quad(b, a, d, c) } else { mesh.add_quad(a, b, c, d) }
}

fn add_both_sides(mesh: &mut TileMeshBuilder, corners: [u32; 4]) {
    add_face(mesh, corners, false);
    add_face(mesh, corners, true);
}

/// Тротуар с бордюром, боковая грань и перила по обоим краям.
pub(super) fn add_roadsides(mesh: &mut TileMeshBuilder, segment: &Segment<'_>, ends: [bool; 2]) {
    let deck = segment.deck;
    let road = deck.road;
    let sides: &[f64] = match road.nevsky_half > 0 {
        _ if road.track_lift != 0.0 || road.is_extra_deck => &[],
        true if road.is_bridge => &[-1.0],
        true => &[],
        false => &[-1.0, 1.0],
    };
    for &side in sides {
        let probe = |at: Node, offset: f64| -> RoadsideHit {
            let place = [at.x + at.normal[0] * offset * side, at.y + at.normal[1] * offset * side, at.z];
            probe_crossings(road, &segment.nearby, place, at.normal.map(|v| v * side), segment.direction)
        };
        let runs = segment.runs(|at| {
            if segment.nearby.is_empty() {
                return Cover::Open;
            }
            let hit = probe(at, deck.outer_half);
            let is_road = if deck.is_footway {
                probe(at, 0.0).is_on_carriageway
            } else {
                hit.is_near_parallel || probe(at, deck.half_width + deck.sidewalk * 0.5).is_on_carriageway
            };
            match hit.is_on_pavement {
                _ if is_road => Cover::Road,
                true => Cover::Pavement,
                false => Cover::Open,
            }
        });
        for (start, end, cover) in runs {
            add_roadside(mesh, segment, ends, side, [start, end], cover);
        }
    }
}

fn add_roadside(mesh: &mut TileMeshBuilder, segment: &Segment<'_>, ends: [bool; 2], side: f64, run: [Node; 2], mut cover: Cover) {
    let deck = segment.deck;
    let [start, end] = run;
    if cover == Cover::Open && deck.is_water_bridge {
        let middle = |a: f64, b: f64, n: f64, m: f64| (a + b) / 2.0 + ((n + m) / 2.0) * deck.outer_half * side;
        let x = middle(start.x, end.x, start.normal[0], end.normal[0]);
        let y = middle(start.y, end.y, start.normal[1], end.normal[1]);
        if is_on_extra_deck(x, y, 1.2) {
            cover = Cover::Pavement;
        }
    }
    let is_flat = cover == Cover::Road;
    let reach = if deck.road.is_bridge { 0.9 } else { 1.7 };
    let edge = if is_flat { deck.outer_half + reach } else { deck.outer_half };
    if is_flat && !deck.is_footway {
        let strip = if side > 0.0 { [deck.half_width - 0.05, edge] } else { [-edge, -deck.half_width + 0.05] };
        segment.add_strip(mesh, run, strip, 0.045, 0, ASPHALT);
    } else if deck.sidewalk != 0.0 {
        add_sidewalk(mesh, segment, ends, side, run);
    }
    if deck.is_footway && is_flat {
        return;
    }
    let [nx, ny] = segment.from.normal;
    let outward = [nx * side, 0.0, -ny * side];
    let paint = if is_flat {
        Paint { material: 0, normal: segment.up, color: ASPHALT }
    } else {
        Paint { material: deck.underside_material, normal: outward, color: deck.color }
    };
    let rim = if is_flat { 0.045 } else { 0.22 };
    let corners = [
        (start, deck.girder_bottom(start), deck.girder_bottom(start)),
        (end, deck.girder_bottom(end), deck.girder_bottom(end)),
        (end, end.z + rim, end.z),
        (start, start.z + rim, start.z),
    ];
    let face = corners.map(|(node, height, v)| {
        segment.vertex(mesh, node, edge * side, height, paint, [node.along, if is_flat { edge * side } else { v }])
    });
    add_face(mesh, face, side > 0.0);
    if cover == Cover::Open {
        add_railing(mesh, segment, run, side, paint.normal);
    }
}

fn add_sidewalk(mesh: &mut TileMeshBuilder, segment: &Segment<'_>, ends: [bool; 2], side: f64, [start, end]: [Node; 2]) {
    let deck = segment.deck;
    let (half, outer) = (deck.half_width, deck.outer_half);
    let [dx, dy] = segment.direction;
    let has_caps = [start.along > segment.from.along + 0.05 || ends[0], end.along < segment.to.along - 0.05 || ends[1]];
    for (node, facing) in [(start, -1.0), (end, 1.0)].into_iter().zip(has_caps).filter_map(|(cap, is_open)| is_open.then_some(cap)) {
        let paint = Paint { material: 2, normal: [dx * facing, 0.0, -dy * facing], color: deck.color };
        let corners = [(half, -0.2), (outer, -0.2), (outer, 0.2), (half, 0.2)];
        let cap = corners.map(|(offset, lift)| segment.vertex(mesh, node, offset * side, node.z + lift, paint, [offset, lift]));
        add_both_sides(mesh, cap);
    }
    let strip = if side > 0.0 { [half, outer] } else { [-outer, -half] };
    segment.add_strip(mesh, [start, end], strip, 0.2, 2, [150.0, 146.0, 140.0]);
    let paint = Paint { material: 2, normal: [-start.normal[0] * side, 0.0, start.normal[1] * side], color: deck.color };
    let curb = [(start, 0.05, 0.0), (end, 0.05, 0.0), (end, 0.2, 0.15), (start, 0.2, 0.15)]
        .map(|(node, lift, v)| segment.vertex(mesh, node, half * side, node.z + lift, paint, [node.along, v]));
    add_face(mesh, curb, side <= 0.0);
}

/// Перила или каменный парапет по краю моста.
fn add_railing(mesh: &mut TileMeshBuilder, segment: &Segment<'_>, [start, end]: [Node; 2], side: f64, outward: [f64; 3]) {
    let deck = segment.deck;
    let road = deck.road;
    let [x, y] = road.first_point();
    if !road.is_bridge || (deck.is_footway && length2(x - 501.0, y + 757.0) < 4.0) {
        return;
    }
    const LIFT: f64 = 0.2;
    let is_ornate = deck.is_footway || deck.is_water_bridge;
    let height = if is_ornate { 1.1 } else { 0.9 };
    let style = railing_style_at((start.x + end.x) / 2.0, (start.y + end.y) / 2.0);
    let is_parapet = style.pattern < 0.0;
    let (material, color) = if is_parapet {
        (2, style.color)
    } else if is_ornate && deck.is_central {
        (10, if road.nevsky_half > 0 { [98.0, 106.0, 108.0] } else { style.color })
    } else {
        (9, [170.0, 168.0, 162.0])
    };
    let add_wall = |mesh: &mut TileMeshBuilder, offset: f64, paint: Paint, v: f64| {
        [(start, 0.0), (end, 0.0), (end, height), (start, height)]
            .map(|(node, lift)| segment.vertex(mesh, node, offset * side, node.z + LIFT + lift, paint, [node.along, v + lift]))
    };
    let v = if material == 10 { style.pattern * 2.0 } else { 0.0 };
    let rail = add_wall(mesh, deck.outer_half - 0.1, Paint { material, normal: outward, color }, v);
    if is_parapet {
        let paint = Paint { material: 2, normal: segment.up, color };
        let corners = [(start, 0.1, 0.0), (end, 0.1, 0.0), (end, 0.5, 0.4), (start, 0.5, 0.4)];
        let top = corners.map(|(node, inset, v)| {
            segment.vertex(mesh, node, (deck.outer_half - inset) * side, node.z + LIFT + height, paint, [node.along, v])
        });
        let back = Paint { material: 2, normal: [-outward[0], 0.0, -outward[2]], color };
        let back = add_wall(mesh, deck.outer_half - 0.5, back, 0.0);
        add_both_sides(mesh, top);
        add_both_sides(mesh, back);
    }
    add_both_sides(mesh, rail);
}

/// Бетонные бортики вдоль отрезка номер `i`.
pub(super) fn add_curbs(mesh: &mut TileMeshBuilder, segment: &Segment<'_>, i: f64) {
    const HEIGHT: f64 = 0.75;
    let deck = segment.deck;
    for curb in &deck.road.curbs {
        if i + 1.0 <= curb.from || i >= curb.to {
            continue;
        }
        let side = curb.side;
        let start = segment.at((curb.from - i).max(0.0));
        let end = segment.at((curb.to - i).min(1.0));
        let (outer, inner) = ((deck.half_width + 0.2) * side, deck.half_width * side);
        let mut add = |corners: [(Node, f64, f64); 4], normal: [f64; 3]| {
            let paint = Paint { material: 2, normal, color: deck.color };
            let face = corners.map(|(node, offset, lift)| segment.vertex(mesh, node, offset, node.z + lift, paint, [node.along, lift]));
            add_face(mesh, face, side >= 0.0);
        };
        let [nx, ny] = start.normal;
        let [dx, dy] = segment.direction;
        add([(start, outer, -0.1), (end, outer, -0.1), (end, outer, HEIGHT), (start, outer, HEIGHT)], [nx * side, 0.0, -ny * side]);
        add([(start, outer, HEIGHT), (end, outer, HEIGHT), (end, inner, HEIGHT), (start, inner, HEIGHT)], segment.up);
        add([(end, inner, 0.0), (start, inner, 0.0), (start, inner, HEIGHT), (end, inner, HEIGHT)], [-nx * side, 0.0, ny * side]);
        if i <= curb.from {
            add([(start, inner, 0.0), (start, outer, 0.0), (start, outer, HEIGHT), (start, inner, HEIGHT)], [-dx, 0.0, dy]);
        }
        if i + 1.0 >= curb.to {
            add([(end, outer, 0.0), (end, inner, 0.0), (end, inner, HEIGHT), (end, outer, HEIGHT)], [dx, 0.0, -dy]);
        }
    }
}
