use std::f64::consts::PI;

use shared::geometry::{MeshBuilder, Rgb};
use shared::js;
use shared::math::length2;

/// Участок ЗСД.
#[derive(Clone, Debug, PartialEq)]
pub struct DiameterSection {
    pub points: Vec<[f64; 2]>,
    /// Высота дороги в каждой точке.
    pub heights: Vec<f64>,
    pub deck_width: f64,
}

pub fn add_western_diameter_details(mesh: &mut MeshBuilder, sections: &[DiameterSection]) {
    let steel_color = [190.0, 194.0, 194.0];
    let panel_color = [198.0, 188.0, 164.0];
    let stripe_color = [164.0, 154.0, 132.0];
    for DiameterSection { points, heights, deck_width } in sections {
        let mut lamp_phase = 9.0;
        for i in 0..points.len() - 1 {
            let (start, end) = (points[i], points[i + 1]);
            let [dx, dy] = [end[0] - start[0], end[1] - start[1]];
            let segment_length = length2(dx, dy);
            if segment_length < 0.5 {
                continue;
            }
            let start_height = heights[i];
            let end_height = heights[i + 1];
            let dir_x = dx / segment_length;
            let dir_y = dy / segment_length;
            let side_offset = deck_width / 2.0 + 0.25;
            let mid_x = start[0] + dx / 2.0 + dir_y * side_offset;
            let mid_y = start[1] + dy / 2.0 - dir_x * side_offset;
            let heading = js::atan2(dy, dx) / (PI / 180.0);
            mesh.at(mid_x, mid_y, heading);
            let half_length = segment_length / 2.0 + 0.05;
            let add_side_panel = |mesh: &mut MeshBuilder, from_y: f64, to_y: f64, color: Rgb, depth: f64| {
                for face in [1.0, -1.0] {
                    let z = depth + face * 0.05;
                    mesh.face(
                        [
                            [-half_length, start_height + from_y, z],
                            [half_length, end_height + from_y, z],
                            [half_length, end_height + to_y, z],
                            [-half_length, start_height + to_y, z],
                        ],
                        [0.0, 0.0, face],
                        17.0,
                        color,
                    );
                }
            };
            if (start_height > 2.5 || end_height > 2.5) && (start[1] < -3300.0 || start[1] > 4300.0) {
                add_side_panel(mesh, 0.5, 1.7, panel_color, -1.72);
                add_side_panel(mesh, 1.62, 1.8, stripe_color, -1.8);
                add_side_panel(mesh, 1.75, 2.9, panel_color, -1.66);
            }
            let mut along = 36.0 - lamp_phase;
            while along < segment_length {
                let t = along / segment_length;
                let deck_y = start_height + (end_height - start_height) * t + 0.5;
                let lamp_x = along - segment_length / 2.0;
                let mut previous: Option<[f64; 2]> = None;
                for k in 0..=5 {
                    let t = k as f64 / 5.0;
                    let point = [deck_y + 9.4 * (1.0 - js::pow(1.0 - t, 1.6)), -4.8 * js::pow(t, 2.3)];
                    if let Some(previous) = previous {
                        let thickness = 0.18 - 0.017 * k as f64;
                        let side_quad = |dy: f64, dz: f64| {
                            [
                                [lamp_x - thickness, previous[0] + dy, previous[1] + dz],
                                [lamp_x + thickness, previous[0] + dy, previous[1] + dz],
                                [lamp_x + thickness, point[0] + dy, point[1] + dz],
                                [lamp_x - thickness, point[0] + dy, point[1] + dz],
                            ]
                        };
                        let end_cap = [
                            [lamp_x, previous[0] - 0.12, previous[1] - 0.18],
                            [lamp_x, previous[0] + 0.12, previous[1] + 0.18],
                            [lamp_x, point[0] + 0.12, point[1] + 0.18],
                            [lamp_x, point[0] - 0.12, point[1] - 0.18],
                        ];
                        mesh.face(side_quad(0.12, 0.18), [0.0, 0.4, 1.0], 17.0, steel_color).face(
                            side_quad(-0.12, -0.18),
                            [0.0, -0.4, -1.0],
                            17.0,
                            steel_color,
                        );
                        for side in [1.0, -1.0] {
                            mesh.face(
                                end_cap.map(|corner: [f64; 3]| [lamp_x + side * thickness, corner[1], corner[2]]),
                                [side, 0.0, 0.0],
                                17.0,
                                steel_color,
                            );
                        }
                    }
                    previous = Some(point);
                }
                mesh.block(lamp_x, deck_y + 9.28, -5.1, 0.3, 0.1, 0.9, 19.0, [255.0, 216.0, 158.0]);
                along += 36.0;
            }
            lamp_phase = (lamp_phase + segment_length) % 36.0;
        }
    }
}
