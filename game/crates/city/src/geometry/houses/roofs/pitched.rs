use std::ops::Range;

use indexmap::IndexMap;
use shared::geometry::Rgb;
use shared::js::{atan2, or, round};
use shared::math::length2;

use super::super::House;
use super::band::{Band, add_band};
use super::{Dormer, RoofItem, RoofParts, RoofPlan, add_flat_top, area_in_meters, shrink, without_slivers};
use crate::geometry::clip::{Operation, Path, Point, clip_paths};
use crate::tiles::TileMeshBuilder;

/// Во сколько раз числа в сетке плитки больше метров.
const GRAIN: f64 = 20.0;

/// Ребро контура.
#[derive(Clone, Copy, Debug)]
struct Eave {
    start: Point,
    end: Point,
    direction: [f64; 2],
    /// Здесь крыша упирается в глухую стену соседа.
    is_firewall: bool,
}

impl Eave {
    fn length(&self) -> f64 {
        length2((self.end.x - self.start.x) as f64, (self.end.y - self.start.y) as f64) / 100.0
    }
}

fn direction_of(ring: &[Point], i: usize) -> [f64; 2] {
    let (start, end) = (ring[i], ring[(i + 1) % ring.len()]);
    let (dx, dy) = ((end.x - start.x) as f64, (end.y - start.y) as f64);
    let length = or(length2(dx, dy), 1.0);
    [dx / length, dy / length]
}

/// Рёбра контура и выступы за глухие стены: с ними скаты не заворачивают на стену соседа.
fn read_eaves(ring: &[Point], firewalls: Option<&[bool]>, extensions: &mut Vec<Path>) -> Vec<Eave> {
    const REACH: f64 = 900.0;
    let count = ring.len();
    let is_firewall = |i: usize| firewalls.is_some_and(|walls| walls[i % count]);
    let dot = |a: [f64; 2], b: [f64; 2]| a[0] * b[0] + a[1] * b[1];
    let mut eaves = Vec::with_capacity(count);
    for i in 0..count {
        let (start, end) = (ring[i], ring[(i + 1) % count]);
        let direction = direction_of(ring, i);
        eaves.push(Eave { start, end, direction, is_firewall: is_firewall(i) });
        if !is_firewall(i) {
            continue;
        }
        let outward = [direction[1], -direction[0]];
        let before = direction_of(ring, (i + count - 1) % count);
        let after = direction_of(ring, (i + 1) % count);
        let start_out = if !is_firewall(i + count - 1) && dot(before, outward) > 0.6 { before } else { outward };
        let end_out = if !is_firewall(i + 1) && -dot(after, outward) > 0.6 { after.map(|v| -v) } else { outward };
        let moved = |from: Point, [x, y]: [f64; 2], distance: f64| [from.x as f64 + x * distance, from.y as f64 + y * distance];
        let inner = |from: Point| [from.x as f64 - outward[0] * 4.0, from.y as f64 - outward[1] * 4.0];
        let mut extend = |corners: [[f64; 2]; 4]| {
            extensions.push(corners.iter().map(|&[x, y]| Point::new(round(x) as i64, round(y) as i64)).collect());
        };
        extend([inner(start), moved(start, start_out, REACH), moved(end, end_out, REACH), inner(end)]);
        if is_firewall(i + 1) && direction[0] * after[1] - direction[1] * after[0] > 0.001 {
            let next_out = [after[1], -after[0]];
            let corner = [outward[0] + next_out[0], outward[1] + next_out[1]];
            extend([inner(end), moved(end, outward, REACH), moved(end, corner, REACH), moved(end, next_out, REACH)]);
        }
    }
    eaves
}

