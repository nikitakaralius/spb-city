use std::f64::consts::PI;

use crate::landmarks::city_landmarks::chariot::{ChariotStyle, add_chariot};
use crate::landmarks::city_landmarks::colors::{LAMP_GOLD, PLASTER_WHITE};
use crate::landmarks::facade_kit::{WindowStyle, add_window};
use shared::geometry::{Medallion, MeshBuilder, TubeOptions, WallSlab, add_medallion, add_wall_slab};
use shared::js::{cos, sin};
use shared::landmarks::statues::{ColumnShaft, add_column_shaft};

/// Боковые крыльца, колесница и лоджия Александринского театра
pub fn add_alexandrinsky_facade(mesh: &mut MeshBuilder) {
    let theatre_yellow = [224.0, 178.0, 96.0];
    add_chariot(mesh, [1136.5, -808.5, 76.6], 40.6, 24.55, 4, 1.75, ChariotStyle { is_fanned: true, ..ChariotStyle::default() });
    mesh.at(1136.5, -808.5, 76.6);
    for side in [1.0, -1.0] {
        mesh.block(0.0, 0.0, side * 29.4, 36.0, 6.6, 4.4, 15.0, theatre_yellow).block(
            0.0,
            6.6,
            side * 29.4,
            37.0,
            0.5,
            5.0,
            15.0,
            PLASTER_WHITE,
        );
        for i in (0..8).map(f64::from) {
            add_column_shaft(
                mesh,
                [-15.4 + i * 4.4, 7.1, side * 30.6],
                0.72,
                11.4,
                15.0,
                PLASTER_WHITE,
                ColumnShaft { is_fluted: true, ..ColumnShaft::default() },
            );
        }
        mesh.block(0.0, 18.5, side * 29.6, 36.0, 1.8, 4.8, 15.0, PLASTER_WHITE).pediment(
            0.0,
            20.3,
            side * 29.4,
            37.0,
            5.4,
            4.6,
            15.0,
            theatre_yellow,
            0.0,
        );
        mesh.solid(0.0, side * 29.4, 36.0, 4.4);
    }
    for turn in [0.0, 180.0] {
        mesh.at(1136.5, -808.5, 76.6 + turn);
        add_wall_slab(mesh, WallSlab::new(0.0, 0.0, 36.3, 0.9, 31.5, 31.85, [150.0, 142.0, 134.0]).of(2.0));
        for i in (0..7).map(f64::from) {
            add_window(
                mesh,
                -13.2 + i * 4.4,
                1.5,
                1.9,
                3.5,
                31.6,
                WindowStyle {
                    arch_rise: 0.95,
                    frame_color: PLASTER_WHITE,
                    panes: [3.0, 5.0],
                    frame_width: 0.32,
                    segments: 8,
                    ..WindowStyle::default()
                },
            );
        }
        for i in (0..42).map(f64::from) {
            add_wall_slab(mesh, WallSlab::new((i - 20.5) * 0.86, 19.85, 0.42, 0.36, 31.9, 32.3, PLASTER_WHITE));
        }
        add_medallion(mesh, [0.0, 22.6, 31.7], [1.25, 1.25], Medallion::Oval(PLASTER_WHITE), 0.14, 24);
        {
            let mut wreath = vec![];
            for i in 0..=28 {
                let angle = (f64::from(i) / 28.0) * PI * 2.0;
                wreath.push([cos(angle) * 1.3, 22.6 + sin(angle) * 1.3, 31.74, if i & 1 != 0 { 0.15 } else { 0.11 }]);
            }
            mesh.tube(&wreath, 15.0, PLASTER_WHITE, TubeOptions { segments: Some(6), steps: Some(1), ..TubeOptions::default() });
        }
        for side in [1.0, -1.0] {
            mesh.tube(
                &[
                    [side * 0.12, 21.95, 31.82, 0.07],
                    [side * 0.5, 22.2, 31.8, 0.08],
                    [side * 0.36, 22.7, 31.8, 0.07],
                    [side * 0.55, 23.2, 31.78, 0.06],
                    [side * 0.42, 23.32, 31.78, 0.04],
                ],
                15.0,
                LAMP_GOLD,
                TubeOptions { segments: Some(7), steps: Some(2), ..TubeOptions::default() },
            )
            .tube(
                &[
                    [side * 1.35, 22.1, 31.74, 0.1],
                    [side * 2.4, 21.55, 31.76, 0.17],
                    [side * 3.7, 21.35, 31.76, 0.19],
                    [side * 5.0, 21.6, 31.74, 0.13],
                    [side * 5.9, 22.0, 31.72, 0.05],
                ],
                15.0,
                PLASTER_WHITE,
                TubeOptions { segments: Some(7), steps: Some(2), ..TubeOptions::default() },
            );
        }
        mesh.bar([-0.45, 22.95, 31.8], [0.45, 22.95, 31.8], 0.05, 15.0, LAMP_GOLD);
        for string_x in [-0.15, 0.0, 0.15] {
            mesh.bar([string_x, 22.0, 31.83], [string_x, 22.95, 31.82], 0.02, 15.0, LAMP_GOLD);
        }
    }
}
