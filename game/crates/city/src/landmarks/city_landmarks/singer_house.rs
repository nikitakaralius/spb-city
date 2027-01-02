use std::f64::consts::PI;

use crate::landmarks::city_landmarks::kit::{PEDESTAL_GRANITE, add_man};
use crate::landmarks::city_landmarks::sign_text::add_sign_text;
use shared::geometry::{LatheOptions, Medallion, MeshBuilder, Polygon, WallSlab, add_flat_polygon, add_medallion, add_wall_slab};
use shared::js::{atan2, cos, max, min, round, sin};
use shared::math::length2;

/// Фасады дома Зингера и вывеска «Дом книги»
pub fn add_singer_house(mesh: &mut MeshBuilder) {
    let singer_stone = [128.0, 122.0, 116.0];
    let singer_trim = [158.0, 150.0, 142.0];
    let singer_glass = [44.0, 52.0, 62.0];
    let singer_copper = [70.0, 96.0, 88.0];
    let add_singer_facade = |mesh: &mut MeshBuilder, x1: f64, y1: f64, x2: f64, y2: f64| {
        let facade_length = length2(x2 - x1, y2 - y1);
        let bay_count = round(facade_length / 4.5);
        let bay_width = facade_length / bay_count;
        mesh.at((x1 + x2) / 2.0, (y1 + y2) / 2.0, (atan2(y2 - y1, x2 - x1) * 180.0) / PI);
        mesh.block(0.0, 0.0, 0.12, facade_length, 23.0, 0.5, 15.0, singer_stone)
            .block(0.0, 0.0, 0.3, facade_length, 0.9, 0.5, 2.0, PEDESTAL_GRANITE)
            .block(0.0, 8.5, 0.5, facade_length, 0.45, 0.7, 15.0, singer_trim)
            .block(0.0, 22.6, 0.55, facade_length + 0.8, 0.6, 1.5, 15.0, singer_trim)
            .block(0.0, 24.2, 0.7, facade_length + 0.4, 0.25, 0.5, 15.0, singer_trim);
        for i in (0..bay_count as i32).map(f64::from) {
            let x = (i + 0.5) * bay_width - facade_length / 2.0;
            mesh.block(x, 0.9, 0.36, bay_width - 0.95, 3.5, 0.12, 18.0, singer_glass)
                .block(x, 5.0, 0.36, bay_width - 0.95, 3.1, 0.12, 18.0, singer_glass)
                .block(x, 4.45, 0.42, bay_width - 0.8, 0.5, 0.14, 23.0, singer_copper);
            for floor in (0..4).map(f64::from) {
                let y = 9.4 + floor * 3.35;
                mesh.block(x, y, 0.36, bay_width - 1.25, 2.3, 0.12, 18.0, singer_glass).block(
                    x,
                    y - 0.3,
                    0.46,
                    bay_width - 1.1,
                    0.22,
                    0.3,
                    15.0,
                    singer_trim,
                );
                for side in [-1.0, 1.0] {
                    mesh.block(x + (side * (bay_width - 1.25)) / 6.0, y, 0.44, 0.13, 2.3, 0.1, 15.0, [88.0, 62.0, 44.0]);
                }
            }
            for i in (0..5).map(f64::from) {
                mesh.block(x + ((i - 2.0) * bay_width) / 5.0, 23.2, 0.7, 0.22, 1.0, 0.22, 15.0, singer_trim);
            }
        }
        for i in 0..bay_count as i32 {
            let x = (f64::from(i) + 0.5) * bay_width - facade_length / 2.0;
            let half_opening = (bay_width - 0.95) / 2.0;
            let mut right_corner = vec![[x + half_opening + 0.3, 22.6], [x, 22.6]];
            let mut left_corner = vec![[x - half_opening - 0.3, 22.6], [x - half_opening - 0.3, 20.75]];
            for i in (0..=6).map(f64::from) {
                let angle = (i / 12.0) * PI;
                right_corner.push([x + sin(angle) * half_opening, 20.75 + cos(angle) * 1.35]);
                left_corner.push([x - cos(angle) * half_opening, 20.75 + sin(angle) * 1.35]);
            }
            right_corner.push([x + half_opening + 0.3, 20.75]);
            left_corner.push([x, 22.6]);
            add_flat_polygon(mesh, Polygon::new(&right_corner, 0.7, singer_trim));
            add_flat_polygon(mesh, Polygon::new(&left_corner, 0.7, singer_trim));
            add_medallion(mesh, [x, 22.05, 0.72], [0.5, 0.5], Medallion::Oval(singer_copper), 0.2, 7);
            for floor in [1.0, 2.0] {
                add_wall_slab(
                    mesh,
                    WallSlab {
                        material: 23.0,
                        ..WallSlab::new(x, 9.4 + floor * 3.35 - 0.95, bay_width - 1.3, 0.5, 0.4, 0.62, singer_copper)
                    },
                );
            }
            if i % 2 == 0 {
                add_wall_slab(mesh, WallSlab { material: 23.0, ..WallSlab::new(x, 8.95, bay_width - 1.2, 0.9, 0.9, 1.02, singer_copper) });
            }
        }
        for i in 0..=bay_count as i32 {
            let x = max(-facade_length / 2.0 + 0.4, min(facade_length / 2.0 - 0.4, f64::from(i) * bay_width - facade_length / 2.0));
            add_wall_slab(mesh, WallSlab { material: 16.0, ..WallSlab::new(x, 0.9, 0.84, 7.4, 0.74, 0.84, [112.0, 96.0, 90.0]) });
            add_medallion(mesh, [x, 18.6, 0.8], [0.5, 1.1], Medallion::Oval(singer_copper), 0.24, 7);
            add_wall_slab(mesh, WallSlab::new(x, 21.6, 0.95, 0.35, 0.74, 0.95, singer_trim));
            mesh.block(x, 0.0, 0.5, 0.72, 22.6, 0.5, 15.0, singer_trim);
            if i % 2 != 0 && f64::from(i) < bay_count && (facade_length > 40.0 || i == 1 || f64::from(i) == bay_count - 1.0) {
                add_man(mesh, [x, 8.95, 1.05], 1.7, 23.0, singer_copper);
            }
        }
    };
    add_singer_facade(mesh, 543.0, -377.8, 567.6, -383.9);
    add_sign_text(mesh, "ДОМ КНИГИ", 10.55, 1.05, 1.5, 1.35, 0.1, 19.0, [255.0, 214.0, 130.0]);
    add_singer_facade(mesh, 571.9, -382.2, 582.4, -331.9);
    mesh.at(569.2, -381.4, 0.0)
        .lathe(
            0.0,
            0.0,
            0.0,
            &[[3.5, 0.0], [3.5, 4.3], [3.75, 4.4], [3.75, 4.9], [3.5, 5.0], [3.5, 8.3], [3.8, 8.4], [3.8, 8.9], [3.5, 9.0]],
            15.0,
            singer_trim,
            LatheOptions::segments(28),
        )
        .lathe(0.0, 9.0, 0.0, &[[3.45, 0.0], [3.45, 13.6]], 15.0, singer_stone, LatheOptions::segments(28))
        .lathe(
            0.0,
            22.4,
            0.0,
            &[[3.6, 0.0], [4.3, 0.3], [4.3, 0.8], [3.7, 0.9], [3.7, 2.0], [3.9, 2.1]],
            15.0,
            singer_trim,
            LatheOptions::segments(28),
        );
    for i in 0..9 {
        let angle = -0.5 + f64::from(i) * 0.36;
        for [y, window_height] in [[5.2, 2.9]].into_iter().chain([0.0, 1.0, 2.0, 3.0].map(|floor| [9.4 + floor * 3.35, 2.3])) {
            mesh.lathe(
                0.0,
                y,
                0.0,
                &[[3.53, 0.0], [3.53, window_height]],
                18.0,
                singer_glass,
                LatheOptions { start_angle: angle - 0.13, arc: Some(0.26), ..LatheOptions::segments(2) },
            );
        }
        if i > 1 && i < 6 {
            mesh.lathe(
                0.0,
                0.2,
                0.0,
                &[[3.54, 0.0], [3.54, 3.8]],
                18.0,
                singer_glass,
                LatheOptions { start_angle: angle - 0.14, arc: Some(0.28), ..LatheOptions::segments(2) },
            );
        }
    }
}
