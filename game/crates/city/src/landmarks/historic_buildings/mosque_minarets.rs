use shared::geometry::{LatheOptions, MeshBuilder, TubeOptions};
use shared::js;

use super::kit::GILDING_COLOR;

/// Два минарета мечети с решёткой и куполами
pub fn add_mosque_minarets(mesh: &mut MeshBuilder) {
    let granite_grey = [154.0, 149.0, 141.0];
    let lattice_stone = [176.0, 170.0, 160.0];
    let turquoise = [70.0, 162.0, 176.0];
    let light_turquoise = [128.0, 204.0, 204.0];
    for [x, y] in [[436.3, 1813.3], [460.5, 1820.1]] {
        mesh.at(x, y, 17.0);
        mesh.lathe(0.0, 0.0, 0.0, &[[3.4, 0.0], [3.4, 1.6], [2.75, 2.0], [2.5, 32.0]], 15.0, granite_grey, LatheOptions::segments(20))
            .lathe(
                0.0,
                32.0,
                0.0,
                &[[2.5, 0.0], [2.7, 0.2], [2.7, 0.7], [2.6, 0.8], [2.9, 1.5], [3.2, 2.4], [3.3, 3.0]],
                15.0,
                granite_grey,
                LatheOptions::segments(16),
            )
            .lathe(
                0.0,
                35.0,
                0.0,
                &[[3.45, 0.0], [3.45, 0.4], [2.9, 0.45], [2.8, 6.4], [3.2, 6.8], [3.2, 7.3], [1.5, 7.6]],
                15.0,
                granite_grey,
                LatheOptions { flat: true, ..LatheOptions::segments(10) },
            );
        let shaft_radius = |y: f64| 2.75 - 0.25 * (y - 2.0) / 30.0 + 0.05;
        let strip_edge = |mesh: &mut MeshBuilder, angle: f64, y: f64, half_angle: f64| {
            let add_vertex = |mesh: &mut MeshBuilder, angle: f64, y: f64| {
                mesh.add_vertex(
                    [js::cos(angle) * shaft_radius(y), y, js::sin(angle) * shaft_radius(y)],
                    [js::cos(angle), 0.0, js::sin(angle)],
                    15.0,
                    lattice_stone,
                    [angle * 2.7, y],
                )
            };
            [add_vertex(mesh, angle - half_angle, y), add_vertex(mesh, angle + half_angle, y)]
        };
        for direction in [1.0, -1.0] {
            for i in 0..8 {
                let mut previous = strip_edge(mesh, i as f64 / 8.0 * 6.2832, 2.6, 0.045);
                for k in 1..=12 {
                    let y = 2.6 + k as f64 * 2.4;
                    let next = strip_edge(mesh, i as f64 / 8.0 * 6.2832 + direction * k as f64 * 0.3927, y, 0.045);
                    mesh.add_quad([previous[1], previous[0], next[0], next[1]]);
                    previous = next;
                }
            }
        }
        for row in 0..3 {
            for i in 0..14 {
                let angle = (i as f64 + row as f64 * 0.5) / 14.0 * 6.2832;
                let radius = 2.74 + row as f64 * 0.17;
                mesh.ball(
                    js::cos(angle) * radius,
                    32.9 + row as f64 * 0.62,
                    js::sin(angle) * radius,
                    [0.26, 0.34, 0.26],
                    15.0,
                    lattice_stone,
                    4,
                );
            }
        }
        for i in (0..10).step_by(2) {
            let angle = (i as f64 + 0.5) / 10.0 * 6.2832;
            mesh.lathe(
                0.0,
                36.4,
                0.0,
                &[[2.86, 0.0], [2.86, 3.4]],
                18.0,
                [38.0, 44.0, 50.0],
                LatheOptions { start_angle: angle - 0.15, arc: Some(0.3), ..LatheOptions::segments(1) },
            );
        }
        mesh.lathe(0.0, 42.5, 0.0, &[[1.35, 0.0], [1.25, 0.5], [1.2, 3.2], [1.55, 3.6]], 15.0, turquoise, LatheOptions::segments(14));
        for row in 0..4 {
            for i in 0..8 {
                let angle = (i as f64 + row as f64 % 2.0 * 0.5) / 8.0 * 6.2832;
                mesh.ball(
                    js::cos(angle) * 1.23,
                    43.3 + row as f64 * 0.7,
                    js::sin(angle) * 1.23,
                    [0.2, 0.3, 0.2],
                    15.0,
                    if row % 2 != 0 { [222.0, 220.0, 206.0] } else { light_turquoise },
                    4,
                );
            }
        }
        mesh.lathe(
            0.0,
            46.1,
            0.0,
            &[[1.5, 0.0], [1.75, 0.7], [1.6, 1.6], [1.0, 2.5], [0.1, 3.1]],
            15.0,
            turquoise,
            LatheOptions::segments(14),
        );
        for i in 0..14 {
            let angle = i as f64 / 14.0 * 6.2832;
            mesh.tube(
                &[[1.55, 46.1], [1.8, 46.8], [1.65, 47.7], [1.03, 48.6], [0.12, 49.2]]
                    .iter()
                    .enumerate()
                    .map(|(index, &[radius, y])| {
                        [js::cos(angle) * radius, y, js::sin(angle) * radius, 0.17 - index as f64 * 0.03, 0.17 - index as f64 * 0.03]
                    })
                    .collect::<Vec<_>>(),
                15.0,
                light_turquoise,
                TubeOptions { segments: Some(4), steps: Some(1), open: true, ..TubeOptions::default() },
            );
        }
        mesh.lathe(0.0, 49.1, 0.0, &[[0.12, 0.0], [0.06, 1.8]], 11.0, GILDING_COLOR, LatheOptions::segments(6)).solid(0.0, 0.0, 5.0, 5.0);
    }
}
