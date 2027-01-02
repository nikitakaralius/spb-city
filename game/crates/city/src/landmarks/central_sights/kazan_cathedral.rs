use super::kit::{GILDED_COLOR, SHOP_GLASS};
use crate::landmarks::add_guard;
use crate::landmarks::facade_kit::{WindowStyle, add_roof_statue, add_window, arch_outline};
use shared::geometry::{
    LatheOptions, Medallion, MeshBuilder, OnionOptions, Polygon, Rgb, WallSlab, add_flat_polygon, add_medallion, add_wall_slab,
};
use shared::js::{cos, sin};
use shared::landmarks::statues::{ColumnShaft, add_column_shaft};
use std::f64::consts::PI;

/// Казанский собор с куполом и колоннадами.
pub fn build_kazan_cathedral(builder: &mut MeshBuilder) {
    const LIGHT_STONE: Rgb = [172.0, 158.0, 132.0];
    const MID_STONE: Rgb = [156.0, 142.0, 118.0];
    const DARK_STONE: Rgb = [138.0, 126.0, 106.0];
    const ROOF_GRAY: Rgb = [104.0, 112.0, 112.0];
    const DOME_GREEN: Rgb = [104.0, 136.0, 128.0];
    const COLONNADE_Z: f64 = -78.0;
    builder.at(489.2, -538.2, -16.5);
    builder
        .block(0.0, 0.0, 0.0, 74.0, 17.0, 19.0, 15.0, MID_STONE)
        .block(0.0, 0.0, 0.0, 21.0, 17.0, 54.0, 15.0, MID_STONE)
        .block(0.0, 17.0, 0.0, 76.0, 2.4, 21.0, 15.0, LIGHT_STONE)
        .block(0.0, 17.0, 0.0, 23.0, 2.4, 56.0, 15.0, LIGHT_STONE)
        .block(0.0, 19.4, 0.0, 70.0, 3.0, 15.0, 15.0, MID_STONE)
        .block(0.0, 19.4, 0.0, 16.0, 3.0, 50.0, 15.0, MID_STONE)
        .block(0.0, 22.4, 0.0, 72.0, 0.3, 17.0, 3.0, ROOF_GRAY)
        .block(0.0, 22.4, 0.0, 18.0, 0.3, 52.0, 3.0, ROOF_GRAY);
    for side in [1.0, -1.0] {
        builder
            .lathe(
                side * 37.0,
                0.0,
                0.0,
                &[[9.4, 0.0], [9.4, 17.0], [10.0, 17.4], [10.0, 19.0]],
                15.0,
                MID_STONE,
                LatheOptions::segments(24),
            )
            .dome(side * 37.0, 19.0, 0.0, 9.0, 3.0, 3.0, ROOF_GRAY, LatheOptions::default());
        for front in [1.0, -1.0] {
            for i in 0..5 {
                let x = side * (14.0 + f64::from(i) * 4.8);
                builder.at(489.2, -538.2, -16.5 + (if front > 0.0 { 0.0 } else { 180.0 }));
                add_window(
                    builder,
                    x,
                    4.0,
                    2.0,
                    7.4,
                    9.5,
                    WindowStyle { arch_rise: 1.0, frame_color: LIGHT_STONE, panes: [3.0, 6.0], ..WindowStyle::default() },
                );
                add_wall_slab(builder, WallSlab::new(x + 2.4, 1.2, 1.0, 15.6, 9.5, 9.8, LIGHT_STONE));
            }
        }
        builder.at(489.2, -538.2, -16.5);
    }
    for turn in [0.0, 180.0] {
        builder.at(489.2, -538.2, -16.5 + turn);
        builder.block(0.0, 0.0, 32.0, 25.0, 1.2, 12.0, 2.0, [150.0, 136.0, 122.0]).block(
            0.0,
            0.0,
            38.8,
            22.0,
            0.7,
            1.8,
            2.0,
            [150.0, 136.0, 122.0],
        );
        for row_z in [36.4, 32.0] {
            for i in 0..6 {
                add_column_shaft(
                    builder,
                    [(f64::from(i) - 2.5) * 4.2, 1.2, row_z],
                    0.76,
                    13.0,
                    15.0,
                    LIGHT_STONE,
                    ColumnShaft { is_fluted: true, ..ColumnShaft::default() },
                );
            }
        }
        add_wall_slab(builder, WallSlab::new(0.0, 1.2, 21.0, 13.6, 27.0, 27.1, DARK_STONE));
        add_flat_polygon(builder, Polygon::new(&arch_outline(0.0, 1.2, 4.4, 8.6, 0.0, 6), 27.2, LIGHT_STONE));
        add_flat_polygon(builder, Polygon::new(&arch_outline(0.0, 1.2, 3.4, 8.0, 0.0, 6), 27.26, [72.0, 78.0, 66.0]).of(23.0));
        for x in [-7.4, 7.4] {
            add_flat_polygon(builder, Polygon::new(&arch_outline(x, 3.0, 2.8, 6.0, 1.4, 6), 27.2, [104.0, 96.0, 82.0]));
            add_roof_statue(builder, x, 3.0, 27.7, 2.6, [82.0, 84.0, 72.0], u32::from(x > 0.0));
        }
        for x in [-7.4, 0.0, 7.4] {
            add_wall_slab(builder, WallSlab::new(x, 11.0, 4.4, 1.8, 27.1, 27.3, LIGHT_STONE));
        }
        builder.block(0.0, 14.2, 32.0, 24.4, 1.1, 11.4, 15.0, LIGHT_STONE).block(0.0, 15.3, 32.0, 24.0, 1.4, 11.0, 15.0, MID_STONE).block(
            0.0,
            16.7,
            32.0,
            25.6,
            0.7,
            12.6,
            15.0,
            LIGHT_STONE,
        );
        builder.pediment(0.0, 17.4, 32.0, 25.6, 4.8, 12.6, 15.0, LIGHT_STONE, 0.0);
        add_flat_polygon(builder, Polygon::new(&[[-10.2, 17.9], [10.2, 17.9], [0.0, 21.7]], 38.34, MID_STONE));
        add_medallion(builder, [0.0, 19.3, 38.36], [0.75, 0.75], Medallion::Oval(GILDED_COLOR), 0.15, 12);
        for i in 0..14 {
            let angle = (f64::from(i) / 14.0) * 6.2832;
            let ray_vertex = |builder: &mut MeshBuilder, ray_radius: f64, ray_angle: f64| {
                builder.add_vertex(
                    [cos(ray_angle) * ray_radius, 19.3 + sin(ray_angle) * ray_radius * 0.75, 38.42],
                    [0.0, 0.0, 1.0],
                    11.0,
                    GILDED_COLOR,
                    [0.0, 0.0],
                )
            };
            let corners = [ray_vertex(builder, 0.8, angle - 0.09), ray_vertex(builder, 0.8, angle + 0.09), ray_vertex(builder, 2.1, angle)];
            builder.add_indices(&corners);
        }
    }
    builder.at(489.2, -538.2, -16.5);
    builder.lathe(
        0.0,
        22.0,
        0.0,
        &[[10.6, 0.0], [10.6, 2.2], [9.0, 2.3], [9.0, 13.6], [10.0, 14.0], [10.0, 15.4], [9.5, 15.6], [9.5, 16.8]],
        15.0,
        LIGHT_STONE,
        LatheOptions::segments(40),
    );
    for i in 0..16 {
        let angle = (f64::from(i) / 16.0) * PI * 2.0;
        let between = angle + PI / 16.0;
        builder.block(cos(angle) * 9.2, 24.2, sin(angle) * 9.2, 0.9, 11.6, 0.9, 15.0, MID_STONE);
        builder.lathe(
            0.0,
            26.4,
            0.0,
            &[[9.1, 0.0], [9.1, 7.0]],
            18.0,
            SHOP_GLASS,
            LatheOptions { start_angle: between - 0.1, arc: Some(0.2), ..LatheOptions::segments(2) },
        );
    }
    {
        let mut dome_profile = Vec::new();
        for i in 0..=9 {
            let angle = (f64::from(i) / 9.0) * 1.36;
            dome_profile.push([cos(angle) * 9.3, sin(angle) * 10.4]);
        }
        builder.lathe(0.0, 38.8, 0.0, &dome_profile, 17.0, DOME_GREEN, LatheOptions::segments(32));
        for i in 0..16 {
            let angle = (f64::from(i) / 16.0) * 6.2832;
            for k in 0..9 {
                builder.bar(
                    [cos(angle) * dome_profile[k][0], 38.85 + dome_profile[k][1], sin(angle) * dome_profile[k][0]],
                    [cos(angle) * dome_profile[k + 1][0], 38.85 + dome_profile[k + 1][1], sin(angle) * dome_profile[k + 1][0]],
                    0.17,
                    17.0,
                    [128.0, 158.0, 150.0],
                );
            }
        }
    }
    builder
        .lathe(
            0.0,
            48.7,
            0.0,
            &[[2.3, 0.0], [2.1, 0.8], [1.7, 1.0], [1.7, 4.0], [2.1, 4.3], [1.2, 5.4]],
            15.0,
            LIGHT_STONE,
            LatheOptions::segments(12),
        )
        .onion(0.0, 54.0, 0.0, 1.5, 3.0, 11.0, GILDED_COLOR, OnionOptions::default());
    const INNER_RADIUS: f64 = 45.0;
    const OUTER_RADIUS: f64 = 57.0;
    const FROM_ANGLE: f64 = 0.16;
    const TO_ANGLE: f64 = 1.31;
    for side in [1.0, -1.0] {
        for i in 0..=12 {
            let angle = FROM_ANGLE + 0.04 + (f64::from(i) / 12.0) * (TO_ANGLE - FROM_ANGLE - 0.06);
            for radius in [INNER_RADIUS, INNER_RADIUS + 4.0, OUTER_RADIUS - 4.0, OUTER_RADIUS] {
                add_column_shaft(
                    builder,
                    [side * cos(angle) * radius, 1.1, COLONNADE_Z + sin(angle) * radius],
                    0.64,
                    12.5,
                    15.0,
                    LIGHT_STONE,
                    ColumnShaft { is_fluted: true, ..ColumnShaft::default() },
                );
            }
        }
        let arc_options = LatheOptions {
            start_angle: if side > 0.0 { FROM_ANGLE } else { PI - TO_ANGLE },
            arc: Some(TO_ANGLE - FROM_ANGLE),
            ..LatheOptions::segments(22)
        };
        builder
            .lathe(
                0.0,
                0.0,
                COLONNADE_Z,
                &[[OUTER_RADIUS + 1.6, 0.0], [OUTER_RADIUS + 1.6, 1.1], [INNER_RADIUS - 1.6, 1.1], [INNER_RADIUS - 1.6, 0.0]],
                2.0,
                [150.0, 136.0, 122.0],
                arc_options,
            )
            .lathe(
                0.0,
                13.6,
                COLONNADE_Z,
                &[
                    [INNER_RADIUS - 0.8, 0.0],
                    [OUTER_RADIUS + 0.8, 0.0],
                    [OUTER_RADIUS + 0.8, 1.4],
                    [OUTER_RADIUS + 0.6, 1.5],
                    [OUTER_RADIUS + 0.6, 2.6],
                    [OUTER_RADIUS + 1.5, 2.8],
                    [OUTER_RADIUS + 1.5, 3.4],
                    [INNER_RADIUS - 1.5, 3.4],
                    [INNER_RADIUS - 1.5, 2.8],
                    [INNER_RADIUS - 0.6, 2.6],
                    [INNER_RADIUS - 0.6, 1.5],
                    [INNER_RADIUS - 0.8, 1.4],
                    [INNER_RADIUS - 0.8, 0.0],
                ],
                15.0,
                LIGHT_STONE,
                arc_options,
            );
        for radius in [INNER_RADIUS - 0.8, OUTER_RADIUS + 0.8] {
            builder.lathe(
                0.0,
                18.4,
                COLONNADE_Z,
                &[[radius - 0.2, -1.4], [radius + 0.2, -1.4], [radius + 0.2, 0.0], [radius - 0.2, 0.0], [radius - 0.2, -1.4]],
                15.0,
                MID_STONE,
                arc_options,
            );
        }
        let pavilion_x = side * 51.0;
        const PAVILION_Z: f64 = COLONNADE_Z + 2.5;
        for side_x in [-1.0, 1.0] {
            for side_z in [-1.0, 1.0] {
                builder.block(pavilion_x + side_x * 7.0, 0.0, PAVILION_Z + side_z * 4.6, 3.2, 14.2, 3.2, 15.0, MID_STONE);
            }
        }
        for side in [-1.0, 1.0] {
            builder.columns(
                [pavilion_x - 3.4, PAVILION_Z + side * 4.9],
                [pavilion_x + 3.4, PAVILION_Z + side * 4.9],
                3,
                1.1,
                0.66,
                12.8,
                15.0,
                LIGHT_STONE,
            );
            builder.at(489.2, -538.2, -16.5);
            for i in 0..7 {
                add_guard(
                    builder,
                    [pavilion_x + (f64::from(i) - 3.0) * 1.2, 17.2, PAVILION_Z + side * 5.85],
                    0.75,
                    15.0,
                    LIGHT_STONE,
                    false,
                );
            }
        }
        builder
            .block(pavilion_x, 0.0, PAVILION_Z, 18.4, 1.1, 13.2, 2.0, [150.0, 136.0, 122.0])
            .block(pavilion_x, 13.9, PAVILION_Z, 17.8, 2.4, 12.8, 15.0, LIGHT_STONE)
            .block(pavilion_x, 16.3, PAVILION_Z, 18.8, 0.6, 13.8, 15.0, LIGHT_STONE)
            .block(pavilion_x, 16.9, PAVILION_Z, 16.6, 2.8, 11.4, 15.0, MID_STONE)
            .block(pavilion_x, 19.7, PAVILION_Z, 17.4, 0.5, 12.2, 15.0, LIGHT_STONE);
        for side in [-1.0, 1.0] {
            builder.solid(pavilion_x + side * 7.0, PAVILION_Z, 3.4, 12.6);
        }
    }
    builder.solid(0.0, 0.0, 76.0, 21.0).solid(0.0, 0.0, 23.0, 56.0);
}
