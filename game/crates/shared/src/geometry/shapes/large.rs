use std::f64::consts::PI;

use super::tube::TubeOptions;
use crate::geometry::{MeshBuilder, Rgb};
use crate::js;
use crate::math::length2;

const ARCH_STEPS: usize = 16;
const HULL_MATERIAL: f64 = 40.0;
const DECK_MATERIAL: f64 = 15.0;
const PLANE_MATERIAL: f64 = 17.0;
const GLASS_MATERIAL: f64 = 18.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HullOptions {
    pub below_waterline: Rgb,
    pub deck: Rgb,
}

impl Default for HullOptions {
    fn default() -> Self {
        Self { below_waterline: [60.0, 84.0, 76.0], deck: [150.0, 122.0, 88.0] }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArchOptions {
    /// Цвет проёма, без него как у стены.
    pub inner: Option<Rgb>,
    /// Цвет обвода.
    pub trim: Rgb,
}

impl Default for ArchOptions {
    fn default() -> Self {
        Self { inner: None, trim: [232.0, 228.0, 216.0] }
    }
}

impl MeshBuilder {
    /// Корпус корабля. Сечения от кормы к носу: x, полуширина у воды, полуширина палубы, высота палубы.
    pub fn hull(&mut self, stations: &[[f64; 4]], waterline_y: f64, color: Rgb, options: HullOptions) -> &mut Self {
        let last = stations.len() - 1;
        for side in [1.0, -1.0] {
            let mut previous: Option<[u32; 6]> = None;
            for (i, &[x, half_beam, deck_half_width, deck_y]) in stations.iter().enumerate() {
                let before = stations[i.saturating_sub(1)];
                let after = stations[last.min(i + 1)];
                let normal_x = -(after[2] - before[2]) / js::or(after[0] - before[0], 1.0);
                let section = [
                    [half_beam * 0.8, -6.0],
                    [half_beam, waterline_y - 0.55],
                    [half_beam, waterline_y + 0.45],
                    [(half_beam * 2.0 + deck_half_width) / 3.0, waterline_y + (deck_y - waterline_y) * 0.45],
                    [deck_half_width, deck_y],
                ];
                let mut point = |[half_width, y]: [f64; 2], color: Rgb| {
                    self.add_vertex([x, y, side * half_width], [normal_x, 0.04, side], HULL_MATERIAL, color, [x, y])
                };
                let [a, b, c, d, e] = std::array::from_fn(|k| point(section[k], if k < 3 { options.below_waterline } else { color }));
                let seam = point(section[2], color);
                let ring = [a, b, c, d, e, seam];
                if let Some(previous) = previous {
                    for k in 0..4 {
                        let low = if k == 2 { 5 } else { k };
                        self.add_quad([previous[low], ring[low], ring[k + 1], previous[k + 1]]);
                    }
                }
                previous = Some(ring);
            }
        }
        for pair in stations.windows(2) {
            let (aft, fore) = (pair[0], pair[1]);
            let quad = [(aft, -1.0, 0.0), (fore, -1.0, 0.0), (fore, 1.0, 9.0), (aft, 1.0, 9.0)].map(|(station, side, v)| {
                let place = [station[0], station[3], side * station[2]];
                self.add_vertex(place, [0.0, 1.0, 0.0], DECK_MATERIAL, options.deck, [station[0], v])
            });
            self.add_quad(quad);
        }
        for ([x, half_beam, deck_half_width, deck_y], normal_x) in [(stations[0], -1.0), (stations[last], 1.0)] {
            let quad = [
                ([x, waterline_y, -half_beam], [0.0, 0.0]),
                ([x, waterline_y, half_beam], [9.0, 0.0]),
                ([x, deck_y, deck_half_width], [9.0, 9.0]),
                ([x, deck_y, -deck_half_width], [0.0, 9.0]),
            ]
            .map(|(place, uv)| self.add_vertex(place, [normal_x, 0.0, 0.0], DECK_MATERIAL, color, uv));
            self.add_quad(quad);
        }
        self
    }

    /// Стена с аркой: размеры стены и проём шириной и высотой `opening`.
    #[allow(clippy::too_many_arguments)]
    pub fn arch(
        &mut self,
        x: f64,
        y: f64,
        z: f64,
        [width, height, depth]: [f64; 3],
        opening: [f64; 2],
        material: f64,
        color: Rgb,
        options: ArchOptions,
    ) -> &mut Self {
        let radius = opening[0] / 2.0;
        let spring_y = opening[1] - radius;
        let mut outline = vec![[-radius, 0.0]];
        for i in 0..=ARCH_STEPS {
            let angle = PI * (1.0 - i as f64 / ARCH_STEPS as f64);
            outline.push([js::cos(angle) * radius, spring_y + js::sin(angle) * radius]);
        }
        outline.push([radius, 0.0]);
        let half_width = width / 2.0;
        let half_depth = depth / 2.0;
        for side in [1.0, -1.0] {
            let mut wall = |points: [[f64; 2]; 4]| {
                let quad = points
                    .map(|[px, py]| self.add_vertex([x + px, y + py, z + side * half_depth], [0.0, 0.0, side], material, color, [px, py]));
                self.add_quad(quad);
            };
            wall([[-half_width, 0.0], [-radius, 0.0], [-radius, height], [-half_width, height]]);
            wall([[radius, 0.0], [half_width, 0.0], [half_width, height], [radius, height]]);
            for pair in outline[1..outline.len() - 1].windows(2) {
                wall([pair[0], pair[1], [pair[1][0], height], [pair[0][0], height]]);
            }
            let outer = |[px, py]: [f64; 2]| {
                let dy = if py > spring_y { py - spring_y } else { 0.0 };
                let length = js::or(length2(px, dy), 1.0);
                [px + px / length * 0.55, py + dy / length * 0.55]
            };
            for pair in outline.windows(2) {
                let quad = [pair[0], pair[1], outer(pair[1]), outer(pair[0])].map(|[px, py]| {
                    let place = [x + px, y + py, z + side * (half_depth + 0.18)];
                    self.add_vertex(place, [0.0, 0.0, side], material, options.trim, [px, py])
                });
                self.add_quad(quad);
            }
        }
        let inner = options.inner.unwrap_or(color);
        for (i, pair) in outline.windows(2).enumerate() {
            let ([x0, y0], [x1, y1]) = (pair[0], pair[1]);
            let normal = match i {
                0 => [1.0, 0.0, 0.0],
                i if i == outline.len() - 2 => [-1.0, 0.0, 0.0],
                _ => [-(x0 + x1) / 2.0, spring_y - (y0 + y1) / 2.0, 0.0],
            };
            let quad = [(x0, y0, -1.0), (x0, y0, 1.0), (x1, y1, 1.0), (x1, y1, -1.0)].map(|(px, py, sign)| {
                let place = [x + px, y + py, z + sign * (half_depth + 0.18)];
                self.add_vertex(place, normal, material, inner, [sign * half_depth, py + px * 0.3])
            });
            self.add_quad(quad);
        }
        for side in [1.0, -1.0] {
            let quad = [(0.0, -1.0), (0.0, 1.0), (height, 1.0), (height, -1.0)].map(|(py, sign)| {
                let place = [x + side * half_width, y + py, z + sign * half_depth];
                self.add_vertex(place, [side, 0.0, 0.0], material, color, [sign * half_depth, py])
            });
            self.add_quad(quad);
        }
        let top = [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].map(|(sign_x, sign_z)| {
            let (dx, dz) = (sign_x * half_width, sign_z * half_depth);
            self.add_vertex([x + dx, y + height, z + dz], [0.0, 1.0, 0.0], material, color, [dx, dz])
        });
        self.add_quad(top);
        for side in [1.0, -1.0] {
            self.solid(x + side * (half_width + radius) / 2.0, z, half_width - radius, depth);
        }
        self
    }

    /// Самолёт на стоянке: носом вдоль x, хвост и законцовки в цвет авиакомпании.
    pub fn plane(&mut self, livery: Rgb) -> &mut Self {
        const WHITE: Rgb = [232.0, 235.0, 238.0];
        const GREY: Rgb = [176.0, 182.0, 188.0];
        const RUBBER: Rgb = [34.0, 34.0, 36.0];
        let fuselage = [
            [18.6, 3.1, 0.0, 0.3, 0.3],
            [17.2, 3.3, 0.0, 1.15, 1.15],
            [13.8, 3.6, 0.0, 1.95, 1.95],
            [2.0, 3.6, 0.0, 1.98, 1.98],
            [-9.0, 3.7, 0.0, 1.95, 1.95],
            [-14.5, 4.4, 0.0, 1.15, 1.15],
            [-18.6, 4.9, 0.0, 0.25, 0.3],
        ];
        self.tube(&fuselage, PLANE_MATERIAL, WHITE, TubeOptions { segments: Some(14), ..TubeOptions::default() })
            .block(2.0, 4.0, 0.0, 22.0, 0.34, 3.97, GLASS_MATERIAL, [44.0, 54.0, 66.0])
            .block(16.2, 3.95, 0.0, 1.5, 0.55, 1.9, GLASS_MATERIAL, [30.0, 36.0, 44.0]);
        for side in [1.0, -1.0] {
            let wing = [[4.0, 2.5, side * 1.2], [-3.6, 2.5, side * 1.2], [-6.9, 4.1, side * 17.0], [-5.3, 4.1, side * 17.0]];
            let tip = [[-5.2, 4.1, side * 17.0], [-7.0, 4.1, side * 17.0], [-7.8, 6.2, side * 17.4], [-6.9, 6.2, side * 17.4]];
            let tail = [[-14.2, 4.7, side * 0.6], [-17.6, 4.7, side * 0.6], [-19.0, 5.2, side * 6.2], [-17.6, 5.2, side * 6.2]];
            let engine = [[4.6, 1.7, side * 5.6, 1.05, 1.05], [3.0, 1.7, side * 5.6, 1.2, 1.2], [0.6, 1.8, side * 5.6, 0.75, 0.75]];
            self.plate(wing, PLANE_MATERIAL, GREY)
                .plate(tip, PLANE_MATERIAL, livery)
                .plate(tail, PLANE_MATERIAL, GREY)
                .tube(&engine, PLANE_MATERIAL, WHITE, TubeOptions { segments: Some(12), ..TubeOptions::default() })
                .ball(4.5, 1.7, side * 5.6, [0.12, 0.9, 0.9], PLANE_MATERIAL, [40.0, 44.0, 50.0], 10)
                .block(-1.6, 0.0, side * 3.4, 1.1, 1.1, 0.5, PLANE_MATERIAL, RUBBER)
                .block(-1.6, 1.0, side * 3.4, 0.3, 1.6, 0.3, PLANE_MATERIAL, GREY)
                .block(0.1, 2.1, side * 5.6, 3.2, 0.85, 0.28, PLANE_MATERIAL, GREY);
        }
        let fin = [[-12.2, 5.3, 0.0], [-17.8, 5.1, 0.0], [-19.6, 11.6, 0.0], [-17.2, 11.6, 0.0]];
        self.plate(fin, PLANE_MATERIAL, livery)
            .block(13.2, 0.0, 0.0, 0.7, 0.8, 0.5, PLANE_MATERIAL, RUBBER)
            .block(13.2, 0.7, 0.0, 0.25, 1.4, 0.25, PLANE_MATERIAL, GREY)
            .solid(0.0, 0.0, 34.0, 4.0)
    }
}
