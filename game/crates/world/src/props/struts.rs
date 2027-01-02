//! Трёхгранные стержни и решётки из них.

use shared::geometry::PropMesh;
use shared::js;
use shared::math::length3;

type Point = [f64; 3];

fn cross(a: Point, b: Point) -> Point {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub(super) fn add_strut(mesh: &mut PropMesh, from: Point, to: Point, radius: f64, color: [f64; 4]) {
    let delta: Point = std::array::from_fn(|axis| to[axis] - from[axis]);
    let length = length3(delta[0], delta[1], delta[2]);
    let direction = delta.map(|part| part / length);
    let helper = if direction[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let side = cross(direction, helper);
    let side_length = length3(side[0], side[1], side[2]);
    let side = side.map(|part| part / side_length);
    let other_side = cross(direction, side);
    let edges: [[u32; 2]; 3] = std::array::from_fn(|edge| {
        let angle = edge as f64 * 2.0944;
        let (cos, sin) = (js::cos(angle), js::sin(angle));
        let normal: Point = std::array::from_fn(|axis| side[axis] * cos + other_side[axis] * sin);
        [from, to].map(|end| mesh.add_vertex(std::array::from_fn(|axis| end[axis] + normal[axis] * radius), normal, color))
    });
    for edge in 0..3 {
        let (a, b) = (edges[edge], edges[(edge + 1) % 3]);
        mesh.add_quad([a[0], b[0], b[1], a[1]]);
    }
}

/// Решётчатая башня между двумя квадратами.
pub(super) struct Lattice {
    pub bottom: [Point; 4],
    pub top: [Point; 4],
    /// Сколько поясов раскосов вблизи и издали.
    pub sections: [u32; 2],
    pub radius: f64,
    pub color: [f64; 4],
}

impl Lattice {
    pub fn draw(&self, mesh: &mut PropMesh, is_low_detail: bool) {
        let Self { bottom, top, radius, color, .. } = *self;
        let sections = self.sections[usize::from(is_low_detail)];
        let corners_at = |section: u32| -> [Point; 4] {
            let t = f64::from(section) / f64::from(sections);
            std::array::from_fn(|i| std::array::from_fn(|axis| bottom[i][axis] + (top[i][axis] - bottom[i][axis]) * t))
        };
        for (from, to) in bottom.into_iter().zip(top) {
            add_strut(mesh, from, to, if is_low_detail { radius * 2.2 } else { radius }, color);
        }
        for section in 0..sections {
            let (lower, upper) = (corners_at(section), corners_at(section + 1));
            let is_odd = section % 2 == 1;
            for side in 0..4 {
                let next = (side + 1) % 4;
                if is_low_detail && (side % 2 == 1 || is_odd) {
                    continue;
                }
                let (from, to) = if is_odd { (lower[side], upper[next]) } else { (lower[next], upper[side]) };
                add_strut(mesh, from, to, radius * if is_low_detail { 1.6 } else { 0.6 }, color);
            }
        }
    }
}

/// Углы горизонтального квадрата с этой серединой.
pub(super) fn square([x, y, z]: Point, half_size: f64) -> [Point; 4] {
    [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[sx, sz]: [f64; 2]| [x + sx * half_size, y, z + sz * half_size])
}
