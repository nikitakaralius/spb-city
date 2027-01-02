//! Юг города: самолёт в парке Авиаторов, линии электропередачи, бетонный забор.

use shared::geometry::{MeshBuilder, Rgb};
use shared::js::{atan2, cos, round, sin};
use shared::landmarks::LocalDetail;
use shared::landmarks::southern_details::{CONCRETE_FENCE, Pole, heavy_poles, light_poles};

use super::kit::*;

const PLANE: [f64; 2] = [-895.4, -7819.9];
const PLANE_TURN: f64 = 70.0;

/// Переводит места самолёта в оси постамента: он задран носом вверх.
struct Pitch {
    cos: f64,
    sin: f64,
}

impl Pitch {
    const HEIGHT: f64 = 8.7;

    fn place(&self, along: f64, up: f64, side: f64) -> [f64; 3] {
        [along * self.cos - up * self.sin, Self::HEIGHT + along * self.sin + up * self.cos, side]
    }

    fn ring(&self, along: f64, up: f64, side: f64, [rx, ry]: [f64; 2]) -> [f64; 5] {
        let [x, y, z] = self.place(along, up, side);
        [x, y, z, rx, ry]
    }

    /// Сдвиг поперёк крыла.
    fn lift(&self, thickness: f64) -> [f64; 3] {
        [-self.sin * thickness, self.cos * thickness, 0.0]
    }
}

const DARK_STEEL: Rgb = [112.0, 118.0, 124.0];

/// Плоская деталь из четырёх углов с торцами.
fn add_fin(mesh: &mut MeshBuilder, corners: [[f64; 3]; 4], offset: [f64; 3], color: Rgb) {
    let shift = |sign: f64| corners.map(|corner| [0, 1, 2].map(|axis| corner[axis] + sign * offset[axis]));
    let (front, back) = (shift(1.0), shift(-1.0));
    mesh.face(front, offset, PAINTED_METAL, color).face(back, offset.map(|part| -part), PAINTED_METAL, color);
    let center = [0, 1, 2].map(|axis| corners.iter().fold(0.0, |sum, corner| sum + corner[axis]) / 4.0);
    for i in 0..4 {
        let next = (i + 1) % 4;
        let outward = [0, 1, 2].map(|axis| (corners[i][axis] + corners[next][axis]) / 2.0 - center[axis]);
        mesh.face([front[i], front[next], back[next], back[i]], outward, PAINTED_METAL, DARK_STEEL);
    }
}

