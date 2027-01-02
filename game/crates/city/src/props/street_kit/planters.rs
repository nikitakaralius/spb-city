//! Вазоны, клумбы, чаши, кадки и цветочный ковёр.

use shared::js::{cos, max, round, sin};

use super::{FLOWERS, StreetKit};
use crate::props::mesh::{Coat, DetailedMesh, FINE, Mesh, SNOW, Vertex, fine, matte};
use crate::props::shapes::{Frame, Shapes, lift};

pub(super) const GREENS: [Coat; 3] = [matte(62.0, 98.0, 44.0), matte(78.0, 112.0, 50.0), matte(54.0, 88.0, 52.0)];
const SNOW_CAP: Coat = Coat { color: [226.0, 230.0, 238.0], material: SNOW };

fn green(index: usize) -> Coat {
    GREENS[index % 3].with_material(FINE)
}

fn flower(index: usize) -> Coat {
    FLOWERS[index].with_material(FINE)
}

impl<Solid: DetailedMesh, Ground: Mesh> StreetKit<'_, Solid, Ground> {
    /// Каменная ваза с цветами на постаменте.
    pub(super) fn vase(&mut self, frame: &Frame, z: f64, seed: f64) {
        let Frame { x, y, yaw, .. } = *frame;
        let first_green = (seed * 3.0) as usize;
        self.spots.vases.push([x, -y, z + 0.9, 0.55, seed]);
        let stone = if seed < 0.5 { matte(140.0, 96.0, 84.0) } else { matte(136.0, 134.0, 130.0) };
        self.solids.add_box([x, y, z], yaw, [0.42, 0.42], 0.3, stone);
        self.solids.tube([x, y, z + 0.3], [0.24, 0.15], 0.18, 10, stone);
        self.solids.tube([x, y, z + 0.48], [0.16, 0.56], 0.34, 12, stone);
        self.solids.cylinder([x, y, z + 0.82], [0.6, 0.6], 0.08, 12, stone);
        self.solids.foliage([x, y, z + 0.84], 0.42, 0.42, 7, seed, green(first_green));
        for i in 0..7_u8 {
            let step = f64::from(i);
            let angle = step * 0.898 + seed * 7.0;
            let at = [x + cos(angle) * 0.49, y + sin(angle) * 0.49, z + 0.74 + 0.06 * f64::from(i % 2)];
            self.solids.foliage(at, 0.13, 0.22, 4, seed + step, green(usize::from(i) + first_green));
        }
        for i in 0..7_u8 {
            let step = f64::from(i);
            let spread = ((step + 0.5) / 7.0).sqrt();
            let angle = step * 2.4 + seed * 9.0;
            let radius = spread * 0.5;
            let at = [x + cos(angle) * radius, y + sin(angle) * radius, z + 1.16 - 0.3 * spread * spread];
            let color = ((seed * 5.0 + f64::from(i % 2)) % 5.0) as usize;
            self.solids.foliage(at, 0.08, 0.1, 4, seed + step, flower(color));
        }
        self.solids.cylinder([x, y, z + 0.9], [0.5, 0.25], 0.2, 8, SNOW_CAP);
    }

    /// Прямоугольная клумба в каменном бортике.
    pub(super) fn flower_bed(&mut self, frame: &Frame, z: f64, seed: f64) {
        for along in [-1.1, 0.0, 1.1] {
            let [x, y] = frame.at(along, 0.0);
            self.spots.vases.push([x, -y, z + 0.44, 0.34, seed]);
        }
        let (center, yaw) = (frame.center(), frame.yaw);
        self.solids.add_box(lift(center, z), yaw, [1.7, 0.42], 0.42, matte(128.0, 124.0, 120.0));
        self.solids.add_box(lift(center, z + 0.42), yaw, [1.62, 0.34], 0.02, matte(62.0, 48.0, 36.0));
        for i in 0..9_u8 {
            let step = f64::from(i);
            let spot = frame.at(-1.44 + step * 0.36, 0.1 * sin(step * 3.0 + seed * 9.0));
            self.solids.foliage(lift(spot, z + 0.42), 0.23, 0.26, 5, seed + step, green(usize::from(i)));
            let color = ((seed * 5.0 + if i % 3 == 0 { 0.0 } else { 1.0 }) % 5.0) as usize;
            self.solids.foliage(lift(spot, z + 0.62), 0.13, 0.14, 4, seed * 3.0 + step, flower(color));
        }
        self.solids.add_box(lift(center, z + 0.42), yaw, [1.6, 0.32], 0.12, SNOW_CAP);
    }

    /// Круглая чаша с цветами.
    pub(super) fn flower_bowl(&mut self, frame: &Frame, z: f64, seed: f64) {
        let [x, y] = frame.center();
        for i in 0..5 {
            let step = f64::from(i);
            let (c, s) = (cos(step * 1.257), sin(step * 1.257));
            self.spots.vases.push([x + c * 0.52, -y - s * 0.52, z + 0.6, 0.5, (seed + step * 0.13) % 1.0]);
        }
        self.solids.tube([x, y, z], [0.4, 0.5], 0.14, 12, matte(132.0, 128.0, 124.0));
        self.solids.tube([x, y, z + 0.14], [0.42, 1.05], 0.42, 14, matte(142.0, 138.0, 132.0));
        self.solids.foliage([x, y, z + 0.5], 0.95, 0.42, 9, seed, green(0));
        for i in 0..13 {
            let step = f64::from(i);
            let spread = ((step + 0.5) / 13.0).sqrt();
            let angle = step * 2.4 + seed * 9.0;
            let at = [x + cos(angle) * spread * 0.95, y + sin(angle) * spread * 0.95, z + 0.82 - 0.34 * spread * spread];
            self.solids.foliage(at, 0.2, 0.2, 5, seed + step, flower(if i % 4 == 0 { 0 } else { 2 }));
        }
    }

    /// Кольцо белых цветов на земле.
    pub(super) fn flower_ring(&mut self, frame: &Frame, z: f64, seed: f64) {
        for i in 0..54_u8 {
            let step = f64::from(i);
            let angle = step * 0.1164 + seed;
            let radius = 2.45 + 0.17 * f64::from(i % 4);
            let at = [frame.x + cos(angle) * radius, frame.y + sin(angle) * radius, z + 0.02];
            self.solids.foliage(at, 0.11, 0.17, 4, seed + step, flower(3));
        }
    }

    /// Кадка с деревцем.
    pub(super) fn planter(&mut self, frame: &Frame, z: f64, seed: f64) {
        let center = frame.center();
        let tub = if seed < 0.5 { matte(92.0, 66.0, 46.0) } else { matte(60.0, 64.0, 66.0) };
        self.solids.add_box(lift(center, z), frame.yaw, [0.3, 0.3], 0.52, tub);
        self.solids.tube(lift(center, z + 0.5), [0.035, 0.03], 0.7, 5, matte(86.0, 66.0, 50.0));
        self.solids.foliage(lift(center, z + 1.05), 0.42, 0.8, 7, seed, matte(58.0, 92.0, 50.0));
    }

    /// Большой цветочный ковёр с узором: длина и ширина.
    pub fn flower_carpet(&mut self, [x, y, z]: [f64; 3], yaw: f64, [length, width]: [f64; 2]) {
        let frame = Frame::new([x, y], yaw);
        let (columns, rows) = (round(length / 0.9), round(width / 0.85));
        let half = [length / columns / 2.0, width / rows / 2.0];
        self.solids.add_box([x, y, z], yaw, [length / 2.0 + 0.25, width / 2.0 + 0.25], 0.16, matte(150.0, 146.0, 140.0));
        for i in 0..columns as u32 {
            for j in 0..rows as u32 {
                let along = (f64::from(i) + 0.5) / columns;
                let side = ((f64::from(j) + 0.5) / rows - 0.5) * 2.0;
                let coat = carpet_color(along, side);
                let petal = |offset: [f64; 2], lift: f64, shade: f64| {
                    let spot = frame.at((along - 0.5) * length + offset[0], side * width / 2.0 + offset[1]);
                    Vertex::new(spot, z + lift, [0.0, 1.0, 0.0], coat.shaded(shade))
                };
                self.solids.add_face(
                    [[-half[0], -half[1]], [half[0], -half[1]], [half[0], half[1]], [-half[0], half[1]]]
                        .map(|corner| petal(corner, 0.17, 0.5)),
                );
                for k in 0..5_u32 {
                    let jitter = f64::from((i * 31 + j * 17 + k * 13) % 23) / 23.0;
                    let row = match k {
                        0 | 2 => -0.5,
                        1 => -0.1,
                        _ => 0.45,
                    };
                    let flower = [
                        (f64::from(k % 3) - 1.0) * half[0] * 0.62 + (jitter - 0.5) * 0.12,
                        row * half[1] + (jitter * 7.0 % 1.0 - 0.5) * 0.14,
                    ];
                    let radius = 0.2 + 0.05 * jitter;
                    let center = self.solids.add_vertex(petal(flower, 0.4 + 0.1 * jitter, 1.08));
                    let petals = [0.0, 1.0, 2.0, 3.0].map(|k| {
                        let angle = k * 1.571 + jitter * 6.0;
                        self.solids.add_vertex(petal([flower[0] + cos(angle) * radius, flower[1] + sin(angle) * radius], 0.18, 0.72))
                    });
                    for k in 0..4 {
                        self.solids.add_triangle([petals[k], petals[(k + 1) % 4], center]);
                    }
                }
            }
        }
    }
}

/// Цвет цветов ковра: вдоль от 0 до 1, поперёк от -1 до 1.
fn carpet_color(along: f64, side: f64) -> Coat {
    const RED: Coat = fine(176.0, 30.0, 40.0);
    let band = along * 3.4 - side * side * 0.55;
    if along < 0.24 && side.abs() > 0.55 {
        fine(84.0, 30.0, 56.0)
    } else if along < 0.3 && side.abs() > 0.3 {
        flower(3)
    } else {
        [flower(2), RED, flower(2), flower(3), RED, flower(2)][max(0.0, (band * 1.9).trunc()) as usize % 6]
    }
}
