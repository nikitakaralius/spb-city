use std::f64::consts::PI;

use shared::city::{Passage, hash01};
use shared::geometry::Rgb;
use shared::js::{cos, max, min, or, sign, sin};
use shared::math::length2;

use super::site::Site;
use crate::tiles::TileMeshBuilder;

const VAULT: i16 = 14;
const ROADWAY: i16 = 0;
/// Пол арки чуть выше асфальта.
const FLOOR: f64 = 0.1;

/// Точка на оси арки. Поперечник у стены дома идёт вдоль неё.
#[derive(Clone, Copy)]
struct Station {
    at: [f64; 2],
    normal: [f64; 2],
    /// Арка упёрлась в дом раньше конца, проём надо обвести стеной.
    is_extended: bool,
}

/// Арка проезда: её срез одинаков по всей длине.
struct Vault<'a> {
    mesh: &'a mut TileMeshBuilder,
    /// Поперёк и вверх, слева направо.
    profile: Vec<[f64; 2]>,
    half_width: f64,
    color: Rgb,
}

/// Арки проездов сквозь дома: свод, пол и торцы.
pub(super) fn add_passages(mesh: &mut TileMeshBuilder, site: &Site<'_>) {
    for passage in site.plan.passages_in(site.tile) {
        if !site.is_in_tile([passage.path[0], passage.path[1]]) {
            continue;
        }
        let building = passage.arches[0].or(passage.arches[1]).map(|arch| arch.building);
        let mut height = if passage.width > 3.0 { 3.9 } else { 3.0 };
        if let Some(building) = building {
            let house = site.plan.house(building);
            height = max(2.2, min(height, house.top() - house.base() - 0.35));
        }
        let half_width = passage.width / 2.0;
        let stations = trace_axis(site, passage, half_width);
        let color = wall_color(site, building);
        let mut vault = Vault { mesh, profile: arch_profile(half_width, height), half_width, color };
        for pair in stations.windows(2) {
            vault.add_section([pair[0], pair[1]]);
        }
    }
}

/// Приглушённый цвет дома.
fn wall_color(site: &Site<'_>, building: Option<usize>) -> Rgb {
    const PLASTER: Rgb = [196.0, 176.0, 140.0];
    let Some(house) = building.map(|building| site.plan.house(building)) else { return PLASTER };
    let style = house.style();
    if matches!(style, 4 | 5 | 7 | 9) && house.tagged_wall_color().is_none() {
        return PLASTER;
    }
    let color = house.wall_color(if style == 10 { 6 } else { style }, hash01(house.number as f64, 1.0), house.is_new_build());
    [0, 1, 2].map(|i| color[i] * 0.62 + [72.0, 65.0, 52.0][i])
}

fn arch_profile(half_width: f64, height: f64) -> Vec<[f64; 2]> {
    const STEPS: u32 = 6;
    let vault = (0..=STEPS).map(|k| {
        let angle = PI * (1.0 - f64::from(k) / f64::from(STEPS));
        [cos(angle) * half_width, height - half_width * 0.55 + sin(angle) * half_width * 0.55]
    });
    [[-half_width, 0.0]].into_iter().chain(vault).chain([[half_width, 0.0]]).collect()
}

