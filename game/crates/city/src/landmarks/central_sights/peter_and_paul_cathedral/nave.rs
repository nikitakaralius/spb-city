use super::kit::{BASE_YAW, ROOF_COLOR, WHITE, YELLOW, add_winged_ornament};
use crate::landmarks::facade_kit::{WindowStyle, add_window};
use shared::geometry::{MeshBuilder, WallSlab, add_wall_slab};
use std::f64::consts::PI;

/// Стены и двускатная крыша со ступенью.
pub fn add_nave_body(builder: &mut MeshBuilder) {
    builder
        .block(2.0, 0.0, 0.0, 58.0, 15.0, 29.0, 15.0, YELLOW)
        .block(2.0, 15.0, 0.0, 59.5, 1.0, 30.5, 15.0, WHITE)
        .block(4.0, 16.0, 0.0, 50.0, 3.0, 17.0, 15.0, YELLOW)
        .pediment(4.0, 19.0, 0.0, 18.0, 3.4, 50.0, 15.0, YELLOW, PI / 2.0)
        .block(31.0, 0.0, 0.0, 3.0, 17.0, 20.0, 15.0, YELLOW)
        .pediment(31.0, 17.0, 0.0, 20.0, 5.0, 3.0, 15.0, WHITE, PI / 2.0);
    let roof_vertex = |builder: &mut MeshBuilder, vx: f64, vy: f64, vz: f64, roof_side: f64| {
        builder.add_vertex([vx, vy, vz], [0.0, 0.95, roof_side * 0.3], 3.0, ROOF_COLOR, [vz, vx])
    };
    for side in [1.0, -1.0] {
        let lower_slope = [
            roof_vertex(builder, -22.0, 16.0, side * 15.2, side),
            roof_vertex(builder, 31.0, 16.0, side * 15.2, side),
            roof_vertex(builder, 31.0, 19.4, side * 8.4, side),
            roof_vertex(builder, -22.0, 19.4, side * 8.4, side),
        ];
        let upper_slope = [
            roof_vertex(builder, -21.0, 18.9, side * 9.4, side),
            roof_vertex(builder, 29.2, 18.9, side * 9.4, side),
            roof_vertex(builder, 29.2, 22.7, 0.0, side),
            roof_vertex(builder, -21.0, 22.7, 0.0, side),
        ];
        for quad in [lower_slope, upper_slope] {
            if side > 0.0 {
                builder.add_quad(quad);
            } else {
                builder.add_quad([quad[1], quad[0], quad[3], quad[2]]);
            }
        }
    }
}

/// Окна и пилястры вдоль боковых стен.
pub fn add_nave_windows(builder: &mut MeshBuilder, nave_origin: [f64; 2]) {
    for turn in [0.0, 180.0] {
        builder.at(nave_origin[0], -nave_origin[1], BASE_YAW + turn);
        for i in 0..8 {
            let x = (f64::from(i) - 3.5) * 6.8;
            add_window(
                builder,
                x,
                3.2,
                2.5,
                8.6,
                14.5,
                WindowStyle {
                    arch_rise: 1.25,
                    frame_color: WHITE,
                    panes: [4.0, 9.0],
                    frame_width: 0.35,
                    segments: 10,
                    has_sill: true,
                    ..WindowStyle::default()
                },
            );
            add_winged_ornament(builder, x, 12.05, 14.75, 0.9, WHITE, 15.0);
            add_wall_slab(builder, WallSlab::new(x, 12.6, 2.0, 0.9, 14.5, 14.7, WHITE));
            if i != 0 {
                add_wall_slab(builder, WallSlab::new(x - 3.4, 0.8, 1.1, 14.2, 14.5, 14.9, WHITE));
            }
        }
        add_wall_slab(builder, WallSlab::new(0.0, 0.0, 58.0, 0.9, 14.4, 14.9, [176.0, 166.0, 150.0]).of(2.0));
    }
}