/// МиГ на постаменте.
fn build_plane(mesh: &mut MeshBuilder, [x, y]: [f64; 2]) {
    const CONCRETE: Rgb = [168.0, 164.0, 156.0];
    const SILVER: Rgb = [196.0, 201.0, 206.0];
    const BODY: [[f64; 3]; 8] = [
        [6.2, 0.02, 0.42],
        [5.6, 0.02, 0.55],
        [4.2, 0.03, 0.68],
        [2.0, 0.04, 0.75],
        [-1.0, 0.04, 0.8],
        [-3.6, 0.05, 0.78],
        [-5.4, 0.08, 0.66],
        [-6.3, 0.1, 0.56],
    ];
    const CANOPY: [[f64; 4]; 5] =
        [[3.9, 0.62, 0.05, 0.05], [3.3, 0.82, 0.34, 0.36], [2.4, 0.86, 0.36, 0.38], [1.2, 0.74, 0.2, 0.26], [-0.6, 0.7, 0.05, 0.05]];
    mesh.at(x, y, PLANE_TURN);
    let pitch = Pitch { cos: cos(0.44), sin: sin(0.44) };
    mesh.block(0.0, -0.4, 0.0, 7.6, 0.65, 4.6, GRANITE, [150.0, 146.0, 140.0])
        .block(0.0, 0.25, 0.0, 5.6, 0.4, 3.0, GRANITE, CONCRETE)
        .beam([-1.5, 0.6, 0.0], [0.25, Pitch::HEIGHT - 0.55, 0.0], [1.35, 0.8], [0.75, 0.34], GRANITE, CONCRETE)
        .solid(0.0, 0.0, 5.6, 3.0);
    let body = BODY.map(|[along, up, radius]| pitch.ring(along, up, 0.0, [radius, radius]));
    mesh.tube(&body, PAINTED_METAL, SILVER, tube_of(16, None));
    let intake = [6.3, 6.12].map(|along| pitch.ring(along, 0.02, 0.0, [0.33, 0.33]));
    mesh.tube(&intake, PAINTED_METAL, [26.0, 28.0, 30.0], tube_of(12, None));
    mesh.tube(&CANOPY.map(|[along, up, rx, ry]| pitch.ring(along, up, 0.0, [rx, ry])), GLASS, [52.0, 64.0, 74.0], tube_of(10, None));
    for side in [1.0, -1.0] {
        let nozzle = [pitch.ring(-5.9, 0.1, side * 0.32, [0.36, 0.36]), pitch.ring(-6.75, 0.12, side * 0.32, [0.33, 0.33])];
        mesh.tube(&nozzle, PAINTED_METAL, DARK_STEEL, tube_of(10, None));
    }
    let place = |corners: [[f64; 3]; 4]| corners.map(|[along, up, side]| pitch.place(along, up, side));
    for side in [1.0, -1.0] {
        let wing = [[2.7, 0.05, side * 0.6], [-1.7, 0.05, side * 0.6], [-4.6, -0.1, side * 4.5], [-3.1, -0.1, side * 4.5]];
        add_fin(mesh, place(wing), pitch.lift(0.055), SILVER);
        let tail = [[-3.9, 0.12, side * 0.5], [-5.6, 0.12, side * 0.5], [-7.1, 0.1, side * 2.55], [-6.3, 0.1, side * 2.55]];
        add_fin(mesh, place(tail), pitch.lift(0.04), SILVER);
        let fence = [[-0.6, 0.36, side * 2.2], [-2.6, 0.36, side * 2.2], [-2.6, 0.02, side * 2.2], [-0.6, 0.02, side * 2.2]];
        add_fin(mesh, place(fence), [0.0, 0.0, 0.02], DARK_STEEL);
    }
    let keel = [[-2.4, 0.7, 0.0], [-5.9, 0.6, 0.0], [-7.0, 3.0, 0.0], [-5.7, 3.0, 0.0]];
    add_fin(mesh, place(keel), [0.0, 0.0, 0.05], SILVER);
}

/// Опоры одного вида: высота, уровни поясов и где висят провода (вбок и по высоте).
struct LineKind {
    height: f64,
    levels: &'static [f64],
    mounts: &'static [[f64; 2]],
}

const HEAVY: LineKind = LineKind {
    height: 28.0,
    levels: &[0.0, 5.0, 9.5, 13.2, 16.0, 19.6, 23.2, 28.0],
    mounts: &[[-3.1, 16.4], [3.1, 16.4], [-4.9, 20.0], [4.9, 20.0], [-2.9, 23.6], [2.9, 23.6], [0.0, 28.2]],
};
const LIGHT: LineKind = LineKind {
    height: 25.0,
    levels: &[0.0, 5.0, 9.5, 13.2, 16.0, 20.0, 25.0],
    mounts: &[[-3.1, 16.4], [3.1, 16.4], [3.1, 20.4], [0.0, 25.2]],
};
const STEEL: Rgb = [132.0, 138.0, 142.0];

impl LineKind {
    fn half_width(&self, height: f64) -> f64 {
        if height < 16.0 { 2.3 - (1.75 * height) / 16.0 } else { 0.55 - (0.4 * (height - 16.0)) / (self.height - 16.0) }
    }

