use std::f64::consts::PI;

use crate::landmarks::city_landmarks::football_pitch::add_football_pitch;
use shared::geometry::{LatheOptions, LatheUv, MeshBuilder};
use shared::js::{cos, sin};

/// Стадион на Крестовском острове
pub fn add_krestovsky_stadium(mesh: &mut MeshBuilder) {
    mesh.at(-5311.9, 3780.6, 0.0);
    let roof_silver = [196.0, 203.0, 209.0];
    mesh.lathe(0.0, 0.0, 0.0, &[[172.0, 0.0], [159.0, 7.0]], 9.0, [66.0, 80.0, 42.0], LatheOptions::segments(96))
        .lathe(0.0, 0.0, 0.0, &[[159.0, 7.0], [158.6, 7.35], [124.0, 7.4]], 2.0, [176.0, 174.0, 168.0], LatheOptions::segments(96))
        .lathe(
            0.0,
            7.0,
            0.0,
            &[[125.0, 0.0], [125.0, 15.0]],
            18.0,
            [70.0, 92.0, 110.0],
            LatheOptions { alpha: 240.0, uv: LatheUv::Turn { u_repeats: 144.0, v_repeats: 3.0 }, ..LatheOptions::segments(96) },
        )
        .lathe(
            0.0,
            19.0,
            0.0,
            &[[126.0, 0.0], [131.0, 2.0], [138.0, 8.0], [145.0, 17.0], [149.0, 25.0]],
            43.0,
            [166.0, 172.0, 178.0],
            LatheOptions { uv: LatheUv::Turn { u_repeats: 144.0, v_repeats: 9.0 }, ..LatheOptions::segments(96) },
        )
        .lathe(
            0.0,
            44.0,
            0.0,
            &[[149.0, 0.0], [153.5, 0.6], [154.0, 2.0], [151.0, 3.0]],
            43.0,
            [84.0, 90.0, 98.0],
            LatheOptions { uv: LatheUv::Turn { u_repeats: 96.0, v_repeats: 1.0 }, ..LatheOptions::segments(96) },
        )
        .lathe(
            0.0,
            47.0,
            0.0,
            &[[151.0, 0.0], [130.0, 4.6], [112.0, 8.5], [96.0, 10.4], [94.0, 11.0]],
            43.0,
            roof_silver,
            LatheOptions { uv: LatheUv::Turn { u_repeats: 144.0, v_repeats: 8.0 }, ..LatheOptions::segments(96) },
        )
        .lathe(
            0.0,
            57.6,
            0.0,
            &[[94.0, 0.0], [60.0, 3.2], [30.0, 4.6], [0.01, 5.0]],
            43.0,
            [214.0, 220.0, 226.0],
            LatheOptions { uv: LatheUv::Turn { u_repeats: 72.0, v_repeats: 9.0 }, ..LatheOptions::segments(72) },
        );
    for i in (0..48).map(f64::from) {
        let angle = (i / 48.0) * PI * 2.0;
        let cos_a = cos(angle);
        let sin_a = sin(angle);
        mesh.bar([cos_a * 134.0, 7.0, sin_a * 134.0], [cos_a * 136.0, 25.0, sin_a * 136.0], 0.8, 17.0, [226.0, 230.0, 233.0]);
        for offset in [-0.022, 0.022] {
            mesh.bar(
                [cos(angle + offset) * 144.4, 34.4, sin(angle + offset) * 144.4],
                [cos(angle + offset) * 145.6, 36.6, sin(angle + offset) * 145.6],
                0.9,
                17.0,
                [40.0, 46.0, 54.0],
            );
        }
    }
    for i in (0..8).map(f64::from) {
        let angle = ((i + 0.5) / 8.0) * PI * 2.0;
        let cos_a = cos(angle);
        let sin_a = sin(angle);
        let mast_top = [cos_a * 131.0, 110.0, sin_a * 131.0];
        mesh.tapered_bar([cos_a * 112.0, 54.0, sin_a * 112.0], mast_top, [2.1, 0.7], 17.0, [236.0, 238.0, 240.0]);
        for [stay_radius, stay_y, stay_angle] in [[46.0, 61.5, -0.16], [46.0, 61.5, 0.16], [70.0, 60.2, 0.0]] {
            mesh.bar(
                mast_top,
                [cos(angle + stay_angle) * stay_radius, stay_y, sin(angle + stay_angle) * stay_radius],
                0.22,
                17.0,
                [214.0, 218.0, 222.0],
            );
        }
        for spread in [-0.12, 0.12] {
            mesh.bar(mast_top, [cos(angle + spread) * 149.0, 47.5, sin(angle + spread) * 149.0], 0.22, 17.0, [214.0, 218.0, 222.0]);
        }
        mesh.ball(mast_top[0], mast_top[1], mast_top[2], [1.0, 1.0, 1.0], 19.0, [255.0, 80.0, 60.0], 14);
    }
    mesh.round(0.0, 0.0, 125.0);
    add_football_pitch(mesh, [-5334.5, 3572.0, 84.1], [135.0, 82.0]);
}
