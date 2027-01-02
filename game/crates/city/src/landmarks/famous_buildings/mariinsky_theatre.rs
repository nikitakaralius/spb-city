use std::f64::consts::PI;

use crate::landmarks::align_to_edge;
use crate::landmarks::facade_kit::{ColumnStyle, WindowStyle, add_balustrade, add_column, add_pediment, add_urn, add_window, arch_outline};
use shared::geometry::{
    LatheOptions, Medallion, MeshBuilder, Polygon, SlabFaces, WallSlab, add_flat_polygon, add_medallion, add_wall_slab,
};
use shared::js;

use crate::landmarks::famous_buildings::kit::{DARK_GLASS, IRON_BLACK};
// ../facade-kit/build-winter-palace-facades.ts: addUrn

/// Мариинский театр: фасад, боковые башни, купол
pub fn build_mariinsky_theatre(builder: &mut MeshBuilder) {
    let wall_green = [148.0, 182.0, 160.0];
    let dark_green = [132.0, 166.0, 146.0];
    let white = [226.0, 224.0, 212.0];
    let roof_color = [132.0, 146.0, 150.0];
    let front_width = align_to_edge(builder, [-1067.0, -1485.2], [-1076.4, -1464.6]);
    builder.block(0.0, 0.0, -2.6, front_width, 17.0, 5.6, 15.0, wall_green);
    add_wall_slab(builder, WallSlab::new(0.0, 0.0, front_width, 0.8, 0.1, 0.5, [150.0, 142.0, 132.0]).of(2.0));
    for i in 0..6 {
        add_wall_slab(
            builder,
            WallSlab::new(0.0, 0.9 + i as f64 * 0.62, front_width, 0.1, 0.2, 0.34, dark_green).showing(SlabFaces::SIDES),
        );
    }
    for i in -2..=2 {
        let i = f64::from(i);
        let x = i * 4.4;
        if i.abs() < 2.0 {
            add_flat_polygon(builder, Polygon::new(&arch_outline(x, 0.2, 2.5, 3.6, 0.0, 6), 0.42, white));
            add_flat_polygon(builder, Polygon::new(&arch_outline(x, 0.2, 2.0, 3.3, 0.0, 6), 0.46, [122.0, 78.0, 42.0]));
            add_flat_polygon(builder, Polygon::new(&arch_outline(x, 1.5, 1.5, 1.6, 0.0, 6), 0.5, DARK_GLASS).of(18.0).tiled([2.0, 2.0]));
        } else {
            add_window(builder, x, 1.4, 1.2, 2.0, 0.3, WindowStyle { frame_color: white, panes: [2.0, 2.0], ..WindowStyle::default() });
        }
        add_window(
            builder,
            x,
            6.2,
            2.3,
            4.4,
            0.2,
            WindowStyle {
                arch_rise: 1.15,
                frame_color: white,
                frame_width: 0.5,
                depth: 0.25,
                panes: [3.0, 5.0],
                segments: 8,
                ..WindowStyle::default()
            },
        );
        add_medallion(builder, [x, 11.0, 0.5], [0.4, 0.45], Medallion::Oval(white), 0.2, 7);
        for side in [1.0, -1.0] {
            add_window(
                builder,
                x + side * 0.68,
                11.9,
                0.95,
                1.9,
                0.2,
                WindowStyle { frame_color: white, frame_width: 0.16, panes: [1.0, 2.0], ..WindowStyle::default() },
            );
        }
    }
    add_wall_slab(builder, WallSlab::new(0.0, 5.1, front_width, 0.7, 0.2, 0.7, white));
    for i in 0..6 {
        let x = (i as f64 - 2.5) * 4.4;
        add_column(builder, x, 5.8, 0.75, 0.42, 8.3, ColumnStyle::plain(white, 8));
    }
    add_wall_slab(builder, WallSlab::new(0.0, 14.1, front_width, 0.5, 0.2, 1.3, white));
    add_wall_slab(builder, WallSlab::new(0.0, 14.6, front_width, 0.8, 0.2, 1.0, wall_green));
    add_wall_slab(builder, WallSlab::new(0.0, 15.4, front_width + 0.4, 0.5, 0.2, 1.8, white));
    for i in 0..28 {
        add_wall_slab(
            builder,
            WallSlab::new((i as f64 - 13.5) * 0.8, 15.0, 0.35, 0.4, 1.0, 1.5, white).showing(SlabFaces::SIDES | SlabFaces::TOP),
        );
    }
    add_balustrade(builder, -front_width / 2.0, front_width / 2.0, 15.9, 1.2, white, 1.3, 0.55);
    for i in -2..=2 {
        let i = f64::from(i);
        add_wall_slab(builder, WallSlab::new(i * 4.4, 15.9, 0.8, 1.5, 0.8, 1.6, white));
        add_urn(builder, i * 4.4, 17.4, 1.2, 1.0, white);
    }
    builder.block(0.0, 4.5, 2.4, front_width + 1.6, 0.25, 4.0, 17.0, [70.0, 78.0, 82.0]);
    for i in 0..7 {
        builder.bar([(i as f64 - 3.0) * 3.7, 4.7, 4.2], [(i as f64 - 3.0) * 3.7, 6.4, 0.5], 0.05, 17.0, IRON_BLACK);
    }
    for side in [1.0, -1.0] {
        let pavilion_x = side * (front_width / 2.0 + 3.2);
        let front_z = 2.3;
        builder.block(pavilion_x, 0.0, -2.0, 6.8, 16.0, 8.6, 15.0, wall_green).block(
            pavilion_x,
            0.0,
            -2.0,
            7.1,
            0.8,
            9.0,
            2.0,
            [150.0, 142.0, 132.0],
        );
        add_wall_slab(builder, WallSlab::new(pavilion_x, 5.1, 7.2, 0.6, front_z, front_z + 0.4, white));
        add_wall_slab(builder, WallSlab::new(pavilion_x, 11.1, 7.1, 0.4, front_z, front_z + 0.35, white));
        add_wall_slab(builder, WallSlab::new(pavilion_x, 14.9, 7.2, 0.5, front_z, front_z + 0.5, white));
        add_wall_slab(builder, WallSlab::new(pavilion_x, 15.4, 7.8, 0.6, front_z - 0.2, front_z + 1.0, white));
        for i in 0..22 {
            for side in [1.0, -1.0] {
                if !(6..=7).contains(&i) {
                    add_wall_slab(
                        builder,
                        WallSlab::new(pavilion_x + side * 3.0, 0.95 + i as f64 * 0.62, 0.8, 0.42, front_z, front_z + 0.16, white)
                            .showing(SlabFaces::SIDES),
                    );
                }
            }
        }
        add_window(
            builder,
            pavilion_x,
            2.2,
            1.1,
            1.6,
            front_z,
            WindowStyle { frame_color: white, frame_width: 0.4, panes: [2.0, 2.0], ..WindowStyle::default() },
        );
        add_flat_polygon(builder, Polygon::new(&arch_outline(pavilion_x, 6.4, 2.2, 4.2, 1.1, 6), front_z + 0.1, white));
        add_flat_polygon(builder, Polygon::new(&arch_outline(pavilion_x, 6.5, 1.7, 3.9, 0.85, 6), front_z + 0.14, [112.0, 144.0, 124.0]));
        for side in [1.0, -1.0] {
            add_column(builder, pavilion_x + side * 1.55, 6.0, front_z + 0.35, 0.24, 4.8, ColumnStyle::plain(white, 7));
        }
        add_medallion(builder, [pavilion_x, 13.1, front_z + 0.1], [0.85, 0.85], Medallion::Oval(white), 0.12, 14);
        add_medallion(builder, [pavilion_x, 13.1, front_z + 0.2], [0.5, 0.5], Medallion::Oval(DARK_GLASS), 0.08, 12);
        add_pediment(builder, pavilion_x, 14.0, 2.8, 0.8, front_z, front_z + 0.4, white, false);
        builder.lathe(
            pavilion_x,
            16.0,
            -2.0,
            &[[5.2, 0.0], [4.4, 1.6], [2.4, 2.4], [2.3, 2.5]],
            3.0,
            roof_color,
            LatheOptions { flat: true, start_angle: PI / 4.0, ..LatheOptions::segments(4) },
        );
        for k in [-1.0, 0.0, 1.0] {
            add_medallion(
                builder,
                [pavilion_x + k * 1.5, 17.0 - k.abs() * 0.35, front_z + 0.2],
                [1.1, 0.75],
                Medallion::Oval([160.0, 164.0, 158.0]),
                0.6,
                8,
            );
        }
        for i in 0..5 {
            builder.bar(
                [pavilion_x + (i as f64 - 2.0) * 0.7, 18.3, -1.0],
                [pavilion_x + (i as f64 - 2.0) * 0.7, 20.6 - (i as f64 - 2.0).abs() * 0.4, -1.0],
                0.05,
                17.0,
                IRON_BLACK,
            );
        }
        builder.bar([pavilion_x - 1.5, 19.2, -1.0], [pavilion_x + 1.5, 19.2, -1.0], 0.05, 17.0, IRON_BLACK);
    }
    let hall_z = -30.0;
    builder
        .lathe(
            0.0,
            14.0,
            hall_z,
            &[[12.6, 0.0], [12.6, 7.4], [13.1, 7.6], [13.1, 8.1], [12.2, 8.2], [12.2, 11.2], [12.9, 11.5], [12.9, 12.0]],
            15.0,
            wall_green,
            LatheOptions::segments(40),
        )
        .lathe(0.0, 25.9, hall_z, &[[13.0, 0.0], [7.0, 3.0], [2.0, 4.2]], 3.0, roof_color, LatheOptions::segments(40));
    for i in 0..20 {
        let angle = i as f64 / 20.0 * 6.2832;
        let cos_a = js::cos(angle);
        let sin_a = js::sin(angle);
        builder
            .lathe(
                0.0,
                23.0,
                hall_z,
                &[[12.24, 0.0], [12.24, 1.7]],
                15.0,
                white,
                LatheOptions { start_angle: angle - 0.12, arc: Some(0.24), ..LatheOptions::segments(3) },
            )
            .lathe(
                0.0,
                23.2,
                hall_z,
                &[[12.3, 0.0], [12.3, 1.3]],
                18.0,
                DARK_GLASS,
                LatheOptions { start_angle: angle - 0.09, arc: Some(0.18), ..LatheOptions::segments(3) },
            );
        builder.bar([cos_a * 12.8, 25.9, hall_z + sin_a * 12.8], [cos_a * 12.8, 26.9, hall_z + sin_a * 12.8], 0.06, 17.0, IRON_BLACK);
    }
    builder.lathe(
        0.0,
        29.6,
        hall_z,
        &[[2.2, 0.0], [1.7, 0.5], [1.7, 2.4], [2.4, 2.8], [1.2, 3.8], [0.2, 4.2], [0.1, 6.0]],
        15.0,
        wall_green,
        LatheOptions::segments(16),
    );
}