    fn add_pole(&self, mesh: &mut MeshBuilder, pole: Pole) {
        const CORNERS: [[f64; 2]; 4] = [[1.0, 1.0], [1.0, -1.0], [-1.0, -1.0], [-1.0, 1.0]];
        mesh.at(pole.x, pole.y, pole.angle * DEGREES_PER_RADIAN);
        let corner_at = |[x, z]: [f64; 2], height: f64, y: f64| {
            let half = self.half_width(height);
            [x * half, y, z * half]
        };
        for corner in CORNERS {
            mesh.block(corner[0] * 2.3, -0.3, corner[1] * 2.3, 0.7, 0.6, 0.7, GRANITE, [150.0, 148.0, 144.0]);
            mesh.bar(corner_at(corner, 0.0, 0.2), corner_at(corner, 16.0, 16.0), 0.085, PAINTED_METAL, STEEL).bar(
                corner_at(corner, 16.0, 16.0),
                corner_at(corner, self.height, self.height),
                0.06,
                PAINTED_METAL,
                STEEL,
            );
        }
        for (level, pair) in self.levels.windows(2).enumerate() {
            let [low, high] = [pair[0], pair[1]];
            let foot = low + if level > 0 { 0.0 } else { 0.3 };
            for i in 0..4 {
                let (corner, next) = (CORNERS[i], CORNERS[(i + 1) % 4]);
                mesh.bar(corner_at(corner, low, foot), corner_at(next, high, high), 0.04, PAINTED_METAL, STEEL);
                if level < 4 {
                    mesh.bar(corner_at(next, low, foot), corner_at(corner, high, high), 0.04, PAINTED_METAL, STEEL);
                }
            }
        }
        for &[offset, height] in self.mounts.iter().filter(|mount| mount[0] != 0.0) {
            self.add_arm(mesh, offset, height);
        }
    }

    fn add_arm(&self, mesh: &mut MeshBuilder, offset: f64, height: f64) {
        let half = self.half_width(height + 1.0);
        let side = if offset > 0.0 { 1.0 } else { -1.0 };
        for face in [1.0, -1.0] {
            let low = [face * half, height + 1.0, side * half];
            let high = [face * half * 0.9, height + 2.4, side * half * 0.9];
            mesh.bar(low, [0.0, height + 1.05, offset], 0.05, PAINTED_METAL, STEEL).bar(
                high,
                [0.0, height + 1.1, offset],
                0.035,
                PAINTED_METAL,
                STEEL,
            );
        }
        let insulator = [[0.05, 0.0], [0.13, 0.06], [0.13, 0.9], [0.04, 1.0]];
        add_turned(mesh, [0.0, height, offset], &insulator, PLASTER, [96.0, 66.0, 52.0], 6);
    }

    fn add_wires(&self, mesh: &mut MeshBuilder, from: Pole, to: Pole) {
        let span = distance([from.x, from.y], [to.x, to.y]);
        let sag = (span * span) / 9000.0;
        mesh.at(0.0, 0.0, 0.0);
        let mount = |pole: Pole, offset: f64, height: f64| {
            [pole.x + sin(pole.angle) * offset, height, -(pole.y - cos(pole.angle) * offset)]
        };
        for &[offset, height] in self.mounts {
            let (start, end) = (mount(from, offset, height), mount(to, offset, height));
            let mut previous = start;
            for i in 1..=8 {
                let t = f64::from(i) / 8.0;
                let mut point = [0, 1, 2].map(|axis| start[axis] + (end[axis] - start[axis]) * t);
                point[1] -= 4.0 * sag * t * (1.0 - t);
                mesh.bar(previous, point, 0.028, PAINTED_METAL, [70.0, 72.0, 74.0]);
                previous = point;
            }
        }
    }
}

/// Решётчатые опоры и провисшие провода.
fn build_power_lines(mesh: &mut MeshBuilder, _: [f64; 2]) {
    for (poles, kind) in [(heavy_poles(), HEAVY), (light_poles(), LIGHT)] {
        for (i, &pole) in poles.iter().enumerate() {
            kind.add_pole(mesh, pole);
            if let Some(&next) = poles.get(i + 1) {
                kind.add_wires(mesh, pole, next);
            }
        }
    }
}

