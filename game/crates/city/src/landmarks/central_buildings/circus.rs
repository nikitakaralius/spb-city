use super::kit::{IVORY_WHITE, WINDOW_SLATE};
use crate::landmarks::align_to_edge;
use crate::landmarks::facade_kit::{
    ColumnStyle, FacadeBelt, FacadeSpec, FloorRow, WindowStyle, add_column, add_roof_statue, add_window, arch_outline, build_facade,
};
use shared::geometry::{
    LatheOptions, Medallion, MeshBuilder, Polygon, Rgb, SlabFaces, WallSlab, add_flat_polygon, add_medallion, add_wall_slab,
};
use shared::js::{cos, sin};
use shared::landmarks::statues::{ArmPose, FigureOptions, add_statue};
use std::f64::consts::PI;

/// Цирк на Фонтанке: фасады, скульптуры и большой купол.
pub fn add_circus(mesh: &mut MeshBuilder) {
    const FACADE_PINK: Rgb = [208.0, 164.0, 136.0];
    const TRIM_STONE: Rgb = [228.0, 214.0, 192.0];
    let facade_style = FacadeSpec {
        wall_height: 15.0,
        depth: 0.35,
        wall_color: FACADE_PINK,
        trim: TRIM_STONE,
        bay_width: 4.4,
        panes: Some([2.0, 4.0]),
        plinth: Some((1.0, [150.0, 138.0, 128.0])),
        floor_rows: &[FloorRow::new(1.4, 1.5, 2.6), FloorRow::new(6.4, 2.0, 5.0).arched(1.0)],
        belts: &[
            FacadeBelt::new(4.8, 0.5, 0.3),
            FacadeBelt::new(12.3, 0.4, 0.2),
            FacadeBelt::new(13.4, 0.4, 0.5),
            FacadeBelt::new(13.8, 1.1, 1.0),
        ],
        ..FacadeSpec::default()
    };
    let front_path =
        [[1365.4, -32.2], [1396.0, -77.2], [1397.6, -76.0], [1401.6, -78.8], [1405.8, -81.0], [1410.4, -82.4], [1417.4, -83.0]];
    build_facade(mesh, &front_path[0..2], &facade_style);
    build_facade(mesh, &front_path[2..], &facade_style);
    build_facade(mesh, &[[1439.0, -67.6], [1442.6, -62.4], [1443.4, -57.6], [1443.4, -52.6], [1442.4, -47.8]], &facade_style);
    build_facade(mesh, &[[1444.4, -46.4], [1413.2, -0.4]], &facade_style);
    for [start, end] in [[[1422.6, -84.4], [1427.2, -91.4]], [[1448.0, -77.2], [1444.2, -71.4]]] {
        build_facade(mesh, &[start, end], &FacadeSpec { floor_rows: &[], ..facade_style });
    }
    let entrance_start = [1427.2, -91.4];
    let entrance_end = [1448.0, -77.2];
    build_facade(mesh, &[entrance_start, entrance_end], &FacadeSpec { floor_rows: &[], ..facade_style });
    let entrance_width = align_to_edge(mesh, entrance_start, entrance_end);
    for x in [-4.4, 0.0, 4.4] {
        add_window(
            mesh,
            x,
            6.0,
            2.6,
            5.6,
            0.35,
            WindowStyle { arch_rise: 1.3, frame_color: TRIM_STONE, frame_width: 0.4, panes: [3.0, 5.0], ..WindowStyle::default() },
        );
        add_roof_statue(mesh, x, 5.9, 1.1, 2.1, TRIM_STONE, u32::from(x > 0.0));
        add_wall_slab(mesh, WallSlab::new(x, 5.3, 1.4, 0.6, 0.35, 1.7, TRIM_STONE));
    }
    for x in [-6.6, -2.2, 2.2, 6.6] {
        add_column(mesh, x, 5.6, 0.7, 0.34, 6.4, ColumnStyle::plain(TRIM_STONE, 7));
    }
    for x in [-9.8, 9.8] {
        add_wall_slab(mesh, WallSlab::new(x, 5.3, 3.6, 7.0, 0.35, 0.6, TRIM_STONE).showing(SlabFaces::SIDES));
        add_wall_slab(mesh, WallSlab::new(x, 5.7, 2.8, 6.2, 0.55, 0.7, FACADE_PINK).showing(SlabFaces::SIDES));
        add_medallion(mesh, [x, 8.6, 0.75], [0.9, 2.2], Medallion::Oval(TRIM_STONE), 0.3, 9);
    }
    for x in [-4.0, 0.0, 4.0] {
        add_flat_polygon(mesh, Polygon::new(&arch_outline(x, 0.4, 2.4, 3.4, 0.0, 6), 0.5, TRIM_STONE));
        add_flat_polygon(mesh, Polygon::new(&arch_outline(x, 0.5, 1.8, 3.0, 0.0, 6), 0.56, [104.0, 66.0, 42.0]));
    }
    mesh.block(0.0, 4.0, 1.8, 13.0, 0.25, 3.4, 17.0, [70.0, 78.0, 82.0]);
    add_wall_slab(mesh, WallSlab::new(0.0, 15.0, entrance_width, 2.0, -1.4, 0.4, FACADE_PINK));
    add_wall_slab(mesh, WallSlab::new(0.0, 17.0, entrance_width + 0.6, 0.4, -1.6, 0.8, TRIM_STONE));
    add_wall_slab(mesh, WallSlab::new(0.0, 17.4, 9.0, 1.6, -1.4, 0.4, FACADE_PINK));
    add_wall_slab(mesh, WallSlab::new(0.0, 19.0, 9.6, 0.35, -1.6, 0.7, TRIM_STONE));
    for x in [-10.0, 10.0] {
        add_flat_polygon(mesh, Polygon::new(&arch_outline(x, 14.9, 4.4, 3.6, 2.2, 6), 0.85, TRIM_STONE));
        add_medallion(mesh, [x, 16.6, 0.9], [1.4, 1.3], Medallion::Oval([196.0, 180.0, 156.0]), 0.4, 9);
    }
    add_wall_slab(mesh, WallSlab::new(0.0, 19.35, 1.7, 0.95, -1.1, 0.5, TRIM_STONE));
    for x in [-1.7, 0.0, 1.7] {
        add_statue(
            mesh,
            [x, 19.3 + (if x != 0.0 { 0.0 } else { 0.9 }), -0.3],
            if x != 0.0 { 1.7 } else { 2.1 },
            PI / 2.0,
            15.0,
            TRIM_STONE,
            FigureOptions { has_robe: true, right_arm: ArmPose::Forward, ..FigureOptions::default() },
        );
    }
    add_wall_slab(mesh, WallSlab::new(0.0, 13.0, 8.0, 0.6, 0.35, 0.5, TRIM_STONE).showing(SlabFaces::SIDES));
    mesh.at(1411.5, -43.5, 0.0)
        .lathe(
            0.0,
            14.0,
            0.0,
            &[[24.0, 0.0], [24.0, 6.4], [24.8, 6.8], [24.8, 7.5], [24.0, 7.6]],
            15.0,
            FACADE_PINK,
            LatheOptions::segments(64),
        )
        .dome(0.0, 21.4, 0.0, 24.2, 8.6, 3.0, [122.0, 134.0, 134.0], LatheOptions::segments(64))
        .lathe(0.0, 29.6, 0.0, &[[3.0, 0.0], [3.0, 2.0], [3.4, 2.2], [0.2, 3.8]], 15.0, IVORY_WHITE, LatheOptions::segments(20));
    for i in 0..32 {
        let angle = (f64::from(i) * PI) / 16.0;
        mesh.lathe(
            0.0,
            16.2,
            0.0,
            &[[24.06, 0.0], [24.06, 3.4]],
            18.0,
            WINDOW_SLATE,
            LatheOptions { start_angle: angle - 0.045, arc: Some(0.09), ..LatheOptions::segments(3) },
        );
        mesh.block(cos(angle + 0.098) * 24.1, 15.2, sin(angle + 0.098) * 24.1, 0.7, 5.6, 0.7, 15.0, TRIM_STONE);
    }
}
