use std::f64::consts::PI;

use crate::landmarks::city_landmarks::kit::PEDESTAL_GRANITE;
use shared::geometry::{LatheOptions, MeshBuilder};
use shared::js::{cos, sin};

/// Пальмовая оранжерея Ботанического сада
pub fn add_palm_house(mesh: &mut MeshBuilder) {
    mesh.at(459.0, 3417.0, 20.0);
    let glass_teal = [176.0, 206.0, 206.0];
    let frame_white = [234.0, 238.0, 236.0];
    let sides = 10.0;
    mesh.lathe(0.0, 0.0, 0.0, &[[19.0, 0.0], [19.0, 0.9]], 2.0, PEDESTAL_GRANITE, LatheOptions::segments(sides as u32))
        .lathe(
            0.0,
            0.9,
            0.0,
            &[[18.8, 0.0], [18.8, 9.6]],
            18.0,
            glass_teal,
            LatheOptions { alpha: 240.0, ..LatheOptions::segments(sides as u32) },
        )
        .lathe(
            0.0,
            10.5,
            0.0,
            &[[18.8, 0.0], [7.5, 6.6]],
            18.0,
            glass_teal,
            LatheOptions { alpha: 240.0, ..LatheOptions::segments(sides as u32) },
        )
        .lathe(
            0.0,
            17.1,
            0.0,
            &[[7.5, 0.0], [7.5, 2.6]],
            18.0,
            glass_teal,
            LatheOptions { alpha: 240.0, ..LatheOptions::segments(sides as u32) },
        )
        .lathe(
            0.0,
            19.7,
            0.0,
            &[[7.8, 0.0], [0.3, 3.6]],
            18.0,
            glass_teal,
            LatheOptions { alpha: 240.0, ..LatheOptions::segments(sides as u32) },
        )
        .lathe(0.0, 10.2, 0.0, &[[19.0, 0.0], [19.2, 0.2], [19.1, 0.5]], 17.0, frame_white, LatheOptions::segments(sides as u32))
        .lathe(0.0, 19.4, 0.0, &[[7.7, 0.0], [7.9, 0.4]], 17.0, frame_white, LatheOptions::segments(sides as u32));
    for i in 0..(sides * 4.0) as i32 {
        let angle = (f64::from(i) / 40.0) * PI * 2.0;
        let polygon_reach = if i % 4 != 0 { cos(PI / sides) / cos((((f64::from(i % 4)) / 4.0 - 0.5) * 2.0 * PI) / sides) } else { 1.0 };
        let cos_a = cos(angle) * polygon_reach;
        let sin_a = sin(angle) * polygon_reach;
        let rib_size = if i % 4 != 0 { 0.09 } else { 0.2 };
        mesh.bar([cos_a * 18.9, 0.9, sin_a * 18.9], [cos_a * 18.9, 10.5, sin_a * 18.9], rib_size, 17.0, frame_white)
            .bar([cos_a * 18.9, 10.6, sin_a * 18.9], [cos_a * 7.6, 17.2, sin_a * 7.6], rib_size, 17.0, frame_white)
            .bar([cos_a * 7.6, 17.1, sin_a * 7.6], [cos_a * 7.6, 19.7, sin_a * 7.6], rib_size, 17.0, frame_white);
        if i % 4 == 0 {
            mesh.bar([cos_a * 7.8, 19.8, sin_a * 7.8], [0.0, 23.3, 0.0], 0.14, 17.0, frame_white);
        }
    }
    mesh.round(0.0, 0.0, 19.0);
}