/// Бетонный забор с ромбами.
fn build_concrete_fence(mesh: &mut MeshBuilder, _: [f64; 2]) {
    let [start, end] = CONCRETE_FENCE;
    let length = distance(start, end);
    let count = round(length / 3.0);
    let panel = length / count;
    let heading = atan2(end[1] - start[1], end[0] - start[0]) * DEGREES_PER_RADIAN;
    for i in 0..=count as i32 {
        let [x, y] = between(start, end, f64::from(i) / count);
        mesh.at(x, y, heading).block(0.0, -0.3, 0.0, 0.26, 2.9, 0.3, GRANITE, [146.0, 143.0, 137.0]);
        if f64::from(i) == count {
            break;
        }
        let shade = f64::from((i * 7) % 5 - 2) * 3.0;
        let color = [162.0 + shade, 159.0 + shade, 152.0 + shade];
        let (width, center) = (panel - 0.26, panel / 2.0);
        mesh.block(center, 0.08, 0.0, width, 2.3, 0.12, GRANITE, color).block(
            center,
            -0.25,
            0.0,
            width,
            0.4,
            0.34,
            GRANITE,
            [132.0, 129.0, 124.0],
        );
        for side in [1.0, -1.0] {
            for row in (0..3).map(f64::from) {
                for column in (0..4).map(f64::from) {
                    let middle = [center + ((column - 1.5) * width) / 4.2, 0.5 + row * 0.73];
                    add_diamond(mesh, middle, [width / 8.8, 0.33], side, color);
                }
            }
        }
    }
}

fn add_diamond(mesh: &mut MeshBuilder, [x, y]: [f64; 2], [half_width, half_height]: [f64; 2], side: f64, color: Rgb) {
    let z = side * 0.063;
    let apex = [x, y, z + side * 0.03];
    let rim = [[x + half_width, y, z], [x, y + half_height, z], [x - half_width, y, z], [x, y - half_height, z]];
    for i in 0..4 {
        let (corner, next) = (rim[i], rim[(i + 1) % 4]);
        let normal = [(corner[0] + next[0]) / 2.0 - x, (corner[1] + next[1]) / 2.0 - y, side * 0.6];
        let [a, b, c] = [apex, corner, next].map(|place| mesh.add_vertex(place, normal, GRANITE, color, [place[0], place[1]]));
        mesh.add_indices(&if side > 0.0 { [a, b, c] } else { [a, c, b] });
    }
}

pub fn details() -> [LocalDetail; 3] {
    let detail = |[x, y]: [f64; 2], radius, visible_from, build| LocalDetail { x, y, radius, visible_from, build };
    [
        detail(PLANE, 8.0, [260.0, 420.0, 600.0], build_plane),
        detail([-2680.0, -7040.0], 720.0, [250.0, 600.0, 1000.0], build_power_lines),
        detail([-2277.6, -7429.0], 84.0, [70.0, 140.0, 200.0], build_concrete_fence),
    ]
}

/// Стены опор, забора и постамента.
pub fn walls() -> Vec<[f64; 4]> {
    let [start, end] = CONCRETE_FENCE;
    let mut walls = vec![[start[0], start[1], end[0], end[1]]];
    let mut add_rectangle = |x: f64, y: f64, angle: f64, along: f64, across: f64| {
        let corners = [[along, across], [-along, across], [-along, -across], [along, -across]]
            .map(|[u, v]| [x + u * cos(angle) - v * sin(angle), y + u * sin(angle) + v * cos(angle)]);
        for i in 0..4 {
            let next = corners[(i + 1) % 4];
            walls.push([corners[i][0], corners[i][1], next[0], next[1]]);
        }
    };
    for pole in heavy_poles().into_iter().chain(light_poles()) {
        add_rectangle(pole.x, pole.y, pole.angle, 2.4, 2.4);
    }
    add_rectangle(PLANE[0], PLANE[1], PLANE_TURN / DEGREES_PER_RADIAN, 2.9, 1.6);
    walls
}
