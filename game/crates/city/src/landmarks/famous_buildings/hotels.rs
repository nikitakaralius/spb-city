use crate::landmarks::city_landmarks::sign_text::add_sign_text;
use crate::landmarks::facade_kit::arch_outline;
use crate::landmarks::{align_to_edge, align_to_edge_with_offset};
use shared::geometry::{MeshBuilder, Polygon, SlabFaces, WallSlab, add_flat_polygon, add_wall_slab};
use shared::js;

use crate::landmarks::famous_buildings::kit::DARK_GLASS;

/// Гостиница «Москва» с вывеской на крыше
pub fn build_hotel_moskva(builder: &mut MeshBuilder) {
    let wall_color = [196.0, 198.0, 198.0];
    let dark_color = [104.0, 106.0, 110.0];
    let outline = [
        [3884.6, -1630.8],
        [3889.8, -1628.8],
        [3896.0, -1643.4],
        [3957.2, -1617.0],
        [3969.2, -1609.2],
        [3981.6, -1597.8],
        [3989.0, -1588.0],
        [3993.6, -1580.8],
        [3996.4, -1574.4],
        [4000.8, -1561.4],
        [4003.4, -1547.8],
        [4017.8, -1403.8],
        [4002.2, -1402.4],
    ];
    let wall_height = 33.4;
    for i in 2..outline.len() - 1 {
        let wall_length = align_to_edge_with_offset(builder, outline[i], outline[i + 1], 0.35);
        let bay_count = js::max(1.0, js::round(wall_length / 5.6));
        let bay_width = wall_length / bay_count;
        add_wall_slab(
            builder,
            WallSlab::new(0.0, 0.0, wall_length + 0.3, wall_height, -0.6, 0.0, wall_color).showing(SlabFaces::SIDES | SlabFaces::TOP),
        );
        add_flat_polygon(
            builder,
            Polygon::new(&arch_outline(0.0, 0.5, wall_length, 4.6, 0.0, 6), 0.05, DARK_GLASS).of(18.0).tiled([bay_count * 3.0, 3.0]),
        );
        add_wall_slab(
            builder,
            WallSlab::new(0.0, 5.0, wall_length + 0.8, 0.35, 0.0, 3.4, dark_color).of(17.0).showing(SlabFaces::TOP | SlabFaces::BOTTOM),
        );
        add_wall_slab(builder, WallSlab::new(0.0, 5.35, wall_length + 0.2, 1.9, 0.0, 0.3, wall_color));
        add_flat_polygon(
            builder,
            Polygon {
                alpha: 191.0,
                ..Polygon::new(&arch_outline(0.0, 7.6, wall_length, 15.2, 0.0, 6), 0.05, [62.0, 78.0, 96.0])
                    .of(18.0)
                    .tiled([bay_count * 4.0, 8.0])
            },
        );
        for i2 in 0..=bay_count as usize {
            if (i2 as f64) < bay_count || i == outline.len() - 2 {
                add_wall_slab(
                    builder,
                    WallSlab::new((i2 as f64 - bay_count / 2.0) * bay_width, 7.2, 0.9, 16.0, 0.0, 0.55, wall_color)
                        .showing(SlabFaces::SIDES),
                );
            }
        }
        for y in [7.3, 11.4, 15.0, 18.8, 22.6] {
            add_wall_slab(builder, WallSlab::new(0.0, y, wall_length + 0.2, 0.55, 0.0, 0.35, wall_color));
        }
        let window_count = js::max(1.0, js::round(wall_length / 2.8));
        let window_width = wall_length / window_count;
        add_flat_polygon(
            builder,
            Polygon::new(&arch_outline(0.0, 23.4, wall_length, 3.0, 0.0, 6), 0.06, DARK_GLASS).of(18.0).tiled([window_count * 2.0, 2.0]),
        );
        for i in 0..window_count as usize {
            let x = (i as f64 + 0.5 - window_count / 2.0) * window_width;
            add_wall_slab(builder, WallSlab::new(x, 23.6, 1.5, 2.6, 0.0, 1.1, wall_color));
            add_flat_polygon(builder, Polygon::new(&arch_outline(x, 23.9, 1.1, 2.0, 0.0, 6), 1.14, DARK_GLASS).of(18.0).tiled([1.0, 2.0]));
        }
        add_wall_slab(builder, WallSlab::new(0.0, 26.6, wall_length + 0.5, 0.9, 0.0, 0.9, wall_color));
        add_flat_polygon(
            builder,
            Polygon {
                alpha: 191.0,
                ..Polygon::new(&arch_outline(0.0, 27.6, wall_length, 4.4, 0.0, 6), 0.3, [58.0, 76.0, 98.0])
                    .of(18.0)
                    .tiled([window_count * 2.0, 3.0])
            },
        );
        add_wall_slab(builder, WallSlab::new(0.0, 32.0, wall_length + 0.7, 1.4, -0.6, 0.9, wall_color));
    }
    align_to_edge(builder, outline[3], outline[2]);
    align_to_edge_with_offset(builder, outline[2], outline[3], -3.0);
    add_sign_text(builder, "ОТЕЛЬ", 40.6, 0.0, 2.0, 1.9, 0.16, 19.0, [96.0, 120.0, 220.0]);
    add_sign_text(builder, "МОСКВА", 35.4, 0.0, 4.4, 4.6, 0.34, 19.0, [84.0, 110.0, 226.0]);
    for i in 0..8 {
        builder
            .bar([-14.0 + i as f64 * 4.0, wall_height - 0.6, -0.2], [-14.0 + i as f64 * 4.0, 40.4, -0.2], 0.07, 23.0, [70.0, 72.0, 76.0])
            .bar([-14.0 + i as f64 * 4.0, 39.0, -0.2], [-14.0 + i as f64 * 4.0, wall_height - 0.6, -4.0], 0.06, 23.0, [70.0, 72.0, 76.0]);
    }
    for y in [35.4, 40.6] {
        builder.bar([-15.0, y, -0.2], [15.0, y, -0.2], 0.06, 23.0, [70.0, 72.0, 76.0]);
    }
}

