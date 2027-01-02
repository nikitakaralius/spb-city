use std::f64::consts::PI;

use shared::geometry::{MeshBuilder, Rgb};
use shared::js::{cos, hypot, max, or, round, sin};

const LOOP_STEPS: usize = 36;

/// Мёртвая петля вместо прямого отрезка между двумя опорными точками.
#[derive(Clone, Copy, Debug)]
pub struct CoasterLoop {
    /// Отрезок, на котором стоит петля.
    pub segment: usize,
    pub radius: f64,
}

/// Точка пути: место на карте, высота и угол внутри петли.
#[derive(Clone, Copy)]
struct TrackPoint {
    x: f64,
    y: f64,
    height: f64,
    /// Синус и косинус угла петли, вне петли 0 и 1.
    loop_sin: f64,
    loop_cos: f64,
}

impl TrackPoint {
    fn is_looping(&self) -> bool {
        self.loop_sin != 0.0 || self.loop_cos != 1.0
    }
}

/// Нормаль вбок и касательная.
#[derive(Clone, Copy)]
struct TrackFrame {
    normal: [f64; 2],
    tangent: [f64; 3],
}

struct Track {
    path: Vec<TrackPoint>,
    frames: Vec<TrackFrame>,
    loop_direction: [f64; 2],
}

/// Гладкая кривая через четыре точки.
fn catmull_rom([p0, p1, p2, p3]: [f64; 4], t: f64) -> f64 {
    0.5 * (2.0 * p1 + (p2 - p0) * t + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t * t + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t * t * t)
}

impl Track {
    fn new(knots: &[[f64; 3]], coaster_loop: Option<CoasterLoop>) -> Self {
        let path = sample_path(knots, coaster_loop);
        let loop_direction = coaster_loop.map_or([1.0, 0.0], |CoasterLoop { segment, .. }| {
            let (from, to) = (knots[segment], knots[(segment + 1) % knots.len()]);
            let direction = [to[0] - from[0], to[1] - from[1]];
            direction.map(|component| component / hypot(&direction))
        });
        let frames = track_frames(&path, loop_direction);
        Self { path, frames, loop_direction }
    }

    /// Точка рельса в сцене: сдвиг вбок и вверх от оси пути.
    fn rail_point(&self, index: usize, lateral: f64, lift: f64) -> [f64; 3] {
        let index = index % self.path.len();
        let point = self.path[index];
        let TrackFrame { normal: [normal_x, normal_y], tangent } = self.frames[index];
        let up = [normal_y * tangent[2], -normal_x * tangent[2], normal_x * tangent[1] - normal_y * tangent[0]];
        let is_upright = if point.is_looping() {
            up[2] * point.loop_cos + (up[0] * self.loop_direction[0] + up[1] * self.loop_direction[1]) * point.loop_sin > 0.0
        } else {
            up[2] >= 0.0
        };
        let sign = if is_upright { 1.0 } else { -1.0 };
        [
            point.x + normal_x * lateral + up[0] * lift * sign,
            point.height + up[2] * lift * sign,
            -(point.y + normal_y * lateral + up[1] * lift * sign),
        ]
    }

    /// Труба под рельсами, рельсы и распорки.
    fn add_rails(&self, mesh: &mut MeshBuilder, color: Rgb) {
        for i in 0..self.path.len() {
            for [lateral, lift, rail_radius] in [[0.0, -0.5, 0.3], [0.6, 0.0, 0.09], [-0.6, 0.0, 0.09]] {
                mesh.bar(self.rail_point(i, lateral, lift), self.rail_point(i + 1, lateral, lift), rail_radius, 17.0, color);
            }
            if i % 2 == 0 {
                let spine = self.rail_point(i, 0.0, -0.5);
                mesh.bar(self.rail_point(i, -0.6, 0.0), spine, 0.06, 17.0, color).bar(
                    spine,
                    self.rail_point(i, 0.6, 0.0),
                    0.06,
                    17.0,
                    color,
                );
            }
        }
    }

    fn has_track_below(&self, point: TrackPoint) -> bool {
        self.path.iter().any(|other| other.height < point.height - 2.0 && hypot(&[other.x - point.x, other.y - point.y]) < 1.8)
    }

