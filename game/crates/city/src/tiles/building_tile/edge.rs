use shared::js::min;
use shared::math::length2;

use super::shape::{Shape, has_repainted_walls};
use crate::geometry::houses::{Ring, shopfront, street_front};
use crate::tiles::{CityPlan, RoadSegment};

/// Признаки стены, по ним её рисует шейдер.
pub(super) mod flags {
    pub const TURNS_LEFT: u32 = 1;
    pub const TURNS_RIGHT: u32 = 2;
    pub const SHOP_FRONT: u32 = 4;
    pub const SHOPS: u32 = 8;
    pub const YARD: u32 = 16;
    pub const NEW_BUILD: u32 = 32;
    pub const GILDED: u32 = 64;
    /// Закрыта соседом, а у домов с подъездами: стена со входом.
    pub const DOORS: u32 = 128;
}

/// Ребро дома: нормаль, стыки с соседними стенами и признаки для шейдера.
pub(super) struct Edge {
    pub ring: usize,
    pub number: usize,
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub width: f64,
    pub direction: [f64; 2],
    pub normal: [f64; 2],
    /// Проём арки и углы башни для шейдера, 0: их нет.
    pub arch: u32,
    pub flags: u32,
    pub is_shop_front: bool,
    /// Насколько наружу повёрнуты стены слева и справа.
    pub joints: [f64; 2],
    pub is_end_wall: bool,
}

/// Угол стыка двух стен, 0: угол внутренний или его нет.
fn joint_between([ax, ay]: [f64; 2], [bx, by]: [f64; 2]) -> f64 {
    let (length_a, length_b) = (shared::js::or(length2(ax, ay), 1.0), shared::js::or(length2(bx, by), 1.0));
    let cos = (ax * bx + ay * by) / length_a / length_b;
    let sin = (ax * by - ay * bx) / length_a / length_b;
    if sin > 0.02 { min(120.0, (sin / (1.0001 + cos)) * 60.0) } else { 0.0 }
}

impl Edge {
    /// `None`, если ребро короче пятнадцати сантиметров. `doorway`: проём арки.
    pub fn new(plan: &CityPlan, shape: &Shape<'_>, ring_number: usize, number: usize, doorway: u32, roads: &[RoadSegment]) -> Option<Self> {
        let ring: &Ring = &shape.rings[ring_number];
        let count = ring.len();
        let (next, previous) = ((number + 1) % count, (number + count - 1) % count);
        let (before, a, b, after) = (ring[previous], ring[number], ring[next], ring[(number + 2) % count]);
        let [dx, dy] = [b[0] - a[0], b[1] - a[1]];
        let width = length2(dx, dy);
        if width < 0.15 {
            return None;
        }
        let is_outer = ring_number == 0;
        let style = shape.base_style;
        let mut arch = doorway;
        if let Some(turret) = shape.turret_edge.filter(|_| is_outer) {
            arch += if number == turret { 8192 } else { 0 } + if number == (turret + 1) % count { 4096 } else { 0 };
        }
        let mut flags = 0;
        if (a[0] - before[0]) * dy - (a[1] - before[1]) * dx > 0.02 * width {
            flags |= flags::TURNS_LEFT;
        }
        if dx * (after[1] - b[1]) - dy * (after[0] - b[0]) > 0.02 * width {
            flags |= flags::TURNS_RIGHT;
        }
        let buildings = &plan.city.buildings;
        let house = shape.house;
        let is_covered = shape.is_edge_covered(ring_number, number);
        let is_open = is_outer && !is_covered;
        if is_open && shape.base < 3.0 && matches!(style, 0 | 1 | 3 | 4 | 6) {
            let front = shopfront(house, style, street_front(ring, number, roads));
            let allowed = if buildings.no_shops[house.number] { flags::SHOP_FRONT } else { flags::SHOP_FRONT | flags::SHOPS };
            flags |= u32::from(front.flags()) & allowed;
        }
        if is_open && style < 2 && has_repainted_walls(plan, house.number) {
            flags |= flags::SHOP_FRONT;
        }
        let is_shop_front = flags & flags::SHOP_FRONT != 0;
        if is_open && shape.base < 3.0 && (style == 6 || (style == 1 && !shape.is_new_build)) {
            if shape.style == 6 {
                flags &= !flags::SHOPS;
            }
            flags |= flags::SHOP_FRONT;
        }
        if is_covered {
            flags |= flags::DOORS;
        }
        let mut joints = [0.0; 2];
        if matches!(style, 0 | 1 | 6) {
            if !shape.is_edge_covered(ring_number, previous) {
                joints[0] = joint_between([a[0] - before[0], a[1] - before[1]], [dx, dy]);
            }
            if !shape.is_edge_covered(ring_number, next) {
                joints[1] = joint_between([dx, dy], [after[0] - b[0], after[1] - b[1]]);
            }
        }
        let is_main = is_outer && shape.main_edge == Some(number) && shape.base < 2.2;
        if is_main || (is_outer && shape.door_edges.contains(&number)) {
            flags |= flags::DOORS;
        }
        if !is_outer {
            flags |= flags::YARD;
        }
        if shape.is_new_build {
            flags |= flags::NEW_BUILD;
        }
        if shape.color[0] > 240.0 && shape.color[2] < 100.0 {
            flags |= flags::GILDED;
        }
        let is_end_wall = shape.oriented.as_ref().is_some_and(|size| {
            is_outer
                && flags & flags::DOORS == 0
                && width < 19.0
                && size.length > size.width * 1.9
                && width > size.width * 0.6
                && (dx * size.direction[0] + dy * size.direction[1]).abs() < width * 0.4
        });
        let (direction, normal) = ([dx / width, dy / width], [dy / width, -dx / width]);
        Some(Self { ring: ring_number, number, from: a, to: b, width, direction, normal, arch, flags, is_shop_front, joints, is_end_wall })
    }

    /// Точка в `along` метрах вдоль стены и в `out` метрах перед ней.
    pub fn point(&self, along: f64, out: f64) -> [f64; 2] {
        [0, 1].map(|axis| self.from[axis] + self.direction[axis] * along + self.normal[axis] * out)
    }

    pub fn is_outer(&self) -> bool {
        self.ring == 0
    }
}
