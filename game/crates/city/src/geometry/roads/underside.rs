use shared::city::is_pier_excluded;
use shared::geometry::Rgb;
use shared::js::or;
use shared::landmarks::nevsky_bridge as nevsky;
use shared::math::length2;

use super::{Paint, Segment, nevsky_roadside_width};
use crate::tiles::TileMeshBuilder;

/// Низ моста и его опоры.
pub(super) fn add_underside(mesh: &mut TileMeshBuilder, segment: &Segment<'_>, is_last: bool, [x, y]: [f64; 2], road_length: f64) {
    let Segment { deck, from, to, length, .. } = *segment;
    let road = deck.road;
    let is_nevsky = road.nevsky_half > 0;
    let is_plain = (road.is_dry && from.z < 4.35) || (is_nevsky && nevsky::to_local(x, y)[0] > -90.0);
    let color = if road.is_over_water && !is_plain { [151.0, 141.0, 137.0] } else { deck.color };
    let right = if is_nevsky { deck.half_width + nevsky_roadside_width(road, x, y) } else { deck.outer_half };
    let paint = Paint { material: deck.underside_material, normal: [0.0, -1.0, 0.0], color };
    let [a, b, c, d] = [(from, right), (to, right), (to, -deck.outer_half), (from, -deck.outer_half)]
        .map(|(node, offset)| segment.vertex(mesh, node, offset, deck.girder_bottom(node), paint, [node.along, offset]));
    mesh.add_quad(a, b, c, d);

    let piers: Vec<f64> = if is_nevsky {
        let (start, end) = (nevsky::to_local(from.x, from.y)[0], nevsky::to_local(to.x, to.y)[0]);
        nevsky::pier_stations().iter().map(|station| from.along + ((station - start) / or(end - start, 1.0)) * length).collect()
    } else {
        // у моста через воду на берегах опор нет
        let skipped = usize::from(road.is_over_water);
        let count = deck.arch_count as usize;
        (skipped..=count - skipped).map(|i| (road_length * i as f64) / deck.arch_count).collect()
    };
    let is_road_end = |number: usize| !is_nevsky && !road.is_over_water && number + 1 == piers.len() && is_last;
    for (number, &pier) in piers.iter().enumerate() {
        if pier < from.along || (pier >= to.along && !is_road_end(number)) {
            continue;
        }
        let t = (pier - from.along) / length;
        let (x, y) = (from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t);
        let top = from.z + (to.z - from.z) * t - 0.9;
        if deck.is_troitsky || is_pier_excluded(road, x, y) || (top < 1.5 && !road.is_over_water) {
            continue;
        }
        add_pier(mesh, segment, [x, y], top, color);
    }
}

/// Столб опоры: от какой высоты до какой, сдвиг низа и верха вдоль дороги, половина толщины.
struct Column {
    bottom: f64,
    top: f64,
    shifts: [f64; 2],
    half_length: f64,
}

/// Опора моста, прямая или раздвоенная кверху.
fn add_pier(mesh: &mut TileMeshBuilder, segment: &Segment<'_>, [x, y]: [f64; 2], top: f64, color: Rgb) {
    let Segment { deck, direction: [dx, dy], origin, .. } = *segment;
    let road = deck.road;
    let half_length = match road.is_over_water {
        _ if deck.is_stone => 1.1,
        true => 1.7,
        false => 0.7,
    };
    let half_width =
        if deck.is_water_bridge { deck.outer_half + 0.8 } else { (deck.outer_half * 0.6).min(if deck.is_stone { 4.6 } else { 4.0 }) };
    let base = if road.is_over_water { -4.0 } else { 0.0 };
    let is_forked = road.class > 0 && x > -5800.0 && x < -5535.0 && y > 4090.0 && y < 4606.0;
    let column = |bottom, top, shifts, half_length| Column { bottom, top, shifts, half_length };
    let columns = if is_forked {
        vec![column(base, 1.6, [0.0, 0.0], 2.4), column(1.5, top, [-1.2, -4.6], 0.75), column(1.5, top, [1.2, 4.6], 0.75)]
    } else {
        vec![column(base, top, [0.0, 0.0], half_length)]
    };
    let material = deck.underside_material;
    for Column { bottom, top, shifts, half_length } in columns.into_iter().filter(|column| column.top > column.bottom) {
        let corners = [[-half_length, -half_width], [half_length, -half_width], [half_length, half_width], [-half_length, half_width]].map(
            |[along, across]| {
                shifts.map(|shift| [x + dx * (along + shift) - dy * across - origin[0], y + dy * (along + shift) + dx * across - origin[1]])
            },
        );
        for i in 0..4 {
            let ([low, high], [next_low, next_high]) = (corners[i], corners[(i + 1) % 4]);
            let step = [next_low[0] - low[0], next_low[1] - low[1]];
            let width = length2(step[0], step[1]);
            let normal = [step[1] / width, 0.0, step[0] / width];
            let [a, b, c, d] = [(low, bottom, 0.0), (next_low, bottom, width), (next_high, top, width), (high, top, 0.0)]
                .map(|([x, y], height, u)| mesh.add_vertex([x, height, -y], material, normal, color, [u, height]));
            mesh.add_quad(a, b, c, d);
        }
        if is_forked && bottom == base {
            let [a, b, c, d] = corners.map(|[_, [x, y]]| mesh.add_vertex([x, top, -y], material, [0.0, 1.0, 0.0], color, [x, y]));
            mesh.add_quad(a, b, c, d);
        }
    }
}