/// Скатная крыша старого дома с глухими стенами, трубами и слуховыми окнами.
pub(super) fn add_pitched_roof(
    mesh: &mut TileMeshBuilder,
    parts: &mut RoofParts,
    plan: &RoofPlan<'_>,
    paths: &[Path],
    style: u8,
    color: Rgb,
) {
    let RoofPlan { house, eave, .. } = *plan;
    let rise = house.roof_rise();
    let first_index = mesh.indices.len();
    let first_vertex = mesh.vertex_count();
    let area = area_in_meters(&paths[0]);
    let is_mansard = style == 0 && rise == 0.0 && eave > 12.0 && area > 160.0 && house.roll(143.0) < 0.12;
    let pitch = match style {
        _ if rise > 0.0 => (rise / 4.6).min(0.85),
        1 => 0.38,
        6 => 0.5,
        _ => 0.43 + house.roll(144.0) * 0.08,
    };
    let profile = if is_mansard {
        [[0.95, 2.1], [3.4, 3.0], [6.0, 3.6]]
    } else {
        [2.3, 4.4, 6.6].map(|inset| [inset, or(rise, 9.0).min(inset * pitch)])
    };
    let mut extensions = Vec::new();
    let eaves: Vec<Eave> = paths
        .iter()
        .enumerate()
        .flat_map(|(i, ring)| read_eaves(ring, plan.firewalls.and_then(|walls| walls.get(i)).map(Vec::as_slice), &mut extensions))
        .collect();
    let is_extended = !extensions.is_empty();
    let grown = if is_extended { clip_paths(Operation::Union, &[paths, &extensions].concat(), &[]) } else { paths.to_vec() };
    let mut lower = paths.to_vec();
    let mut low = 0.0;
    for [inset, high] in profile {
        let shrunk = shrink(&grown, inset);
        let inner = if is_extended { clip_paths(Operation::Intersection, &shrunk, paths) } else { shrunk.clone() };
        let inner = without_slivers(inner, 15000.0);
        if inner.is_empty() {
            break;
        }
        add_band(mesh, &lower, &shrunk, Band { low: eave + low, high: eave + high, color, material: 3, is_smooth: true });
        lower = inner;
        low = high;
    }
    let top = if low > 0.0 { lower.clone() } else { vec![] };
    add_flat_top(mesh, &lower, eave + low, 3, color, 255.0);
    mesh.set_alpha_from(first_vertex, 240);

    let surface = first_index..mesh.indices.len();
    if eaves.iter().any(|eave| eave.is_firewall) {
        add_firewalls(mesh, surface.clone(), &eaves, eave, plan.firewall_color);
    }
    if eave < 5.0 {
        return;
    }
    let mut details = Details { slopes: Slopes { mesh, surface }, parts, occupied: vec![], house };
    if area > 140.0 && style != 1 && eave > 8.0 {
        details.add_dormers(&eaves, is_mansard);
    }
    details.add_chimneys(&eaves, &top, area);
    if style == 0 && !top.is_empty() && eave > 8.0 && house.roll(140.0) < 0.5 {
        details.add_antenna(&top[0]);
    }
}

/// Закрывает торцы скатов вровень со стеной соседа.
fn add_firewalls(mesh: &mut TileMeshBuilder, surface: Range<usize>, eaves: &[Eave], eave: f64, color: Rgb) {
    let positions = mesh.positions();
    let place = |vertex: u32| [0, 2].map(|axis| positions[vertex as usize * 4 + axis]);
    // ребро, у которого только один треугольник, это край
    let mut borders: IndexMap<[[i16; 2]; 2], Option<[u32; 3]>> = IndexMap::new();
    for &[a, b, c] in mesh.indices[surface].as_chunks::<3>().0 {
        for [a, b, c] in [[a, b, c], [b, c, a], [c, a, b]] {
            let mut ends = [place(a), place(b)];
            ends.sort_unstable();
            borders.entry(ends).and_modify(|border| *border = None).or_insert(Some([a, b, c]));
        }
    }
    let at = |vertex: u32| [0, 1, 2].map(|axis| f64::from(positions[vertex as usize * 4 + axis]) / GRAIN);
    let borders: Vec<[[f64; 3]; 3]> = borders.into_values().flatten().map(|border| border.map(at)).collect();
    for [a, b, c] in borders {
        let is_on_wall = |wall: &Eave| {
            let [start_x, start_y] = wall.start.to_meters();
            let [dir_x, dir_y] = wall.direction;
            [a, b].iter().all(|point| {
                let (dx, dy) = (point[0] - start_x, -point[2] - start_y);
                let along = dx * dir_x + dy * dir_y;
                (dx * dir_y - dy * dir_x).abs() < 0.12 && along > -0.2 && along < wall.length() + 0.2
            })
        };
        if a[1].max(b[1]) < eave + 0.08 || !eaves.iter().filter(|eave| eave.is_firewall).any(is_on_wall) {
            continue;
        }
        let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
        let span = length2(dx, dz);
        if span < 0.05 {
            continue;
        }
        let side = if (c[0] - a[0]) * dz - (c[2] - a[2]) * dx > 0.0 { -1.0 } else { 1.0 };
        let normal = [(dz / span) * side, 0.0, (-dx / span) * side];
        let [a, b, c, d] = [(a, eave - 0.1), (b, eave - 0.1), (b, b[1]), (a, a[1])]
            .map(|(point, y)| mesh.add_vertex([point[0], y, point[2]], 9, normal, color, [0.0, 0.0]));
        mesh.add_quad(a, b, c, d);
    }
}

