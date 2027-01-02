//! Переносит полотна, верёвки и шесты в вершины сетки.

use std::f64::consts::PI;

use shared::js;

use super::mesh::ClothMesh;
use super::parts::{Installation, Mount, Sheet};
use super::simulation::{cross, neighbours};
use crate::weather::Gust;

/// Сечение верёвки стоит поперёк: у растяжки оно вертикальное.
#[derive(Clone, Copy)]
struct Ring {
    is_upright: bool,
    radius: f64,
}

impl ClothMesh {
    fn set_ring(&mut self, first_vertex: usize, [x, y, z]: [f64; 3], Ring { is_upright, radius }: Ring) {
        let [origin_x, origin_z] = self.origin;
        for k in 0..4 {
            let angle = (k as f64 * PI) / 2.0 + PI / 4.0;
            let (cos, sin) = (js::cos(angle), js::sin(angle));
            if is_upright {
                self.set(first_vertex + k, [x - origin_x, y + cos * radius, z - origin_z + sin * radius], [0.0, cos, sin]);
            } else {
                self.set(first_vertex + k, [x - origin_x + cos * radius, y, z - origin_z + sin * radius], [cos, 0.0, sin]);
            }
        }
    }

    pub(super) fn write_sheet(&mut self, sheet: &Sheet) {
        let [origin_x, origin_z] = self.origin;
        for j in 0..sheet.rows {
            for i in 0..sheet.columns {
                let index = j * sheet.columns + i;
                let [along, down] = neighbours(sheet, i, j);
                let [x, y, z] = sheet.points[index].map(f64::from);
                self.set(sheet.part.first_vertex + index, [x - origin_x, y, z - origin_z], cross(along, down));
            }
        }
    }

    pub(super) fn write_rods(&mut self, installation: &Installation, mount: Mount, wind: Gust) {
        let ring = |rod: usize, point: usize| installation.rods[rod].part.first_vertex + point * 4;
        match mount {
            Mount::Laundry { at: [x, y], heading } => {
                let (sin, cos) = (js::sin(heading), js::cos(heading));
                for (pole, offset) in [(0, -2.5), (1, 2.5)] {
                    for (point, height, radius) in [(0, 0.1, 0.035), (1, 2.02, 0.03)] {
                        let place = [x + sin * offset, height, -(y + cos * offset)];
                        self.set_ring(ring(pole, point), place, Ring { is_upright: false, radius });
                    }
                }
                for i in 0..9 {
                    let s = i as f64 / 4.0 - 1.0;
                    let sag = 1.0 - s * s;
                    let place = [x + sin * s * 2.5 + wind.x * 0.008 * sag, 1.96 - 0.16 * sag, -(y + cos * s * 2.5) - wind.y * 0.008 * sag];
                    self.set_ring(ring(2, i), place, Ring { is_upright: false, radius: 0.006 });
                }
            }
            Mount::Banner { from, to, height } => {
                let sheet = &installation.sheets[0];
                let last_row = (sheet.rows - 1) * sheet.columns;
                let corners = [0, sheet.columns - 1, last_row, last_row + sheet.columns - 1];
                let thin = Ring { is_upright: true, radius: 0.011 };
                for (rod, corner) in corners.into_iter().enumerate() {
                    let [x, y, z] = sheet.points[corner].map(f64::from);
                    let [wall_x, wall_y] = if rod % 2 == 1 { to } else { from };
                    let anchor = height + if rod < 2 { 0.5 } else { -0.7 };
                    self.set_ring(ring(rod, 0), [wall_x, anchor, -wall_y], thin);
                    if rod < 2 {
                        self.set_ring(ring(rod, 1), [(x + wall_x) / 2.0, (y + anchor) / 2.0 - 0.03, (z - wall_y) / 2.0], thin);
                    }
                    self.set_ring(ring(rod, if rod < 2 { 2 } else { 1 }), [x, y, z], thin);
                }
            }
        }
    }
}