/// Ось арки, концы продлены до стены дома.
fn trace_axis(site: &Site<'_>, passage: &Passage, half_width: f64) -> Vec<Station> {
    let path = passage.path.as_chunks::<2>().0;
    let last = path.len() - 1;
    let direction = |from: usize, to: usize| {
        let (dx, dy) = (path[to][0] - path[from][0], path[to][1] - path[from][1]);
        let length = or(length2(dx, dy), 1.0);
        [dx / length, dy / length]
    };
    let station = |i: usize| {
        let (previous, next) = (i.saturating_sub(1), (i + 1).min(last));
        let (before, after) = (direction(previous, i), direction(i, next));
        let (sum_x, sum_y) = (before[0] + after[0], before[1] + after[1]);
        let sum_length = or(length2(sum_x, sum_y), 1.0);
        let (nx, ny) = (-sum_y / sum_length, sum_x / sum_length);
        let gate = match i {
            0 => passage.arches[0],
            _ if i == last => passage.arches[1],
            _ => None,
        };
        let to_tile = |[x, y]: [f64; 2]| [x - site.origin[0], y - site.origin[1]];
        if let Some(gate) = gate {
            let alignment = gate.wall[0] * nx + gate.wall[1] * ny;
            if alignment.abs() > 0.3 {
                let normal = gate.wall.map(|v| v * sign(alignment));
                return Station { at: to_tile(gate.at), normal, is_extended: false };
            }
        }
        let miter = if i > 0 && i < last { min(1.5, 2.0 / sum_length) } else { 1.0 };
        let normal = [nx * miter, ny * miter];
        if gate.is_none() && (i == 0 || i == last) {
            let inward = if i == 0 { 1.0 } else { -1.0 };
            let ahead = |[x, y]: [f64; 2], distance: f64| {
                [x + ((inward * sum_x) / sum_length) * distance, y + ((inward * sum_y) / sum_length) * distance]
            };
            let reach = min(4.0, length2(path[next][0] - path[previous][0], path[next][1] - path[previous][1]) - 0.6);
            let mut distance = 0.0;
            while distance < reach {
                let [x, y] = ahead(path[i], distance);
                let is_under_house = |offset: f64| site.is_in_house([x + nx * offset, y + ny * offset]);
                if [-half_width, 0.0, half_width].into_iter().all(is_under_house) {
                    return Station { at: to_tile(ahead([x, y], 0.35)), normal, is_extended: true };
                }
                distance += 0.25;
            }
        }
        Station { at: to_tile(path[i]), normal, is_extended: false }
    };
    (0..path.len()).map(station).collect()
}

impl Vault<'_> {
    fn vertex(&mut self, station: Station, offset: f64, height: f64, normal: [f64; 3], uv: [f64; 2]) -> u32 {
        let Station { at: [x, y], normal: [nx, ny], .. } = station;
        self.mesh.add_vertex([x + nx * offset, height, -(y + ny * offset)], VAULT, normal, self.color, uv)
    }

    /// Четырёхугольник, видный с обеих сторон.
    fn add_two_sided(&mut self, [a, b, c, d]: [u32; 4]) {
        self.mesh.add_quad(a, b, c, d);
        self.mesh.add_quad(b, a, d, c);
    }

    fn add_section(&mut self, ends: [Station; 2]) {
        let [[ax, ay], [bx, by]] = ends.map(|end| end.at);
        let length = length2(bx - ax, by - ay);
        if length < 0.3 {
            return;
        }
        let (dir_x, dir_y) = ((bx - ax) / length, (by - ay) / length);
        for k in 0..self.profile.len() - 1 {
            let ([u0, y0], [u1, y1]) = (self.profile[k], self.profile[k + 1]);
            let side = length2(u1 - u0, y1 - y0);
            let (out, up) = ((y1 - y0) / side, -(u1 - u0) / side);
            let normal = [-dir_y * out, up, -dir_x * out];
            let (low, high) = (k as f64, (k + 1) as f64);
            let face = [
                self.vertex(ends[0], u0, y0 + FLOOR, normal, [0.0, low]),
                self.vertex(ends[1], u0, y0 + FLOOR, normal, [length, low]),
                self.vertex(ends[1], u1, y1 + FLOOR, normal, [length, high]),
                self.vertex(ends[0], u1, y1 + FLOOR, normal, [0.0, high]),
            ];
            self.add_two_sided(face);
        }
        let half = self.half_width;
        let floor = [(ends[0], half), (ends[0], -half), (ends[1], -half), (ends[1], half)];
        let [a, b, c, d] = floor.map(|(Station { at: [x, y], normal: [nx, ny], .. }, offset)| {
            let at = [x + nx * offset, FLOOR, -(y + ny * offset)];
            self.mesh.add_vertex(at, ROADWAY, [0.0, 1.0, 0.0], [80.0, 80.0, 82.0], [0.0, 0.0])
        });
        self.mesh.add_quad(a, b, c, d);
        for (end, facing) in [(ends[0], 1.0), (ends[1], -1.0)] {
            if end.is_extended {
                self.add_end_wall(end, [facing * dir_x, 0.0, -facing * dir_y]);
            }
        }
    }

    /// Стена под сводом у продлённого конца.
    fn add_end_wall(&mut self, end: Station, normal: [f64; 3]) {
        for k in 1..self.profile.len() - 2 {
            let ([u0, y0], [u1, y1]) = (self.profile[k], self.profile[k + 1]);
            let face = [[u0, FLOOR], [u1, FLOOR], [u1, y1 + FLOOR], [u0, y0 + FLOOR]];
            let face = face.map(|[offset, height]| self.vertex(end, offset, height, normal, [offset, height]));
            self.add_two_sided(face);
        }
    }
}
