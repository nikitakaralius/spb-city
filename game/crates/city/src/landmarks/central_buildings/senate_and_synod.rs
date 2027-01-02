use super::kit::{BRONZE_DARK, GRANITE_RED, STUCCO_WHITE};
use crate::landmarks::align_to_edge;
use crate::landmarks::facade_kit::{
    ColumnStyle, Facade, FacadeBelt, FacadeSpec, FloorRow, StripFaces, WindowBay, WindowOrnament, WindowStyle, add_balustrade, add_column,
    add_pediment, add_roof_statue, add_window, arch_outline, build_facade,
};
use shared::geometry::{
    ArchOptions, LatheOptions, Medallion, MeshBuilder, Polygon, Rgb, SlabFaces, WallSlab, add_flat_polygon, add_medallion, add_wall_slab,
};
use shared::js::{cos, min, round, sin};
use shared::landmarks::statues::{FigureOptions, add_statue};
use std::f64::consts::PI;

/// Сенат и Синод с аркой над Галерной улицей.
pub fn add_senate_and_synod(mesh: &mut MeshBuilder) {
    const FACADE_YELLOW: Rgb = [232.0, 196.0, 120.0];
    const FACADE_HEIGHT: f64 = 17.6;
    let facade_style = FacadeSpec {
        wall_height: FACADE_HEIGHT,
        depth: 0.4,
        wall_color: FACADE_YELLOW,
        trim: STUCCO_WHITE,
        bay_width: 4.2,
        plinth: Some((1.5, GRANITE_RED)),
        belts: &[
            FacadeBelt::new(5.9, 0.4, 0.3),
            FacadeBelt::new(6.3, 0.25, 0.14),
            FacadeBelt::new(14.9, 0.35, 0.16),
            FacadeBelt::new(16.2, 0.35, 0.5),
            FacadeBelt::new(16.55, 1.05, 0.95),
        ],
        floor_rows: &[
            FloorRow::new(2.2, 1.5, 2.1).under(WindowOrnament::Keystone),
            FloorRow::new(7.2, 1.55, 3.3).under(WindowOrnament::Shelf),
            FloorRow::new(12.1, 1.4, 1.5),
        ],
        ..FacadeSpec::default()
    };
    let blank_style = FacadeSpec { floor_rows: &[], ..facade_style };
    let add_rusticated_base = |mesh: &mut MeshBuilder, facade: &Facade| {
        facade.strip(mesh, 0.0, 0.46, 1.5, 5.9, FACADE_YELLOW, 2.0, StripFaces::FRONT_ONLY);
    };
    let add_pavilion = |mesh: &mut MeshBuilder, start: [f64; 2], end: [f64; 2], has_statues: bool| {
        let facade = build_facade(mesh, &[start, end], &FacadeSpec { start_margin: 0.1, end_margin: 0.1, ..blank_style });
        add_rusticated_base(mesh, &facade);
        let pavilion_width = align_to_edge(mesh, start, end);
        for side in [1.0, -1.0] {
            let column_x = side * (pavilion_width / 2.0 - 0.75);
            add_wall_slab(
                mesh,
                WallSlab::new((side * pavilion_width) / 2.0, 0.0, 0.6, 17.6, -1.9, 0.4, FACADE_YELLOW).showing(SlabFaces::SIDES),
            );
            add_wall_slab(mesh, WallSlab::new(column_x, 1.5, 1.5, 4.6, 0.4, 1.5, FACADE_YELLOW));
            add_wall_slab(mesh, WallSlab::new(column_x, 0.0, 1.6, 1.5, 0.4, 1.65, GRANITE_RED).of(2.0));
            add_column(mesh, column_x, 6.1, 1.0, 0.45, 8.8, ColumnStyle::plain(STUCCO_WHITE, 7));
            add_wall_slab(
                mesh,
                WallSlab::new(column_x, 14.9, 1.4, 2.7, 0.4, 1.7, STUCCO_WHITE).showing(SlabFaces::SIDES | SlabFaces::BOTTOM),
            );
            if has_statues {
                add_wall_slab(mesh, WallSlab::new(column_x, 17.6, 1.2, 1.0, 0.1, 1.5, STUCCO_WHITE));
                add_statue(
                    mesh,
                    [column_x, 18.55, 0.85],
                    1.15,
                    PI / 2.0,
                    23.0,
                    BRONZE_DARK,
                    FigureOptions { has_robe: true, has_wings: true, ..FigureOptions::default() },
                );
            }
        }
        add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 7.0, 1.7, 4.0, 0.85, 6), 0.44, [214.0, 176.0, 104.0]));
        add_wall_slab(mesh, WallSlab::new(0.0, 6.6, 1.8, 0.5, 0.4, 0.95, STUCCO_WHITE));
        add_roof_statue(mesh, 0.0, 7.1, 0.62, 1.25, STUCCO_WHITE, 0);
        add_wall_slab(mesh, WallSlab::new(0.0, 12.1, 1.9, 1.9, 0.4, 0.5, STUCCO_WHITE).showing(SlabFaces::FRONT_ONLY));
        add_medallion(mesh, [0.0, 13.05, 0.5], [0.7, 0.7], Medallion::Oval(STUCCO_WHITE), 0.2, 9);
        pavilion_width
    };
    let add_loggia = |mesh: &mut MeshBuilder, start: [f64; 2], end: [f64; 2]| {
        let facade = build_facade(mesh, &[start, end], &blank_style);
        add_rusticated_base(mesh, &facade);
        let loggia_width = align_to_edge(mesh, start, end);
        let arch_width = min(3.6, loggia_width - 1.2);
        add_window(
            mesh,
            0.0,
            2.4,
            arch_width * 0.8,
            2.0,
            0.4,
            WindowStyle { arch_rise: arch_width * 0.4, frame_color: STUCCO_WHITE, panes: [4.0, 3.0], ..WindowStyle::default() },
        );
        for window_x in [-arch_width * 0.36, 0.0, arch_width * 0.36] {
            add_window(
                mesh,
                window_x,
                7.0,
                if window_x != 0.0 { arch_width * 0.17 } else { arch_width * 0.34 },
                3.6,
                0.4,
                WindowStyle {
                    frame_color: STUCCO_WHITE,
                    frame_width: 0.16,
                    panes: [if window_x != 0.0 { 1.0 } else { 2.0 }, 4.0],
                    ..WindowStyle::default()
                },
            );
        }
        add_wall_slab(mesh, WallSlab::new(0.0, 10.9, arch_width + 0.9, 0.4, 0.4, 0.95, STUCCO_WHITE));
        add_window(
            mesh,
            0.0,
            11.6,
            arch_width * 0.72,
            arch_width * 0.36,
            0.4,
            WindowStyle {
                arch_rise: arch_width * 0.36,
                frame_color: STUCCO_WHITE,
                frame_width: 0.3,
                panes: [4.0, 2.0],
                ..WindowStyle::default()
            },
        );
        add_balustrade(mesh, -loggia_width / 2.0 + 0.2, loggia_width / 2.0 - 0.2, 6.3, 0.95, STUCCO_WHITE, 0.95, 0.55);
    };
    let add_central_portico = |mesh: &mut MeshBuilder, start: [f64; 2], end: [f64; 2], width_scale: f64, has_steps: f64| {
        let segment_width = align_to_edge(mesh, start, end);
        let half_width = 13.6 * width_scale;
        const COLUMN_COUNT: f64 = 8.0;
        add_wall_slab(mesh, WallSlab::new(0.0, 0.0, half_width * 2.0, 1.5, 0.4, 1.6, GRANITE_RED).of(2.0));
        add_wall_slab(mesh, WallSlab::new(0.0, 1.5, half_width * 2.0, 4.5, 0.4, 1.5, FACADE_YELLOW).of(2.0));
        add_wall_slab(mesh, WallSlab::new(0.0, 5.95, half_width * 2.0 + 0.3, 0.45, 0.4, 1.75, STUCCO_WHITE));
        for i in 0..9 {
            let x = ((f64::from(i) - 4.0) * half_width * 2.0) / 9.3;
            let is_door = has_steps != 0.0 && (f64::from(i) - 4.0).abs() < 2.0;
            add_window(
                mesh,
                x,
                if is_door { 1.5 } else { 2.3 },
                if is_door { 1.7 } else { 1.5 },
                if is_door { 3.3 } else { 2.1 },
                1.5,
                if
                /*bool*/
                is_door {
                    WindowStyle { frame_color: [112.0, 78.0, 48.0], frame_width: 0.14, panes: [2.0, 4.0], ..WindowStyle::default() }
                } else {
                    WindowStyle { frame_color: STUCCO_WHITE, panes: [2.0, 3.0], ..WindowStyle::default() }
                },
            );
            add_medallion(mesh, [x, 5.35, 1.55], [0.24, 0.36], Medallion::Oval(STUCCO_WHITE), 0.14, 7);
            add_window(
                mesh,
                x,
                7.3,
                1.6,
                3.2,
                0.4,
                WindowStyle { frame_color: STUCCO_WHITE, panes: [2.0, 4.0], frame_width: 0.24, ..WindowStyle::default() },
            );
            add_pediment(mesh, x, 11.1, 2.7, 0.75, 0.4, 0.85, STUCCO_WHITE, false);
            add_window(
                mesh,
                x,
                12.7,
                1.35,
                1.4,
                0.4,
                WindowStyle { frame_color: STUCCO_WHITE, panes: [2.0, 2.0], ..WindowStyle::default() },
            );
        }
        for i in 0..COLUMN_COUNT as u32 {
            let x = ((f64::from(i) - 3.5) * half_width * 2.0) / 8.6;
            add_column(mesh, x, 6.4, 1.15, 0.46, 8.5, ColumnStyle::plain(STUCCO_WHITE, 8));
        }
        for side in [1.0, -1.0] {
            add_wall_slab(mesh, WallSlab::new(side * (half_width - 0.45), 6.4, 0.9, 8.5, 0.4, 0.7, STUCCO_WHITE).showing(SlabFaces::SIDES));
            add_wall_slab(mesh, WallSlab::new(side * (half_width - 0.45), 13.9, 1.1, 1.0, 0.4, 0.85, STUCCO_WHITE));
        }
        add_balustrade(mesh, -half_width + 0.2, half_width - 0.2, 6.4, 1.55, STUCCO_WHITE, 0.95, 0.6);
        add_wall_slab(
            mesh,
            WallSlab::new(0.0, 14.9, half_width * 2.0 + 0.2, 1.35, 0.4, 1.75, STUCCO_WHITE).showing(SlabFaces::SIDES | SlabFaces::BOTTOM),
        );
        add_wall_slab(mesh, WallSlab::new(0.0, 16.25, half_width * 2.0 + 1.0, 0.4, 0.4, 2.1, STUCCO_WHITE));
        add_wall_slab(
            mesh,
            WallSlab::new(0.0, 16.65, half_width * 2.0 + 1.8, 0.95, 0.4, 2.5, STUCCO_WHITE).showing(SlabFaces::SIDES | SlabFaces::BOTTOM),
        );
        for [width_share, y, tier_height] in [[1.0, 17.6, 1.1], [0.72, 18.7, 0.75], [0.45, 19.45, 1.35]] {
            mesh.block(0.0, y, -0.1, half_width * 2.0 * width_share, tier_height, 2.6, 15.0, FACADE_YELLOW);
            mesh.block(0.0, y + tier_height - 0.2, -0.1, half_width * 2.0 * width_share + 0.5, 0.28, 3.1, 15.0, STUCCO_WHITE);
        }
        add_wall_slab(mesh, WallSlab::new(0.0, 18.3, half_width * 0.74, 2.0, 1.15, 1.3, FACADE_YELLOW).showing(SlabFaces::FRONT_ONLY));
        add_medallion(mesh, [0.0, 19.35, 1.3], [0.85, 0.85], Medallion::Oval(STUCCO_WHITE), 0.3, 10);
        for side in [1.0, -1.0] {
            add_medallion(mesh, [side * 2.4, 19.2, 1.3], [1.9, 0.55], Medallion::Oval(STUCCO_WHITE), 0.22, 8);
        }
        if has_steps != 0.0 {
            for i in 0..4 {
                mesh.block(
                    0.0,
                    0.0,
                    2.6 + f64::from(i) * 0.4,
                    9.6 - 0.0 * f64::from(i),
                    1.45 - f64::from(i) * 0.36,
                    2.2 + f64::from(i) * 0.8,
                    2.0,
                    GRANITE_RED,
                );
            }
            for side in [1.0, -1.0] {
                mesh.block(side * 5.4, 0.0, 3.1, 1.2, 2.0, 3.4, 2.0, GRANITE_RED)
                    .beam([side * 5.9, 0.0, 2.6], [side * 5.9, 1.6, 2.6], [0.1, 1.0], [0.1, 1.0], 2.0, GRANITE_RED)
                    .plate(
                        [[side * 6.0, 0.0, 3.8], [side * 12.5, 0.0, 3.8], [side * 12.5, 0.35, 3.8], [side * 6.0, 1.95, 3.8]],
                        2.0,
                        GRANITE_RED,
                    );
                mesh.face(
                    [[side * 6.0, 1.45, 1.7], [side * 12.5, 0.05, 1.7], [side * 12.5, 0.05, 3.8], [side * 6.0, 1.45, 3.8]],
                    [0.0, 1.0, 0.0],
                    2.0,
                    GRANITE_RED,
                );
            }
            mesh.solid(0.0, 2.6, 12.4, 2.6);
        }
        segment_width
    };
    let senate_points = [
        [-729.4, -463.4],
        [-732.4, -459.2],
        [-733.6, -460.2],
        [-737.2, -455.4],
        [-735.8, -454.4],
        [-738.8, -450.4],
        [-740.0, -451.2],
        [-771.2, -407.6],
        [-769.6, -406.6],
        [-772.4, -402.6],
        [-773.8, -403.6],
        [-777.4, -398.4],
        [-776.0, -397.4],
        [-779.0, -393.0],
    ];
    let synod_points = [
        [-784.6, -385.8],
        [-787.6, -381.4],
        [-789.0, -382.6],
        [-792.4, -377.8],
        [-790.8, -376.8],
        [-794.0, -372.4],
        [-795.4, -373.4],
        [-826.2, -330.0],
        [-824.8, -329.0],
        [-827.8, -324.8],
        [-829.4, -325.8],
        [-832.8, -320.8],
        [-831.2, -319.6],
        [-834.2, -315.6],
    ];
    for points in [senate_points, synod_points] {
        add_pavilion(mesh, points[0], points[1], points == synod_points);
        add_loggia(mesh, points[2], points[3]);
        add_pavilion(mesh, points[4], points[5], points == synod_points);
        let [portico_start, portico_end] = [points[6], points[7]];
        let facade = build_facade(
            mesh,
            &[portico_start, portico_end],
            &FacadeSpec { skip: Some(&|bay: WindowBay| bay.index > 2 && bay.index < bay.count - 3), ..facade_style },
        );
        add_rusticated_base(mesh, &facade);
        add_central_portico(mesh, portico_start, portico_end, 1.0, 1.0);
        add_pavilion(mesh, points[8], points[9], points == senate_points);
        add_loggia(mesh, points[10], points[11]);
        add_pavilion(mesh, points[12], points[13], points == senate_points);
    }
    let corner_path =
        [[-835.6, -316.6], [-839.2, -312.6], [-843.6, -309.6], [-849.0, -308.2], [-854.4, -307.6], [-859.2, -308.8], [-864.6, -311.4]];
    let corner_facade =
        build_facade(mesh, &corner_path, &FacadeSpec { bay_width: 3.9, start_margin: 0.6, end_margin: 0.6, ..facade_style });
    add_rusticated_base(mesh, &corner_facade);
    for i in 0..=8 {
        corner_facade.go(mesh, 0.7 + ((corner_facade.total_length() - 1.4) * f64::from(i)) / 8.0);
        add_column(mesh, 0.0, 6.4, 1.1, 0.45, 8.5, ColumnStyle::plain(STUCCO_WHITE, 7));
        add_wall_slab(mesh, WallSlab::new(0.0, 1.5, 1.3, 4.9, 0.4, 1.6, FACADE_YELLOW));
        add_wall_slab(mesh, WallSlab::new(0.0, 14.9, 1.3, 2.7, 0.4, 1.7, STUCCO_WHITE).showing(SlabFaces::SIDES | SlabFaces::BOTTOM));
    }
    corner_facade.strip(mesh, -1.2, 0.6, 17.6, 18.9, FACADE_YELLOW, 15.0, StripFaces::ALL);
    corner_facade.strip(mesh, -1.4, 0.9, 18.9, 19.2, STUCCO_WHITE, 15.0, StripFaces::ALL);
    add_pavilion(mesh, [-865.6, -310.2], [-869.8, -313.6], false);
    add_loggia(mesh, [-868.8, -314.6], [-873.2, -318.0]);
    add_pavilion(mesh, [-874.2, -316.8], [-878.4, -320.0], false);
    let facade = build_facade(mesh, &[[-877.4, -321.2], [-895.2, -334.8]], &facade_style);
    add_rusticated_base(mesh, &facade);
    add_pavilion(mesh, [-896.2, -333.4], [-900.2, -336.6], false);
    build_facade(mesh, &[[-899.2, -337.8], [-903.8, -341.4]], &FacadeSpec { start_margin: 0.8, ..facade_style });
    let facade = build_facade(mesh, &[[-788.4, -498.6], [-729.4, -463.4]], &facade_style);
    add_rusticated_base(mesh, &facade);
    mesh.at(-782.6, -390.4, 125.4);
    mesh.arch(
        0.0,
        0.0,
        -4.2,
        [10.6, 17.6, 13.5],
        [7.6, 13.6],
        15.0,
        FACADE_YELLOW,
        ArchOptions { inner: Some([236.0, 224.0, 196.0]), ..ArchOptions::default() },
    );
    for side in [1.0, -1.0] {
        mesh.at(-782.6, -390.4, 125.4 + (if side > 0.0 { 0.0 } else { 180.0 }));
        let face_depth = if side > 0.0 { 2.55 } else { 10.95 };
        add_wall_slab(mesh, WallSlab::new(0.0, 14.9, 10.8, 0.4, face_depth, face_depth + 0.5, STUCCO_WHITE));
        add_wall_slab(mesh, WallSlab::new(0.0, 16.2, 11.0, 0.35, face_depth, face_depth + 0.8, STUCCO_WHITE));
        add_wall_slab(mesh, WallSlab::new(0.0, 16.55, 11.6, 1.05, face_depth, face_depth + 1.3, STUCCO_WHITE));
        for i in 0..10 {
            let angle = (f64::from(i) / 10.0) * PI;
            let next_angle = ((f64::from(i) + 1.0) / 10.0) * PI;
            let to_unit = |angle: f64| [cos(angle), sin(angle)];
            let from = to_unit(angle);
            let to = to_unit(next_angle);
            add_flat_polygon(
                mesh,
                Polygon::new(
                    &[
                        [from[0] * 3.8, 9.8 + from[1] * 3.8],
                        [from[0] * 4.4, 9.8 + from[1] * 4.4],
                        [to[0] * 4.4, 9.8 + to[1] * 4.4],
                        [to[0] * 3.8, 9.8 + to[1] * 3.8],
                    ],
                    face_depth + 0.12,
                    STUCCO_WHITE,
                ),
            );
        }
        for flank in [1.0, -1.0] {
            add_wall_slab(mesh, WallSlab::new(flank * 4.3, 9.3, 1.4, 0.5, face_depth, face_depth + 0.4, STUCCO_WHITE));
            add_medallion(mesh, [flank * 4.0, 14.0, face_depth + 0.05], [1.0, 0.7], Medallion::Oval(STUCCO_WHITE), 0.3, 8);
        }
    }
    mesh.at(-782.6, -390.4, 125.4);
    for [width, y, tier_height] in [[30.0, 17.6, 2.5], [17.0, 20.1, 0.45], [13.5, 20.55, 0.45], [10.0, 21.0, 0.45]] {
        mesh.block(0.0, y, 1.1, width, tier_height, 3.0, 15.0, FACADE_YELLOW).block(
            0.0,
            y + tier_height - 0.18,
            1.1,
            width + 0.4,
            0.24,
            3.5,
            15.0,
            STUCCO_WHITE,
        );
    }
    for [relief_x, relief_width] in [[0.0, 8.0], [-11.4, 4.0], [11.4, 4.0]] {
        add_wall_slab(
            mesh,
            WallSlab::new(relief_x, 18.0, relief_width, 1.7, 2.6, 2.7, [240.0, 226.0, 190.0]).showing(SlabFaces::FRONT_ONLY),
        );
        let figure_count = round(relief_width / 0.62);
        for i in 0..figure_count as u32 {
            add_roof_statue(mesh, relief_x + (f64::from(i) - (figure_count - 1.0) / 2.0) * 0.62, 18.05, 2.7, 0.86, STUCCO_WHITE, i & 3);
        }
    }
    mesh.block(0.0, 21.4, 1.1, 6.0, 0.4, 2.2, 15.0, STUCCO_WHITE);
    for side in [1.0, -1.0] {
        add_statue(
            mesh,
            [side * 1.5, 22.7, 1.1],
            1.15,
            PI / 2.0,
            23.0,
            BRONZE_DARK,
            FigureOptions { is_seated: true, has_robe: true, ..FigureOptions::default() },
        );
    }
    mesh.lathe(
        0.0,
        21.8,
        1.1,
        &[[0.75, 0.0], [0.5, 0.5], [0.7, 1.0], [0.62, 1.7], [0.35, 2.1], [0.12, 2.7]],
        23.0,
        BRONZE_DARK,
        LatheOptions::segments(9),
    );
}
