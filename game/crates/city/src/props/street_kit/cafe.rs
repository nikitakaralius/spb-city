//! Летнее кафе: столики под зонтами, ящики с цветами, гирлянда.

use std::f64::consts::PI;

use shared::js::{cos, sin};

use super::planters::GREENS;
use super::{IRON, StreetKit};
use crate::props::mesh::{Coat, DetailedMesh, FINE, GLOWING, Mesh, Vertex, fine, matte};
use crate::props::shapes::{Frame, Shapes, lift, turn};

/// Полосы зонтов и навесов.
pub(super) const UMBRELLAS: [[Coat; 2]; 4] = [
    [matte(196.0, 44.0, 40.0), matte(240.0, 234.0, 222.0)],
    [matte(34.0, 86.0, 66.0), matte(238.0, 232.0, 216.0)],
    [matte(236.0, 228.0, 208.0), matte(222.0, 210.0, 186.0)],
    [matte(36.0, 62.0, 112.0), matte(236.0, 234.0, 226.0)],
];
const IRON_FINE: Coat = IRON.with_material(FINE);

impl<Solid: DetailedMesh, Ground: Mesh> StreetKit<'_, Solid, Ground> {
    pub(super) fn cafe(&mut self, frame: &Frame, z: f64, seed: f64, tables: u32) {
        let yaw = frame.yaw;
        let umbrella = UMBRELLAS[(seed * 4.0) as usize].map(|coat| coat.with_material(FINE));
        let chair = if seed * 13.0 % 1.0 < 0.5 { fine(150.0, 96.0, 54.0) } else { fine(52.0, 58.0, 60.0) };
        let half_span = f64::from(tables) * 2.3 / 2.0;
        for i in 0..tables {
            let along = (f64::from(i) - (f64::from(tables) - 1.0) / 2.0) * 2.3;
            let roll = seed * f64::from(i + 3) * 7.0 % 1.0;
            let table = frame.at(along, 0.1);
            self.solids.cylinder(lift(table, z + 0.72), [0.36, 0.36], 0.03, 10, fine(226.0, 218.0, 204.0));
            self.solids.tube(lift(table, z), [0.03, 0.03], 0.72, 5, IRON_FINE);
            self.solids.tube(lift(table, z), [0.2, 0.05], 0.05, 6, IRON_FINE);
            self.chair(frame.at(along - 0.68, 0.1 + 0.1 * roll), z, yaw - PI / 2.0 + 0.3 * (roll - 0.5), chair);
            self.chair(frame.at(along + 0.68, 0.1 - 0.1 * roll), z, yaw + PI / 2.0 + 0.4 * (roll - 0.5), chair);
            if roll > 0.4 {
                self.chair(frame.at(along + 0.1, -0.62), z, yaw + 0.3 * roll, chair);
            }
            if roll < 0.7 {
                self.solids.add_details(|mesh| {
                    mesh.cylinder(frame.lift(along + 0.12, 0.18, z + 0.75), [0.04, 0.035], 0.1, 5, fine(240.0, 240.0, 236.0));
                    mesh.cylinder(frame.lift(along - 0.14, 0.0, z + 0.75), [0.03, 0.02], 0.2, 5, fine(70.0, 110.0, 70.0));
                });
            }
            self.solids.tube(lift(table, z), [0.025, 0.025], 2.55, 5, fine(210.0, 206.0, 196.0));
            self.umbrella(lift(table, z + 2.2), 1.28, 0.5, umbrella);
        }
        for side in [-1.0, 1.0] {
            self.cafe_planter(frame, z, seed, side, half_span + 0.25);
        }
        self.garland(frame, z, half_span + 0.25);
    }

    fn cafe_planter(&mut self, frame: &Frame, z: f64, seed: f64, side: f64, edge: f64) {
        let coat = if seed < 0.5 { fine(96.0, 70.0, 48.0) } else { fine(58.0, 62.0, 64.0) };
        self.solids.add_box(frame.lift(side * edge, 0.0, z), frame.yaw + PI / 2.0, [0.75, 0.16], 0.55, coat);
        for (i, k) in [-1.0, 0.0, 1.0].into_iter().enumerate() {
            let green = GREENS[(i + 3 + (seed * 9.0) as usize) % 3].with_material(FINE);
            self.solids.foliage(frame.lift(side * edge, k * 0.46, z + 0.5), 0.17, 0.3, 5, seed + k, green);
        }
        for across in [-0.36, 0.36] {
            let [x, y] = frame.at(side * edge, across);
            self.spots.vases.push([x, -y, z + 0.52, 0.4, (seed * 5.0 + across + side * 0.2 + 1.0) % 1.0]);
        }
    }

    fn garland(&mut self, frame: &Frame, z: f64, half_length: f64) {
        let wire: Vec<[f64; 3]> = (0..=12)
            .map(|k| {
                let t = f64::from(k) / 12.0;
                frame.lift((t * 2.0 - 1.0) * half_length, -0.95, z + 2.75 - 0.35 * sin(t * 3.0 % 1.0 * PI))
            })
            .collect();
        for side in [-1.0, 1.0] {
            let post = frame.at(side * half_length, -0.95);
            self.solids.bar(lift(post, z), lift(post, z + 2.8), 0.018, IRON_FINE);
        }
        self.solids.add_details(|mesh| {
            for k in 0..12 {
                mesh.bar(wire[k], wire[k + 1], 0.008, IRON_FINE);
                if k > 0 {
                    let [x, y, z] = wire[k];
                    mesh.cylinder([x, y, z - 0.15], [0.045, 0.06], 0.13, 6, matte(255.0, 196.0, 110.0).with_material(GLOWING));
                }
            }
        });
    }

    /// Стул. Место на нём запоминается для посетителей.
    fn chair(&mut self, at: [f64; 2], z: f64, yaw: f64, coat: Coat) {
        let frame = Frame::new(at, yaw);
        self.spots.seats.push([at[0], at[1], z, -yaw]);
        self.solids.add_box(lift(at, z + 0.42), yaw, [0.2, 0.2], 0.04, coat);
        self.solids.add_box(frame.lift(0.0, -0.19, z + 0.46), yaw, [0.2, 0.02], 0.42, coat);
        self.solids.add_details(|mesh| {
            for leg in [-0.17, 0.17] {
                mesh.bar(frame.lift(leg, 0.17, z), frame.lift(leg, -0.17, z + 0.44), 0.012, IRON_FINE);
                mesh.bar(frame.lift(leg, -0.2, z), frame.lift(leg, 0.15, z + 0.43), 0.012, IRON_FINE);
            }
        });
    }

    /// Полосатый зонт с юбкой.
    fn umbrella(&mut self, [x, y, z]: [f64; 3], radius: f64, rise: f64, [odd, even]: [Coat; 2]) {
        const SEGMENTS: f64 = 8.0;
        for i in 0..SEGMENTS as u32 {
            let coat = if i % 2 == 1 { odd } else { even };
            let [from, to] = [i, i + 1].map(|k| turn(f64::from(k), SEGMENTS));
            let middle = (from + to) / 2.0;
            let (c, s) = (cos(middle), sin(middle));
            let corner = |angle: f64, radius: f64, z: f64, up: f64| {
                Vertex::new([x + cos(angle) * radius, y + sin(angle) * radius], z, [c * 0.6, up, -s * 0.6], coat)
            };
            self.solids.add_face([
                corner(from, radius, z, 0.8),
                corner(to, radius, z, 0.8),
                corner(to, 0.05, z + rise, 0.8),
                corner(from, 0.05, z + rise, 0.8),
            ]);
            self.solids.add_face([
                corner(from, radius, z - 0.2, 0.1),
                corner(to, radius, z - 0.2, 0.1),
                corner(to, radius, z, 0.1),
                corner(from, radius, z, 0.1),
            ]);
        }
    }
}
