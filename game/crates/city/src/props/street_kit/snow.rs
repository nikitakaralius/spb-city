//! То, что рисуется не в сетку предметов: сугробы и пар над люком.

use std::f64::consts::PI;

use shared::js::{pow, sin};

use super::StreetKit;
use crate::props::mesh::{Coat, DetailedMesh, Mesh, SNOW, Vertex};
use crate::props::shapes::Frame;

const STEAM: f64 = 35.0;

impl<Solid: DetailedMesh, Ground: Mesh> StreetKit<'_, Solid, Ground> {
    /// Сугроб вдоль тротуара.
    pub fn snow_heap(&mut self, [x, y, z]: [f64; 3], yaw: f64, seed: f64, length: f64) {
        const SLICES: f64 = 6.0;
        let frame = Frame::new([x, y], yaw);
        let coat = Coat { color: [176.0 + seed * 30.0, 182.0 + seed * 28.0, 190.0 + seed * 30.0], material: SNOW };
        let mut previous: Option<[u32; 4]> = None;
        for i in 0..=SLICES as u32 {
            let i = f64::from(i);
            let along = (i / SLICES - 0.5) * length;
            let taper = pow(sin(i / SLICES * PI), 0.6);
            let half_width = 0.35 + 0.4 * taper + 0.16 * sin(i * 2.7 + seed * 40.0);
            let height = (0.3 + 0.5 * seed) * taper * (1.0 + 0.35 * sin(i * 3.9 + seed * 90.0)) + 0.02;
            let ring = [
                [along, -half_width, 0.0],
                [along, -half_width * 0.45, height * 0.8],
                [along + 0.12, half_width * 0.15, height],
                [along, half_width, 0.0],
            ]
            .map(|[along, across, up]| {
                let normal = [-frame.sin * across * 1.4, 0.8, -frame.cos * across * 1.4];
                self.snow.add_vertex(Vertex::new(frame.at(along, across), z + up, normal, coat))
            });
            if let Some(previous) = previous {
                for k in 0..3 {
                    self.snow.add_quad([previous[k], ring[k], ring[k + 1], previous[k + 1]]);
                }
            }
            previous = Some(ring);
        }
    }

    /// Пар над люком.
    pub fn steam(&mut self, [x, y, z]: [f64; 3], seed: f64) {
        let coat = Coat { color: [(seed * 255.0).trunc(), 0.0, 0.0], material: STEAM };
        let corner = |[dx, dy, dz]: [f64; 3], normal: [f64; 3], [u, v]: [f64; 2]| {
            Vertex::new([x + dx, y + dy], z + dz, normal, coat).with_uv(u, v)
        };
        let up = [0.0, 1.0, 0.0];
        self.decals.add_face([
            corner([-0.55, -0.55, 0.03], up, [-1.0, -1.0]),
            corner([0.55, -0.55, 0.03], up, [1.0, -1.0]),
            corner([0.55, 0.55, 0.03], up, [1.0, 1.0]),
            corner([-0.55, 0.55, 0.03], up, [-1.0, 1.0]),
        ]);
        for [a, b] in [[1.0, 0.0], [0.0, 1.0]] {
            let normal = [b, 0.0, a];
            self.decals.add_face([
                corner([-1.3 * a, -1.3 * b, 0.03], normal, [-1.0, 0.0]),
                corner([1.3 * a, 1.3 * b, 0.03], normal, [1.0, 0.0]),
                corner([1.3 * a, 1.3 * b, 3.6], normal, [1.0, 1.0]),
                corner([-1.3 * a, -1.3 * b, 3.6], normal, [-1.0, 1.0]),
            ]);
        }
    }
}
