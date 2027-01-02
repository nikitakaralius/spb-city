use std::f64::consts::PI;

use crate::landmarks::facade_kit::{
    ColumnStyle, FacadeBelt, FacadeSpec, FloorRow, WindowStyle, add_column, add_pediment, add_window, arch_outline, build_facade,
};
use crate::landmarks::{add_clock_face, align_to_edge, align_to_edge_with_offset};
use shared::geometry::{LatheOptions, Medallion, MeshBuilder, Polygon, WallSlab, add_flat_polygon, add_medallion, add_wall_slab};
use shared::js;

use crate::landmarks::city_landmarks::sign_text::add_sign_text;
use crate::landmarks::famous_buildings::kit::{DARK_GLASS, IRON_BLACK};

/// Московский вокзал: аркады, башня с часами, вывеска
pub fn build_moscow_station(builder: &mut MeshBuilder) {
    let wall_color = [236.0, 204.0, 142.0];
    let white = [244.0, 240.0, 228.0];
    let roof_gray = [92.0, 96.0, 100.0];
    let facade_start = [2613.8, -975.4];
    let facade_end = [2545.2, -987.6];
    let facade_spec = FacadeSpec {
        depth: 0.5,
        wall_color,
        trim: white,
        back: 10.0,
        roof: Some(roof_gray),
        panes: Some([3.0, 6.0]),
        plinth: Some((0.9, [150.0, 132.0, 122.0])),
        ..FacadeSpec::default()
    };
    build_facade(
        builder,
        &[facade_start, facade_end],
        &FacadeSpec {
            wall_height: 16.4,
            bay_width: 4.6,
            start_margin: 1.2,
            end_margin: 1.2,
            floor_rows: &[FloorRow::new(1.3, 2.5, 5.6).arched(1.25)],
            belts: &[
                FacadeBelt::new(7.6, 0.4, 0.16),
                FacadeBelt::new(8.0, 0.35, 0.6),
                FacadeBelt::new(8.4, 0.9, 0.14),
                FacadeBelt::new(13.9, 0.7, 0.12),
                FacadeBelt::new(14.6, 0.4, 0.6),
                FacadeBelt::new(15.0, 0.6, 1.0),
                FacadeBelt::new(15.6, 0.9, 0.3),
            ],
            ..facade_spec
        },
    );
    let facade_length = align_to_edge(builder, facade_start, facade_end);
    let bay_count = js::round((facade_length - 2.4) / 4.6);
    let bay_width = (facade_length - 2.4) / bay_count;
    for i in 0..=bay_count as usize {
        let x = -facade_length / 2.0 + 1.2 + i as f64 * bay_width;
        add_column(builder, x, 0.9, 0.85, 0.36, 6.7, ColumnStyle::plain(white, 8));
        add_wall_slab(builder, WallSlab::new(x, 9.2, 0.9, 4.8, 0.5, 0.8, white));
        add_wall_slab(builder, WallSlab::new(x, 13.9, 1.1, 1.1, 0.5, 1.1, white));
        if (i as f64) < bay_count {
            let arch_x = x + bay_width / 2.0;
            add_flat_polygon(builder, Polygon::new(&arch_outline(arch_x, 9.8, 2.9, 3.3, 0.0, 6), 0.52, white));
            for side in [1.0, -1.0] {
                add_flat_polygon(
                    builder,
                    Polygon::new(&arch_outline(arch_x + side * 0.72, 10.0, 1.0, 2.9, 0.0, 6), 0.58, DARK_GLASS).of(18.0).tiled([2.0, 3.0]),
                );
            }
            add_medallion(builder, [arch_x, 8.85, 0.64], [0.5, 0.32], Medallion::Oval(white), 0.2, 7);
        }
    }
    build_facade(
        builder,
        &[[2638.4, -978.6], [2626.0, -975.8], [2614.0, -977.4]],
        &FacadeSpec {
            back: 7.0,
            wall_height: 12.6,
            bay_width: 4.0,
            floor_rows: &[FloorRow::new(1.4, 1.6, 3.4).arched(0.8), FloorRow::new(7.4, 1.5, 2.8)],
            belts: &[FacadeBelt::new(5.8, 0.4, 0.2), FacadeBelt::new(11.2, 0.4, 0.3), FacadeBelt::new(11.8, 0.7, 0.8)],
            ..facade_spec
        },
    );
    build_facade(
        builder,
        &[[2545.6, -990.2], [2534.4, -992.0], [2524.2, -1001.8], [2519.6, -1014.8]],
        &FacadeSpec {
            back: 7.0,
            wall_height: 12.6,
            bay_width: 4.0,
            floor_rows: &[FloorRow::new(1.4, 1.6, 3.4).arched(0.8), FloorRow::new(7.4, 1.5, 2.8)],
            belts: &[FacadeBelt::new(5.8, 0.4, 0.2), FacadeBelt::new(11.2, 0.4, 0.3), FacadeBelt::new(11.8, 0.7, 0.8)],
            ..facade_spec
        },
    );
    align_to_edge_with_offset(builder, facade_start, facade_end, -3.6);
    let tower_center = builder.to_scene(0.0, 0.0);
    let facade_yaw = js::atan2(facade_end[1] - facade_start[1], facade_end[0] - facade_start[0]) / (PI / 180.0);
    builder
        .block(0.0, 15.6, 0.0, 8.6, 4.8, 8.6, 15.0, wall_color)
        .block(0.0, 20.4, 0.0, 9.4, 0.5, 9.4, 15.0, white)
        .block(0.0, 20.9, 0.0, 7.2, 8.6, 7.2, 15.0, wall_color)
        .block(0.0, 29.5, 0.0, 8.2, 0.5, 8.2, 15.0, white)
        .block(0.0, 30.0, 0.0, 8.8, 0.35, 8.8, 3.0, roof_gray);
    for face in 0..4 {
        builder.at(tower_center[0], -tower_center[1], facade_yaw + face as f64 * 90.0);
        for side in [1.0, -1.0] {
            add_window(
                builder,
                side * 1.2,
                17.0,
                1.1,
                2.4,
                4.3,
                WindowStyle { panes: [2.0, 3.0], frame_color: white, frame_width: 0.2, ..WindowStyle::default() },
            );
            add_wall_slab(builder, WallSlab::new(side * 3.2, 20.9, 0.8, 8.6, 3.6, 3.85, white));
            add_wall_slab(builder, WallSlab::new(side * 3.7, 15.6, 0.9, 4.8, 4.3, 4.5, white));
        }
        add_clock_face(builder, 0.0, 26.0, 3.66, 1.55);
        add_pediment(builder, 0.0, 28.2, 4.0, 0.8, 3.6, 4.1, white, true);
        add_window(
            builder,
            0.0,
            21.7,
            1.2,
            1.9,
            3.6,
            WindowStyle { panes: [2.0, 2.0], frame_color: white, frame_width: 0.2, ..WindowStyle::default() },
        );
    }
    builder.at(tower_center[0], -tower_center[1], facade_yaw).lathe(
        0.0,
        30.3,
        0.0,
        &[[5.0, 0.0], [4.0, 1.2], [1.2, 2.4], [0.5, 3.0], [0.1, 3.2], [0.08, 9.4]],
        3.0,
        roof_gray,
        LatheOptions { flat: true, start_angle: PI / 4.0, ..LatheOptions::segments(4) },
    );
    align_to_edge(builder, facade_start, facade_end);
    for (text, text_x) in [("МОСКОВСКИЙ", -19.6), ("ВОКЗАЛ", 17.0)] {
        let point = builder.to_scene(text_x, 0.6);
        builder.at(point[0], -point[1], facade_yaw);
        add_sign_text(builder, text, 17.3, 0.0, 1.9, 2.0, 0.13, 19.0, [120.0, 170.0, 250.0]);
        let half_width = text.chars().count() as f64;
        builder.bar([-half_width, 17.1, -0.1], [half_width, 17.1, -0.1], 0.05, 23.0, IRON_BLACK);
        for i in 0..4 {
            builder.bar(
                [(i as f64 - 1.5) * half_width * 0.62, 15.9, -0.1],
                [(i as f64 - 1.5) * half_width * 0.62, 18.6, -0.1],
                0.05,
                23.0,
                IRON_BLACK,
            );
        }
        builder.bar([-half_width, 18.4, -0.1], [half_width, 18.4, -0.1], 0.05, 23.0, IRON_BLACK);
        align_to_edge(builder, facade_start, facade_end);
    }
}
