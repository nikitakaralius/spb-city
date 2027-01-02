use super::rostrum::add_rostrum;
use shared::geometry::{LatheOptions, MeshBuilder, Rgb};
use shared::js::{cos, sin};
use shared::landmarks::statues::{ArmPose, FigureOptions, add_statue};
use std::f64::consts::PI;

/// Две ростральные колонны с носами кораблей.
pub fn build_rostral_columns(builder: &mut MeshBuilder) {
    const BRICK_COLOR: Rgb = [138.0, 74.0, 60.0];
    const BRONZE_COLOR: Rgb = [92.0, 114.0, 102.0];
    for [x, y] in [[-496.3, 451.6], [-600.5, 626.2]] {
        let first_vertex = builder.vertex_count();
        builder.at(x, y, 31.0);
        const GRANITE_COLOR: Rgb = [166.0, 156.0, 146.0];
        builder
            .block(0.0, 0.0, 0.0, 14.0, 0.6, 14.0, 2.0, GRANITE_COLOR)
            .block(0.0, 0.6, 0.0, 13.0, 0.6, 13.0, 2.0, GRANITE_COLOR)
            .block(0.0, 1.2, 0.0, 8.0, 2.4, 8.0, 2.0, GRANITE_COLOR)
            .block(0.0, 3.6, 0.0, 6.4, 2.8, 6.4, 2.0, GRANITE_COLOR)
            .block(0.0, 6.2, 0.0, 6.9, 0.4, 6.9, 2.0, GRANITE_COLOR)
            .lathe(
                0.0,
                6.6,
                0.0,
                &[[2.6, 0.0], [2.5, 0.6], [2.15, 0.9], [1.85, 19.6], [2.0, 19.8], [2.1, 20.4]],
                15.0,
                BRICK_COLOR,
                LatheOptions::segments(24),
            )
            .block(0.0, 27.0, 0.0, 4.8, 0.5, 4.8, 15.0, BRONZE_COLOR)
            .block(0.0, 27.5, 0.0, 5.6, 0.45, 5.6, 15.0, BRONZE_COLOR);
        for side in 0..4 {
            builder.at(x, y, 31.0 + f64::from(side) * 90.0);
            for i in 0..=6 {
                builder.bar([(f64::from(i) - 3.0) * 0.87, 28.0, 2.6], [(f64::from(i) - 3.0) * 0.87, 29.0, 2.6], 0.05, 23.0, BRONZE_COLOR);
            }
            builder.bar([-2.65, 29.0, 2.6], [2.65, 29.0, 2.6], 0.06, 23.0, BRONZE_COLOR);
        }
        builder.at(x, y, 31.0).lathe(
            0.0,
            28.0,
            0.0,
            &[[1.1, 0.0], [0.5, 0.5], [0.4, 1.6], [1.4, 2.6], [1.7, 3.6], [1.5, 3.7], [0.1, 3.2]],
            23.0,
            BRONZE_COLOR,
            LatheOptions::segments(16),
        );
        let add_rostra_pair = |builder: &mut MeshBuilder, y2: f64, turn: f64, scale: f64| {
            builder.at(x, y, 31.0 + turn);
            add_rostrum(builder, y2, scale, BRONZE_COLOR);
        };
        for [tier, y] in [[0.0, 10.0], [1.0, 14.4], [0.0, 18.8], [1.0, 23.2]] {
            for turn in [0.0, 180.0] {
                add_rostra_pair(builder, y, tier * 90.0 + turn, 1.0);
            }
        }
        for turn in [45.0, 135.0, 225.0, 315.0] {
            add_rostra_pair(builder, 4.4, turn, 1.35);
        }
        for y2 in [12.4, 17.0] {
            for turn in [0.0, 180.0] {
                builder.at(x, y, 31.0 + turn + (if y2 > 13.0 { 0.0 } else { 90.0 }));
                builder
                    .bar([0.0, y2, 2.05], [0.0, y2 + 1.6, 2.05], 0.08, 23.0, BRONZE_COLOR)
                    .bar([-0.6, y2 + 0.5, 2.0], [0.0, y2, 2.1], 0.08, 23.0, BRONZE_COLOR)
                    .bar([0.6, y2 + 0.5, 2.0], [0.0, y2, 2.1], 0.08, 23.0, BRONZE_COLOR)
                    .bar([-0.4, y2 + 1.3, 2.05], [0.4, y2 + 1.3, 2.05], 0.06, 23.0, BRONZE_COLOR);
            }
        }
        for turn in [0.0, 180.0] {
            builder.at(x, y, 31.0 + turn).block(0.0, 1.2, 5.0, 3.2, 2.2, 2.6, 2.0, GRANITE_COLOR);
            add_statue(
                builder,
                [0.0, 4.95, 4.9],
                2.7,
                PI / 2.0,
                15.0,
                [214.0, 210.0, 200.0],
                FigureOptions { is_seated: true, has_robe: true, right_arm: ArmPose::Forward, has_beard: true, ..FigureOptions::default() },
            );
            builder.bar([-1.3, 3.3, 5.9], [-1.45, 9.2, 5.7], 0.07, 23.0, BRONZE_COLOR);
        }
        builder.at(x, y, 31.0).solid(0.0, 0.0, 13.0, 13.0);
        for i in first_vertex..builder.vertex_count() {
            if builder.mesh.positions[i * 4 + 1] > 6.0 {
                builder.mesh.colors[i * 4 + 3] = 236;
            }
        }
        for k in 0..4 {
            let angle = (f64::from(k) * PI) / 4.0;
            let dx = cos(angle) * 1.9;
            let dz = sin(angle) * 1.9;
            let quad = [[-1.0, 0.0], [1.0, 0.0], [1.0, 1.0], [-1.0, 1.0]].map(|[sx, sy]| {
                builder.add_vertex([sx * dx, 31.2 + sy * 6.4, sx * dz], [dz, 0.3, -dx], 32.0, [255.0, 160.0, 60.0], [sx, sy])
            });
            builder.add_quad(quad);
            builder.add_quad([quad[1], quad[0], quad[3], quad[2]]);
        }
    }
}