/// Готовые скаты: по ним узнаётся высота крыши в точке.
struct Slopes<'a> {
    mesh: &'a TileMeshBuilder,
    surface: Range<usize>,
}

impl Slopes<'_> {
    /// Высота крыши над точкой, мимо крыши -99.
    fn height_at(&self, [x, y]: [f64; 2]) -> f64 {
        let z = -y;
        let positions = self.mesh.positions();
        for triangle in self.mesh.indices[self.surface.clone()].as_chunks::<3>().0 {
            let corners = triangle.map(|vertex| {
                let at = &positions[vertex as usize * 4..];
                [f64::from(at[0]) / GRAIN, f64::from(at[1]), f64::from(at[2]) / GRAIN]
            });
            let [[ax, ay, az], [bx, by, bz], [cx, cy, cz]] = corners;
            let (bx, bz, cx, cz) = (bx - ax, bz - az, cx - ax, cz - az);
            let det = bx * cz - bz * cx;
            if det.abs() < 0.00001 {
                continue;
            }
            let b = ((x - ax) * cz - (z - az) * cx) / det;
            let c = ((z - az) * bx - (x - ax) * bz) / det;
            if b > -0.001 && c > -0.001 && b + c < 1.001 {
                return (ay + (by - ay) * b + (cy - ay) * c) / GRAIN;
            }
        }
        -99.0
    }
}

/// Расставляет по скатам окна, трубы и антенны, чтобы они не мешали друг другу.
struct Details<'a> {
    slopes: Slopes<'a>,
    parts: &'a mut RoofParts,
    occupied: Vec<[f64; 2]>,
    house: House<'a>,
}

