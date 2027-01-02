use std::f64::consts::PI;

use crate::landmarks::align_to_edge;
use crate::landmarks::facade_kit::{ColumnStyle, FacadeBelt, FacadeSpec, WindowStyle, add_column, add_window, arch_outline, build_facade};
use shared::geometry::{LatheOptions, MeshBuilder, Polygon, add_flat_polygon};
use shared::js::{cos, sin};

/// Павильон метро «Площадь Восстания» с ротондой и шпилем
pub fn add_vosstaniya_station(mesh: &mut MeshBuilder) {
    let facade_cream = [220.0, 202.0, 150.0];
    let roof_grey = [150.0, 154.0, 152.0];
    let iron_black = [34.0, 36.0, 38.0];
    let center_x = 2490.8;
    let center_y = -830.8;
    let belts = [FacadeBelt::new(7.3, 0.3, 0.15), FacadeBelt::new(8.1, 0.35, 0.5), FacadeBelt::new(8.45, 0.75, 0.85)];
    let facade_style = FacadeSpec {
        wall_height: 9.2,
        depth: 0.35,
        wall_color: facade_cream,
        trim: facade_cream,
        plinth: Some((0.9, [150.0, 138.0, 120.0])),
        belts: &belts,
        ..FacadeSpec::default()
    };
    let cream_column = ColumnStyle::plain(facade_cream, 8);
    let east_arc =
        [[2496.2, -849.6], [2503.6, -846.8], [2509.2, -841.2], [2512.2, -833.8], [2512.0, -825.8], [2508.6, -818.6], [2504.8, -815.2]];
    let west_arc =
        [[2488.0, -811.4], [2480.4, -815.2], [2475.8, -820.8], [2473.6, -827.6], [2473.8, -835.0], [2476.8, -841.6], [2479.4, -844.0]];
    build_facade(mesh, &east_arc, &facade_style);
    build_facade(mesh, &west_arc, &facade_style);
    for (corner_a, corner_b, corner_c, corner_d) in [
        ([2479.4, -844.0], [2477.0, -853.4], [2494.0, -857.8], [2496.2, -849.6]),
        ([2504.8, -815.2], [2506.6, -808.4], [2489.4, -804.0], [2488.0, -811.4]),
    ] {
        for (start, end, bay_count) in [(corner_a, corner_b, 2.0), (corner_b, corner_c, 4.0), (corner_c, corner_d, 2.0)] {
            build_facade(mesh, &[start, end], &facade_style);
            let wall_length = align_to_edge(mesh, start, end);
            let bay_width = (wall_length - 0.9) / bay_count;
            for i in 0..=bay_count as i32 {
                let x = -wall_length / 2.0 + 0.45 + f64::from(i) * bay_width;
                add_column(
                    mesh,
                    x - (if f64::from(i) == bay_count { 0.5 } else { if i != 0 { 0.42 } else { -0.1 } }),
                    0.9,
                    0.55,
                    0.36,
                    6.4,
                    cream_column,
                );
                if i != 0 && f64::from(i) < bay_count {
                    add_column(mesh, x + 0.42, 0.9, 0.55, 0.36, 6.4, cream_column);
                }
                if f64::from(i) < bay_count {
                    add_window(
                        mesh,
                        x + bay_width / 2.0,
                        1.1,
                        1.9,
                        3.7,
                        0.35,
                        WindowStyle {
                            arch_rise: 0.95,
                            frame_color: facade_cream,
                            frame_width: 0.26,
                            panes: [2.0, 4.0],
                            ..WindowStyle::default()
                        },
                    );
                }
            }
        }
    }
    for [turn, face_distance] in [[81.4, 22.1], [-100.8, 18.0]] {
        mesh.at(center_x, center_y, turn)
            .block(0.0, 0.0, face_distance - 0.4, 8.6, 8.0, 1.4, 15.0, facade_cream)
            .block(0.0, 7.3, face_distance + 0.2, 9.2, 1.2, 2.2, 15.0, facade_cream)
            .block(0.0, 0.0, face_distance + 0.6, 9.0, 0.12, 2.4, 2.0, [150.0, 138.0, 120.0]);
        for column_x in [-3.8, -1.35, 1.35, 3.8] {
            mesh.column(column_x, 0.12, face_distance + 0.85, 0.36, 7.2, 15.0, facade_cream);
        }
        for door_x in [-2.55, 0.0, 2.55] {
            add_flat_polygon(mesh, Polygon::new(&arch_outline(door_x, 0.12, 1.7, 4.6, 0.85, 6), face_distance + 0.34, [104.0, 70.0, 44.0]));
            add_window(
                mesh,
                door_x,
                2.7,
                1.3,
                1.8,
                face_distance + 0.32,
                WindowStyle { arch_rise: 0.65, frame_color: facade_cream, frame_width: 0.1, panes: [2.0, 2.0], ..WindowStyle::default() },
            );
        }
        mesh.inscription("ПЛОЩАДЬ ВОССТАНИЯ", [0.0, 7.58, face_distance + 1.34], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.6, 17.0, iron_black);
        mesh.inscription("М", [0.0, 8.6, face_distance + 1.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 1.2, 19.0, [70.0, 130.0, 255.0]);
    }
    mesh.at(center_x, center_y, 0.0)
        .solid(0.0, 0.0, 40.0, 13.0)
        .solid(0.0, 0.0, 13.0, 40.0)
        .solid(0.0, 0.0, 33.0, 27.0)
        .solid(0.0, 0.0, 27.0, 33.0)
        .lathe(0.0, 9.1, 0.0, &[[20.9, 0.0], [11.0, 0.35]], 3.0, roof_grey, LatheOptions::segments(24));
    for [x, y] in [[2486.6, -849.4], [2497.4, -811.6]] {
        mesh.at(x, y, -14.5).block(0.0, 9.0, 0.0, 17.6, 0.2, 13.0, 3.0, roof_grey).solid(0.0, 0.0, 17.4, 13.0);
    }
    mesh.at(center_x, center_y, 0.0)
        .lathe(
            0.0,
            9.2,
            0.0,
            &[[11.3, 0.0], [11.3, 2.3], [11.7, 2.45], [11.7, 2.9], [9.0, 2.9]],
            15.0,
            facade_cream,
            LatheOptions::segments(32),
        )
        .lathe(0.0, 12.1, 0.0, &[[8.6, 0.0], [8.6, 4.6]], 15.0, facade_cream, LatheOptions::segments(32));
    for i in 0..20 {
        let angle = (f64::from(i) * PI) / 10.0;
        let window_angle = angle + PI / 20.0;
        mesh.column(cos(angle) * 10.5, 12.1, sin(angle) * 10.5, 0.4, 4.5, 15.0, facade_cream);
        if i & 1 != 0 {
            mesh.lathe(
                0.0,
                12.3,
                0.0,
                &[[8.66, 0.0], [8.66, 2.7]],
                18.0,
                [70.0, 84.0, 92.0],
                LatheOptions { start_angle: window_angle - 0.07, arc: Some(0.14), ..LatheOptions::segments(2) },
            );
        }
        mesh.bar(
            [cos(angle) * 10.9, 12.95, sin(angle) * 10.9],
            [cos(angle + PI / 10.0) * 10.9, 12.95, sin(angle + PI / 10.0) * 10.9],
            0.05,
            17.0,
            iron_black,
        );
    }
    mesh.lathe(
        0.0,
        16.6,
        0.0,
        &[[8.5, 0.0], [11.0, 0.0], [11.1, 0.8], [11.9, 1.2], [11.9, 1.6], [11.0, 1.75], [10.8, 2.3], [2.6, 3.0]],
        15.0,
        facade_cream,
        LatheOptions::segments(32),
    )
    .lathe(0.0, 19.4, 0.0, &[[2.3, 0.0], [1.9, 0.5], [1.0, 0.9], [0.75, 1.5]], 15.0, facade_cream, LatheOptions::segments(14))
    .lathe(
        0.0,
        20.9,
        0.0,
        &[[0.5, 0.0], [0.38, 0.5], [0.28, 0.7], [0.05, 8.0]],
        17.0,
        [176.0, 180.0, 182.0],
        LatheOptions::segments(8),
    );
}
