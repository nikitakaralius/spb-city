use std::f64::consts::PI;

use crate::landmarks::city_landmarks::colors::{LAMP_GOLD, PLASTER_WHITE};
use crate::landmarks::city_landmarks::kit::PEDESTAL_GRANITE;
use shared::geometry::{LatheOptions, Medallion, MeshBuilder, OnionOptions, add_medallion};
use shared::js::{cos, sin};
use shared::landmarks::statues::{ColumnShaft, add_column_shaft};

/// Преображенский собор с оградой из пушек
pub fn add_preobrazhensky_cathedral(mesh: &mut MeshBuilder) {
    mesh.at(2046.4, 443.1, 178.3);
    let cathedral_cream = [226.0, 214.0, 184.0];
    let dome_green = [74.0, 94.0, 88.0];
    let add_window_row = |mesh: &mut MeshBuilder,
                          start_x: f64,
                          y: f64,
                          start_z: f64,
                          step_x: f64,
                          step_z: f64,
                          count: f64,
                          window_width: f64,
                          window_height: f64,
                          has_pediment: bool| {
        for i in (0..count as i32).map(f64::from) {
            let x = start_x + step_x * i;
            let z = start_z + step_z * i;
            let glass_size = if step_z != 0.0 { [0.16, window_height, window_width] } else { [window_width, window_height, 0.16] };
            let frame_size =
                if step_z != 0.0 { [0.1, window_height + 0.5, window_width + 0.5] } else { [window_width + 0.5, window_height + 0.5, 0.1] };
            mesh.block(x, y - 0.25, z, frame_size[0], frame_size[1], frame_size[2], 15.0, PLASTER_WHITE).block(
                x,
                y,
                z,
                glass_size[0],
                glass_size[1],
                glass_size[2],
                18.0,
                [40.0, 46.0, 54.0],
            );
            if has_pediment {
                mesh.pediment(
                    x,
                    y + window_height + 0.45,
                    z,
                    window_width + 1.1,
                    0.6,
                    0.5,
                    15.0,
                    PLASTER_WHITE,
                    if step_z != 0.0 { PI / 2.0 } else { 0.0 },
                );
            }
        }
    };
    mesh.block(0.0, 0.0, 0.0, 43.0, 1.0, 33.0, 2.0, PEDESTAL_GRANITE)
        .block(0.0, 1.0, 0.0, 36.0, 15.0, 18.0, 15.0, cathedral_cream)
        .block(-2.0, 1.0, 0.0, 20.0, 15.0, 31.0, 15.0, cathedral_cream)
        .block(0.0, 16.0, 0.0, 37.2, 1.1, 19.2, 15.0, PLASTER_WHITE)
        .block(-2.0, 16.0, 0.0, 21.2, 1.1, 32.2, 15.0, PLASTER_WHITE)
        .block(-2.0, 17.1, 0.0, 24.0, 1.4, 20.0, 15.0, cathedral_cream);
    for i in (0..4).map(f64::from) {
        add_column_shaft(
            mesh,
            [20.4, 1.0, -6.6 + i * 4.4],
            0.8,
            12.4,
            15.0,
            PLASTER_WHITE,
            ColumnShaft { is_fluted: true, ..ColumnShaft::default() },
        );
    }
    for i in (0..22).map(f64::from) {
        mesh.block(21.72, 14.75, (i - 10.5) * 0.82, 0.3, 0.4, 0.42, 15.0, PLASTER_WHITE);
    }
    mesh.at(2046.4, 443.1, 268.3);
    for i in 0..24 {
        let angle = (f64::from(i) / 24.0) * PI * 2.0;
        let ray_length = if i & 1 != 0 { 1.15 } else { 1.5 };
        let sin_a = sin(angle);
        mesh.bar(
            [cos(angle) * 0.62, 16.85 + sin_a * 0.62, 21.64],
            [cos(angle) * ray_length * (1.0 + 0.5 * cos(angle).abs()), 16.85 + sin_a * ray_length * 0.85, 21.62],
            0.045,
            11.0,
            LAMP_GOLD,
        );
    }
    let corners =
        [[-0.62, 16.42], [0.62, 16.42], [0.0, 17.5]].map(|[x, y]| mesh.add_vertex([x, y, 21.7], [0.0, 0.0, 1.0], 11.0, LAMP_GOLD, [x, y]));
    mesh.add_indices(&corners);
    add_medallion(mesh, [0.0, 16.76, 21.72], [0.22, 0.13], Medallion::Oval(PLASTER_WHITE), 0.08, 10);
    mesh.at(2046.4, 443.1, 178.3);
    mesh.block(18.05, 1.0, 0.0, 0.3, 7.2, 3.3, 15.0, PLASTER_WHITE).block(18.2, 1.0, 0.0, 0.2, 6.4, 2.3, 15.0, [92.0, 62.0, 42.0]);
    for z in [-6.8, 6.8] {
        mesh.block(18.05, 3.4, z, 0.25, 6.0, 2.6, 15.0, PLASTER_WHITE).block(18.18, 3.8, z, 0.2, 5.2, 1.8, 18.0, [52.0, 58.0, 68.0]);
    }
    for z in [-6.8, 0.0, 6.8] {
        mesh.block(18.05, 10.8, z, 0.25, 2.7, 2.7, 15.0, PLASTER_WHITE).block(18.18, 11.2, z, 0.2, 1.9, 1.9, 18.0, [52.0, 58.0, 68.0]);
    }
    for z in [-12.4, 12.4] {
        mesh.block(8.05, 3.4, z, 0.25, 6.0, 2.8, 15.0, PLASTER_WHITE)
            .block(8.18, 3.8, z, 0.2, 5.2, 2.0, 18.0, [52.0, 58.0, 68.0])
            .block(8.05, 10.8, z, 0.25, 2.7, 2.8, 15.0, PLASTER_WHITE)
            .block(8.18, 11.2, z, 0.2, 1.9, 2.0, 18.0, [52.0, 58.0, 68.0]);
    }
    for z in [-8.7, 8.7] {
        mesh.block(17.9, 1.0, z, 0.8, 15.0, 0.9, 15.0, PLASTER_WHITE);
    }
    for z in [-15.2, -9.6, 9.6, 15.2] {
        mesh.block(8.0, 1.0, z, 0.7, 15.0, 0.8, 15.0, PLASTER_WHITE);
    }
    mesh.block(19.6, 13.4, 0.0, 4.0, 1.8, 18.0, 15.0, PLASTER_WHITE).pediment(
        19.6,
        15.2,
        0.0,
        18.4,
        4.2,
        4.0,
        15.0,
        cathedral_cream,
        PI / 2.0,
    );
    add_window_row(mesh, 18.06, 4.4, -6.6, 0.0, 4.4, 4.0, 1.8, 4.6, false);
    for side in [1.0, -1.0] {
        add_window_row(mesh, -8.4, 3.4, side * 15.55, 4.2, 0.0, 4.0, 1.8, 4.4, true);
        add_window_row(mesh, -8.4, 10.6, side * 15.55, 4.2, 0.0, 4.0, 1.6, 2.6, false);
        add_window_row(mesh, 10.6, 3.4, side * 9.05, 3.6, 0.0, 2.0, 1.6, 4.4, true);
    }
    let add_domed_drum = |mesh: &mut MeshBuilder, x: f64, z: f64, radius: f64, drum_height: f64, window_count: f64| {
        mesh.lathe(
            x,
            17.0,
            z,
            &[[radius, 0.0], [radius, drum_height], [radius * 1.12, drum_height + 0.3], [radius * 1.12, drum_height + 0.9]],
            15.0,
            cathedral_cream,
            LatheOptions::segments(28),
        );
        for i in (0..window_count as i32).map(f64::from) {
            let angle = ((i + 0.5) / window_count) * PI * 2.0;
            mesh.bar(
                [x + cos(angle) * (radius + 0.02), 19.0, z + sin(angle) * (radius + 0.02)],
                [x + cos(angle) * (radius + 0.02), 17.0 + drum_height - 1.2, z + sin(angle) * (radius + 0.02)],
                radius * 0.13,
                18.0,
                [40.0, 46.0, 54.0],
            )
            .bar(
                [x + cos(angle + PI / window_count) * (radius + 0.12), 17.0, z + sin(angle + PI / window_count) * (radius + 0.12)],
                [
                    x + cos(angle + PI / window_count) * (radius + 0.12),
                    17.0 + drum_height,
                    z + sin(angle + PI / window_count) * (radius + 0.12),
                ],
                radius * 0.07,
                15.0,
                PLASTER_WHITE,
            );
        }
        mesh.dome(x, 17.9 + drum_height, z, radius * 1.06, radius * 1.05, 3.0, dome_green, LatheOptions::default())
            .lathe(
                x,
                17.6 + drum_height + radius * 1.02,
                z,
                &[[radius * 0.24, 0.0], [radius * 0.22, radius * 0.36], [radius * 0.3, radius * 0.42]],
                15.0,
                cathedral_cream,
                LatheOptions::segments(12),
            )
            .onion(x, 17.5 + drum_height + radius * 1.42, z, radius * 0.24, radius * 0.62, 11.0, LAMP_GOLD, OnionOptions::default());
    };
    add_domed_drum(mesh, -2.0, 0.0, 6.0, 9.5, 12.0);
    for side_x in [1.0, -1.0] {
        for side_z in [1.0, -1.0] {
            add_domed_drum(mesh, -2.0 + side_x * 8.2, side_z * 8.2, 2.7, 6.4, 8.0);
        }
    }
    mesh.solid(0.0, 0.0, 36.0, 18.0).solid(-2.0, 0.0, 20.0, 31.0).solid(20.4, 0.0, 2.0, 16.0);
    for i in (0..34).map(f64::from) {
        let angle = (i / 34.0) * PI * 2.0;
        let x = cos(angle) * 36.0;
        let z = sin(angle) * 31.0;
        let cannon_color = [48.0, 58.0, 52.0];
        if z.abs() < 3.0 {
            continue;
        }
        mesh.block(x, 0.0, z, 1.6, 0.5, 1.6, 2.0, PEDESTAL_GRANITE);
        for offset in [-0.42, 0.0, 0.42] {
            mesh.lathe(
                x + offset * sin(angle),
                0.5,
                z - offset * cos(angle),
                &[[0.2, 0.0], [0.17, 1.6], [0.2, 1.65], [0.2, 1.8], [0.1, 1.8]],
                23.0,
                cannon_color,
                LatheOptions::segments(8),
            );
        }
        let next_angle = ((i + 1.0) / 34.0) * PI * 2.0;
        for chain_y in [1.1, 1.7] {
            mesh.bar(
                [x, chain_y, z],
                [cos((angle + next_angle) / 2.0) * 36.0, chain_y - 0.42, sin((angle + next_angle) / 2.0) * 31.0],
                0.05,
                23.0,
                cannon_color,
            )
            .bar(
                [cos((angle + next_angle) / 2.0) * 36.0, chain_y - 0.42, sin((angle + next_angle) / 2.0) * 31.0],
                [cos(next_angle) * 36.0, chain_y, sin(next_angle) * 31.0],
                0.05,
                23.0,
                cannon_color,
            );
        }
    }
}