impl Details<'_> {
    fn is_clear(&self, [x, y]: [f64; 2], radius: f64) -> bool {
        self.occupied.iter().all(|spot| length2(spot[0] - x, spot[1] - y) > radius)
    }

    fn add_dormers(&mut self, eaves: &[Eave], is_mansard: bool) {
        let (min_length, limit, setback) = if is_mansard { (6.0, 14, 0.3) } else { (11.0, 7, 1.5) };
        let mut count = 0;
        for (number, eave) in eaves.iter().enumerate() {
            let length = eave.length();
            if eave.is_firewall || length < min_length {
                continue;
            }
            let slots = if is_mansard { (length / 2.8).floor() } else { (length / 9.0).trunc().min(4.0) };
            let [dx, dy] = eave.direction;
            let (out_x, out_y) = (dy, -dx);
            for slot in 0..slots as usize {
                if count >= limit {
                    break;
                }
                if !is_mansard && self.house.roll((number * 10 + slot) as f64 + 90.0) > 0.4 {
                    continue;
                }
                let along = ((slot as f64 + 0.5) / slots) * length;
                let [start_x, start_y] = eave.start.to_meters();
                let (x, y) = (start_x + dx * along - out_x * setback, start_y + dy * along - out_y * setback);
                let roof = self.slopes.height_at([x, y]);
                let rises = |(side, ahead, rise): (f64, f64, f64)| {
                    self.slopes.height_at([x - out_x * ahead + dx * side, y - out_y * ahead + dy * side]) >= roof + rise
                };
                let is_level = |side: f64| (self.slopes.height_at([x + dx * side, y + dy * side]) - roof).abs() <= 0.3;
                let fits = roof > 0.0
                    && [(0.0, 2.6, 1.05), (0.8, 1.5, 0.5), (-0.8, 1.5, 0.5)].into_iter().all(rises)
                    && [0.6, -0.6].into_iter().all(is_level);
                if fits && self.is_clear([x, y], 2.4) {
                    self.occupied.push([x, y]);
                    self.parts.dormers.push(Dormer { at: [x, roof - 0.1, -y], angle: atan2(out_x, -out_y), is_antenna: false });
                    count += 1;
                }
            }
        }
    }

    /// Трубы у глухих стен, остальные вдоль верха крыши.
    fn add_chimneys(&mut self, eaves: &[Eave], top: &[Path], area: f64) {
        let mut budget = (1.0 + area / 130.0).trunc().min(9.0) as i32;
        for eave in eaves.iter().filter(|eave| eave.is_firewall) {
            let length = eave.length();
            if length < 7.0 || budget < 1 {
                continue;
            }
            let places: &[f64] = if length > 16.0 { &[0.3, 0.7] } else { &[0.5] };
            for share in places {
                let [x, y] = eave.start.to_meters();
                let [dx, dy] = eave.direction;
                self.add_chimney([x + dx * length * share - dy * 0.75, y + dy * length * share + dx * 0.75], eave.direction, 1);
                budget -= 1;
            }
        }
        if top.is_empty() {
            return;
        }
        for i in 0..budget.max(0) as usize {
            let salt = |base: f64| base + i as f64;
            let path = &top[i % top.len()];
            let number = (self.house.roll(salt(20.0)) * path.len() as f64) as usize;
            let (start, end) = (path[number], path[(number + 1) % path.len()]);
            let t = 0.15 + 0.7 * self.house.roll(salt(50.0));
            let (dx, dy) = ((end.x - start.x) as f64, (end.y - start.y) as f64);
            let length = or(length2(dx, dy), 1.0);
            let at = [(start.x as f64 + dx * t) / 100.0, (start.y as f64 + dy * t) / 100.0];
            self.add_chimney(at, [dx / length, dy / length], (self.house.roll(salt(80.0)) * 3.0) as u8);
        }
    }

    fn add_chimney(&mut self, [x, y]: [f64; 2], [dx, dy]: [f64; 2], kind: u8) {
        let half = if kind == 1 { 1.1 } else { 0.6 };
        let probes = [[half, 0.45], [-half, 0.45], [half, -0.45], [-half, -0.45], [0.0, 0.0]];
        let heights = probes.map(|[along, across]| self.slopes.height_at([x + dx * along - dy * across, y + dy * along + dx * across]));
        let (low, high) = heights.iter().fold((99.0, -99.0), |(low, high): (f64, f64), &v| (low.min(v), high.max(v)));
        if low >= 0.0 && high - low <= 1.2 && self.is_clear([x, y], 3.0) {
            self.occupied.push([x, y]);
            self.parts.items.push(RoofItem { at: [x, low - 0.15, -y], kind, angle: atan2(dy, dx) });
        }
    }

    fn add_antenna(&mut self, path: &[Point]) {
        let [x, y] = path[(self.house.roll(141.0) * path.len() as f64) as usize].to_meters();
        let roof = self.slopes.height_at([x, y]);
        if roof > 0.0 && self.is_clear([x, y], 1.2) {
            self.parts.dormers.push(Dormer { at: [x, roof - 0.1, -y], angle: self.house.roll(142.0) * 6.28, is_antenna: true });
        }
    }
}