    /// Опоры: высокие двуногие, низкие одной стойкой, под нижним витком не ставятся.
    fn add_supports(&self, mesh: &mut MeshBuilder, color: Rgb) {
        let outside_loop = self.path.iter().zip(&self.frames).filter(|(point, _)| point.loop_sin == 0.0);
        for (&point, frame) in outside_loop.skip(4).step_by(5) {
            if point.height < 3.0 || self.has_track_below(point) {
                continue;
            }
            let [normal_x, normal_y] = frame.normal;
            let top_z = point.height - 0.7;
            if top_z > 13.0 {
                for side in [1.0, -1.0] {
                    mesh.bar(
                        [point.x, top_z, -point.y],
                        [point.x + normal_x * side * top_z * 0.2, 0.0, -point.y - normal_y * side * top_z * 0.2],
                        0.3,
                        17.0,
                        color,
                    );
                }
            } else {
                mesh.bar([point.x, top_z, -point.y], [point.x, 0.0, -point.y], 0.24, 17.0, color);
            }
        }
    }

    fn add_loop_legs(&self, mesh: &mut MeshBuilder, color: Rgb) {
        let Some(loop_start) = self.path.iter().position(|point| point.loop_sin != 0.0) else { return };
        let loop_top = loop_start + LOOP_STEPS / 2;
        let [normal_x, normal_y] = self.frames[loop_top].normal;
        for leg in [loop_top - 6, loop_top + 6] {
            let point = self.path[leg];
            for side in [1.0, -1.0] {
                mesh.bar(
                    [point.x, point.height, -point.y],
                    [point.x + normal_x * side * 9.0, 0.0, -point.y - normal_y * side * 9.0],
                    0.32,
                    17.0,
                    color,
                );
            }
        }
    }
}

/// Частые точки замкнутого пути с мёртвой петлёй.
fn sample_path(knots: &[[f64; 3]], coaster_loop: Option<CoasterLoop>) -> Vec<TrackPoint> {
    let count = knots.len();
    let mut path = Vec::new();
    for i in 0..count {
        let [before, from, to, after] = [i + count - 1, i, i + 1, i + 2].map(|index| knots[index % count]);
        if let Some(CoasterLoop { segment, radius }) = coaster_loop
            && segment == i
        {
            let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
            let span = hypot(&[dx, dy]);
            for k in (0..LOOP_STEPS as u32).map(f64::from) {
                let angle = (k / 36.0) * PI * 2.0;
                let side_shift = (k / 36.0 - 0.5) * 2.4;
                let along = 0.5 + (sin(angle) * radius * 0.82) / span;
                path.push(TrackPoint {
                    x: from[0] + dx * along - (dy / span) * side_shift,
                    y: from[1] + dy * along + (dx / span) * side_shift,
                    height: from[2] + radius - cos(angle) * radius,
                    loop_sin: -sin(angle),
                    loop_cos: cos(angle),
                });
            }
            continue;
        }
        let steps = max(1.0, round(hypot(&[to[0] - from[0], to[1] - from[1], to[2] - from[2]]) / 2.5));
        for k in (0..steps as u32).map(f64::from) {
            let t = k / steps;
            let along = |axis: usize| catmull_rom([before[axis], from[axis], to[axis], after[axis]], t);
            let height = from[2] + (to[2] - from[2]) * t * t * (3.0 - 2.0 * t);
            path.push(TrackPoint { x: along(0), y: along(1), height, loop_sin: 0.0, loop_cos: 1.0 });
        }
    }
    path
}

fn track_frames(path: &[TrackPoint], loop_direction: [f64; 2]) -> Vec<TrackFrame> {
    let count = path.len();
    (0..count)
        .map(|i| {
            let previous = path[(i + count - 1) % count];
            let next = path[(i + 1) % count];
            let chord = [next.x - previous.x, next.y - previous.y, next.height - previous.height];
            let flat_length = or(hypot(&[chord[0], chord[1]]), 1.0);
            let chord_length = or(hypot(&chord), 1.0);
            let normal = if path[i].is_looping() {
                [loop_direction[1], -loop_direction[0]]
            } else {
                [-chord[1] / flat_length, chord[0] / flat_length]
            };
            TrackFrame { normal, tangent: chord.map(|component| component / chord_length) }
        })
        .collect()
}

/// Американские горки по опорным точкам пути: место на карте и высота.
pub fn add_roller_coaster(
    mesh: &mut MeshBuilder,
    knots: &[[f64; 3]],
    track_color: Rgb,
    support_color: Rgb,
    coaster_loop: Option<CoasterLoop>,
) {
    mesh.at(0.0, 0.0, 0.0);
    let track = Track::new(knots, coaster_loop);
    track.add_rails(mesh, track_color);
    track.add_supports(mesh, support_color);
    track.add_loop_legs(mesh, support_color);
}
