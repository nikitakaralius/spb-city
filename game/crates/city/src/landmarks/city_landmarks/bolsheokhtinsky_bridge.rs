use std::f64::consts::PI;

use shared::geometry::{LatheOptions, MeshBuilder};
use shared::js::{cos, pow, sin};

/// Большеохтинский мост
pub fn add_bolsheokhtinsky_bridge(mesh: &mut MeshBuilder) {
    let truss_steel = [124.0, 132.0, 134.0];
    let tower_stone = [162.0, 154.0, 144.0];
    let tower_brick = [152.0, 120.0, 108.0];
    let deck_level = 3.6;
    mesh.at(4762.0, 402.5, -3.2);
    let panel_count = 17.0;
    let top_chord = |t: f64| deck_level + 9.5 + 46.5 * t - 39.0 * t * t;
    let bottom_chord = |t: f64| deck_level + 0.6 + 17.2 * pow(sin(PI * t), 0.92);
    for side in [1.0, -1.0] {
        for flank in [1.0, -1.0] {
            let truss_z = flank * 10.4;
            let span_x = |t: f64| side * (26.0 + 136.0 * t);
            for i in 0..panel_count as i32 {
                let t = f64::from(i) / panel_count;
                let next_t = (f64::from(i) + 1.0) / panel_count;
                mesh.bar([span_x(t), top_chord(t), truss_z], [span_x(next_t), top_chord(next_t), truss_z], 0.52, 17.0, truss_steel)
                    .bar([span_x(t), bottom_chord(t), truss_z], [span_x(next_t), bottom_chord(next_t), truss_z], 0.6, 17.0, truss_steel)
                    .bar([span_x(t), bottom_chord(t), truss_z], [span_x(t), top_chord(t), truss_z], 0.27, 17.0, truss_steel);
                if f64::from(i) < panel_count / 2.0 {
                    mesh.bar([span_x(t), top_chord(t), truss_z], [span_x(next_t), bottom_chord(next_t), truss_z], 0.25, 17.0, truss_steel);
                } else {
                    mesh.bar([span_x(t), bottom_chord(t), truss_z], [span_x(next_t), top_chord(next_t), truss_z], 0.25, 17.0, truss_steel);
                }
                if i != 0 && bottom_chord(t) > deck_level + 2.5 {
                    mesh.bar([span_x(t), deck_level - 0.5, truss_z], [span_x(t), bottom_chord(t), truss_z], 0.16, 17.0, truss_steel);
                }
                if flank > 0.0 && bottom_chord(t) > deck_level + 7.0 {
                    mesh.bar([span_x(t), top_chord(t), -10.4], [span_x(t), top_chord(t), 10.4], 0.22, 17.0, truss_steel);
                    if bottom_chord(next_t) > deck_level + 7.0 {
                        mesh.bar([span_x(t), top_chord(t), -10.4], [span_x(next_t), top_chord(next_t), 10.4], 0.13, 17.0, truss_steel).bar(
                            [span_x(t), top_chord(t), 10.4],
                            [span_x(next_t), top_chord(next_t), -10.4],
                            0.13,
                            17.0,
                            truss_steel,
                        );
                    }
                }
            }
            mesh.bar([span_x(0.0), deck_level + 1.0, truss_z], [span_x(1.0), deck_level + 1.0, truss_z], 0.42, 17.0, truss_steel)
                .block(span_x(0.0), deck_level + 0.6, truss_z, 1.3, 10.8, 1.3, 17.0, truss_steel)
                .block(span_x(0.0), deck_level + 11.4, truss_z, 1.7, 1.2, 1.7, 17.0, truss_steel);
            mesh.block(span_x(1.0), 0.0, flank * 11.3, 2.4, deck_level + 20.0, 2.2, 17.0, truss_steel)
                .block(span_x(1.0), deck_level + 15.4, flank * 11.3, 2.9, 0.5, 2.7, 17.0, truss_steel)
                .block(span_x(1.0), deck_level + 19.4, flank * 11.3, 2.9, 0.5, 2.7, 17.0, truss_steel)
                .lathe(
                    span_x(1.0),
                    deck_level + 19.9,
                    flank * 11.3,
                    &[[1.25, 0.0], [1.2, 0.7], [0.8, 1.3], [0.05, 1.55]],
                    17.0,
                    truss_steel,
                    LatheOptions::segments(10),
                )
                .solid(span_x(1.0), flank * 11.3, 2.4, 2.2);
            if flank > 0.0 {
                let mut previous: Option<[f64; 2]> = None;
                for i in (0..=12).map(f64::from) {
                    let angle = (i / 12.0) * PI;
                    let portal_point = [deck_level + 8.4 + pow(sin(angle), 0.7) * 7.4, -cos(angle) * 10.3];
                    if let Some(previous) = previous {
                        let crown_y = deck_level + 17.6 + sin(angle) * 1.1;
                        for face_offset in [-0.5, 0.5] {
                            mesh.face(
                                [
                                    [span_x(1.0) + face_offset, previous[0], previous[1]],
                                    [span_x(1.0) + face_offset, portal_point[0], portal_point[1]],
                                    [span_x(1.0) + face_offset, crown_y, portal_point[1]],
                                    [span_x(1.0) + face_offset, crown_y, previous[1]],
                                ],
                                [face_offset, 0.0, 0.0],
                                17.0,
                                truss_steel,
                            );
                        }
                        mesh.beam(
                            [span_x(1.0), previous[0], previous[1]],
                            [span_x(1.0), portal_point[0], portal_point[1]],
                            [1.3, 0.3],
                            [1.3, 0.3],
                            17.0,
                            truss_steel,
                        );
                    }
                    previous = Some(portal_point);
                }
                mesh.block(span_x(1.0), deck_level + 17.6, 0.0, 1.5, 1.0, 20.6, 17.0, truss_steel).block(
                    span_x(1.0),
                    deck_level + 18.4,
                    0.0,
                    1.5,
                    1.5,
                    3.6,
                    17.0,
                    truss_steel,
                );
            }
            let tower_x = side * 24.0;
            let tower_z = flank * 15.6;
            mesh.block(tower_x, -4.0, tower_z, 7.0, 9.2, 6.4, 2.0, tower_stone).block(
                tower_x,
                5.2,
                tower_z,
                5.4,
                14.6,
                5.0,
                2.0,
                tower_brick,
            );
            for corner_x in [1.0, -1.0] {
                for corner_z in [1.0, -1.0] {
                    mesh.block(tower_x + corner_x * 2.45, 5.2, tower_z + corner_z * 2.25, 0.9, 14.6, 0.9, 2.0, tower_stone);
                }
            }
            for face in [1.0, -1.0] {
                for y in [7.5, 11.6, 15.2] {
                    mesh.block_with_alpha(tower_x, y, tower_z + face * 2.5, 0.7, 1.5, 0.1, 18.0, [40.0, 48.0, 54.0], 191.0)
                        .block_with_alpha(tower_x + face * 2.7, y, tower_z, 0.1, 1.5, 0.7, 18.0, [40.0, 48.0, 54.0], 191.0);
                }
                for offset in [-1.2, 0.0, 1.2] {
                    mesh.block(tower_x + offset, 18.0, tower_z + face * 2.52, 0.6, 1.3, 0.1, 18.0, [40.0, 48.0, 54.0]).block(
                        tower_x + face * 2.72,
                        18.0,
                        tower_z + offset,
                        0.1,
                        1.3,
                        0.6,
                        18.0,
                        [40.0, 48.0, 54.0],
                    );
                }
            }
            mesh.block(tower_x, 17.3, tower_z, 5.8, 0.35, 5.4, 2.0, tower_stone).block(
                tower_x,
                19.8,
                tower_z,
                6.3,
                0.9,
                5.9,
                2.0,
                tower_stone,
            );
            for corner_x in [1.0, -1.0] {
                for corner_z in [1.0, -1.0] {
                    mesh.block(tower_x + corner_x * 2.6, 20.7, tower_z + corner_z * 2.4, 0.9, 0.8, 0.9, 2.0, tower_stone);
                }
            }
            mesh.lathe(
                tower_x,
                20.7,
                tower_z,
                &[[2.1, 0.0], [2.1, 0.9], [1.75, 0.9], [1.75, 3.3]],
                18.0,
                [70.0, 80.0, 84.0],
                LatheOptions::segments(8),
            )
            .lathe(
                tower_x,
                24.0,
                tower_z,
                &[[2.15, 0.0], [2.15, 0.4], [1.1, 1.3], [0.2, 2.0], [0.06, 3.2]],
                17.0,
                [176.0, 180.0, 178.0],
                LatheOptions { hard: true, ..LatheOptions::segments(8) },
            );
            for i in (0..8).map(f64::from) {
                let angle = ((i + 0.5) * PI) / 4.0;
                mesh.block(tower_x + sin(angle) * 1.8, 20.7, tower_z + cos(angle) * 1.8, 0.24, 3.4, 0.24, 17.0, [176.0, 180.0, 178.0]);
            }
            mesh.lathe(
                tower_x - side * 2.2,
                -3.0,
                tower_z + flank * 2.6,
                &[[1.7, 0.0], [1.7, 12.6], [1.95, 12.6], [1.95, 13.0], [0.05, 16.0]],
                2.0,
                tower_brick,
                LatheOptions::segments(12),
            )
            .solid(tower_x, tower_z, 7.0, 6.4);
        }
    }
}