/// Гостиница «Прибалтийская» с вывеской
pub fn build_pribaltiyskaya_hotel(builder: &mut MeshBuilder) {
    let wall_color = [128.0, 118.0, 110.0];
    let dark_color = [84.0, 78.0, 76.0];
    let base_height = 6.5;
    let roof_height = 49.4;
    let outline = [
        [-5728.2, 4.4],
        [-5720.8, -12.0],
        [-5657.0, 3.2],
        [-5655.6, 0.0],
        [-5659.0, -1.6],
        [-5637.0, -50.0],
        [-5633.6, -48.6],
        [-5632.2, -51.8],
        [-5685.6, -89.8],
        [-5678.2, -106.2],
        [-5616.8, -62.4],
        [-5571.8, -53.2],
        [-5579.2, -36.8],
        [-5613.8, -44.0],
        [-5615.2, -40.8],
        [-5612.0, -39.2],
        [-5634.4, 10.0],
        [-5637.6, 8.6],
        [-5639.0, 11.8],
        [-5610.8, 33.0],
        [-5618.2, 49.4],
        [-5655.0, 21.6],
    ];
    for i in 0..outline.len() {
        let from = outline[i];
        let to = outline[(i + 1) % outline.len()];
        let wall_length = align_to_edge_with_offset(builder, from, to, 0.5);
        if wall_length < 14.0 {
            add_wall_slab(
                builder,
                WallSlab::new(0.0, base_height, wall_length + 0.9, roof_height - base_height, -0.9, 0.0, dark_color)
                    .showing(SlabFaces::SIDES | SlabFaces::TOP),
            );
            continue;
        }
        if wall_length < 20.0 {
            for i in 0..3 {
                let x = (i as f64 - 1.0) * wall_length / 3.0;
                add_wall_slab(
                    builder,
                    WallSlab::new(
                        x,
                        base_height,
                        wall_length / 3.0 - 0.7,
                        roof_height - base_height + (if i == 1 { 1.4 } else { 0.0 }),
                        -0.9,
                        1.5,
                        wall_color,
                    ),
                );
                for k in 0..5 {
                    add_wall_slab(
                        builder,
                        WallSlab::new(
                            x + (k as f64 - 2.0) * wall_length / 19.0,
                            base_height + 1.0,
                            0.28,
                            roof_height - base_height - 3.0,
                            1.4,
                            1.75,
                            dark_color,
                        )
                        .showing(SlabFaces::SIDES),
                    );
                }
            }
            continue;
        }
        let bay_count = js::round(wall_length / 3.4);
        let bay_width = wall_length / bay_count;
        add_wall_slab(
            builder,
            WallSlab::new(0.0, base_height, wall_length, roof_height - base_height, -0.9, 0.0, wall_color)
                .showing(SlabFaces::SIDES | SlabFaces::TOP),
        );
        add_flat_polygon(
            builder,
            Polygon {
                alpha: 191.0,
                ..Polygon::new(
                    &arch_outline(0.0, base_height + 1.0, wall_length - 0.4, roof_height - base_height - 6.0, 0.0, 6),
                    0.05,
                    DARK_GLASS,
                )
                .of(18.0)
                .tiled([bay_count * 2.0, 28.0])
            },
        );
        let mut floor_y = base_height + 3.0;
        while floor_y < roof_height - 6.0 {
            add_wall_slab(builder, WallSlab::new(0.0, floor_y, wall_length - 0.2, 1.25, 0.0, 0.22, wall_color).showing(SlabFaces::TOP));
            floor_y += 2.95;
        }
        for i in 0..=bay_count as usize {
            add_wall_slab(
                builder,
                WallSlab::new(
                    (i as f64 - bay_count / 2.0) * bay_width,
                    base_height,
                    0.75,
                    roof_height - base_height - 3.0,
                    0.0,
                    0.75,
                    wall_color,
                )
                .showing(SlabFaces::SIDES),
            );
        }
        add_wall_slab(builder, WallSlab::new(0.0, roof_height - 5.0, wall_length + 0.4, 5.0, 0.0, 0.95, dark_color));
        for i in 0..bay_count as usize * 2 {
            add_wall_slab(
                builder,
                WallSlab::new((i as f64 + 0.5 - bay_count) * bay_width / 2.0, roof_height - 4.6, 0.3, 4.0, 0.9, 1.2, wall_color)
                    .showing(SlabFaces::SIDES),
            );
        }
    }
    align_to_edge(builder, [-5612.0, -39.2], [-5634.4, 10.0]);
    builder.block(0.0, roof_height - 1.0, -12.0, 50.0, 8.4, 18.0, 15.0, dark_color);
    for i in 0..16 {
        add_wall_slab(
            builder,
            WallSlab::new((i as f64 - 7.5) * 3.1, roof_height - 0.4, 0.5, 7.6, -3.1, -2.6, wall_color).showing(SlabFaces::SIDES),
        );
    }
    add_flat_polygon(
        builder,
        Polygon {
            alpha: 191.0,
            ..Polygon::new(&arch_outline(0.0, roof_height + 1.2, 46.0, 2.6, 0.0, 6), -2.9, DARK_GLASS).of(18.0).tiled([32.0, 2.0])
        },
    );
    add_sign_text(builder, "ПРИБАЛТИЙСКАЯ", roof_height + 8.0, -4.0, 3.2, 3.0, 0.24, 19.0, [110.0, 140.0, 226.0]);
    for i in 0..9 {
        builder.bar(
            [(i as f64 - 4.0) * 4.6, roof_height + 7.2, -4.2],
            [(i as f64 - 4.0) * 4.6, roof_height + 11.0, -4.2],
            0.07,
            23.0,
            [70.0, 72.0, 76.0],
        );
    }
    for rail_y in [8.2, 10.8] {
        builder.bar([-21.0, roof_height + rail_y, -4.2], [21.0, roof_height + rail_y, -4.2], 0.07, 23.0, [70.0, 72.0, 76.0]);
    }
    builder.bar([5.5, roof_height + 10.8, -4.2], [5.5, roof_height + 12.3, -4.2], 0.07, 23.0, [70.0, 72.0, 76.0]);
}
