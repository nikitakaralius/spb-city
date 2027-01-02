use super::kit::{GRANITE_RED, STUCCO_WHITE, WROUGHT_IRON_COLOR};
use crate::landmarks::facade_kit::{
    ColumnStyle, Facade, FacadeBelt, FacadeSpec, FloorRow, WindowBay, WindowOrnament, WindowStyle, add_column, add_pediment, add_window,
    arch_outline, build_facade,
};
use shared::geometry::{
    LatheOptions, Medallion, MeshBuilder, Polygon, Rgb, SlabFaces, WallSlab, add_flat_polygon, add_medallion, add_wall_slab,
};

/// Розовый дворец с белыми колоннами у Мойки (вероятно Строгановский).
pub fn add_stroganov_palace(mesh: &mut MeshBuilder) {
    const FACADE_PINK: Rgb = [236.0, 200.0, 188.0];
    const FACADE_HEIGHT: f64 = 15.0;
    const GILT: Rgb = [176.0, 140.0, 60.0];
    let facade_style = FacadeSpec {
        wall_height: FACADE_HEIGHT,
        depth: 0.35,
        wall_color: FACADE_PINK,
        trim: STUCCO_WHITE,
        panes: Some([2.0, 4.0]),
        plinth: Some((0.7, GRANITE_RED)),
        belts: &[
            FacadeBelt::new(3.9, 0.35, 0.2),
            FacadeBelt::new(4.25, 0.2, 0.1),
            FacadeBelt::new(13.0, 0.22, 0.16),
            FacadeBelt::new(13.7, 0.35, 0.55),
            FacadeBelt::new(14.05, 0.95, 0.9),
        ],
        ..FacadeSpec::default()
    };
    let floors = [
        FloorRow::new(1.0, 1.35, 1.9).arched(0.25).under(WindowOrnament::Keystone),
        FloorRow::new(5.1, 1.45, 3.3).arched(0.15),
        FloorRow::new(11.0, 1.35, 1.4).arched(0.2),
    ];
    let add_window_decor = |mesh: &mut MeshBuilder, facade: &Facade| {
        for &offset in &facade.bays {
            facade.go(mesh, offset);
            const WALL_Z: f64 = 0.35;
            add_pediment(mesh, 0.0, 8.75, 2.3, 0.75, WALL_Z, WALL_Z + 0.3, STUCCO_WHITE, true);
            add_medallion(mesh, [0.0, 8.98, WALL_Z + 0.3], [0.42, 0.3], Medallion::Oval(STUCCO_WHITE), 0.1, 8);
            add_medallion(mesh, [0.0, 8.95, WALL_Z + 0.36], [0.2, 0.17], Medallion::Oval(GILT), 0.06, 6);
            add_medallion(mesh, [0.0, 4.8, WALL_Z + 0.02], [0.5, 0.3], Medallion::Oval(STUCCO_WHITE), 0.14, 8);
            add_wall_slab(mesh, WallSlab::new(0.0, 12.55, 1.9, 0.2, WALL_Z, WALL_Z + 0.24, STUCCO_WHITE));
            add_medallion(mesh, [0.0, 10.7, WALL_Z], [0.55, 0.22], Medallion::Oval(STUCCO_WHITE), 0.14, 7);
            add_medallion(mesh, [0.0, 3.25, WALL_Z + 0.05], [0.6, 0.32], Medallion::Oval(STUCCO_WHITE), 0.16, 8);
        }
    };
    let add_attic_pediment = |mesh: &mut MeshBuilder, facade: &Facade, offset: f64, pediment_width: f64| {
        facade.go(mesh, offset);
        add_pediment(mesh, 0.0, 14.4, pediment_width, 1.55, -1.6, 1.3, STUCCO_WHITE, true);
        add_pediment(mesh, 0.0, 14.4, pediment_width - 1.1, 1.15, 0.3, 1.34, FACADE_PINK, true);
        add_medallion(mesh, [0.0, 14.6, 1.34], [0.75, 0.6], Medallion::Oval(STUCCO_WHITE), 0.2, 9);
    };
    let add_balcony = |mesh: &mut MeshBuilder, facade: &Facade, offset: f64, balcony_width: f64| {
        facade.go(mesh, offset);
        add_wall_slab(mesh, WallSlab::new(0.0, 4.45, balcony_width, 0.22, 0.3, 1.5, STUCCO_WHITE).showing(SlabFaces::ALL));
        for rail_z in [1.42] {
            for i in 0..=((balcony_width * 4.0) as u32) {
                add_wall_slab(
                    mesh,
                    WallSlab::new(
                        -balcony_width / 2.0 + f64::from(i) / 4.0,
                        4.67,
                        0.05,
                        0.85,
                        rail_z - 0.02,
                        rail_z + 0.02,
                        WROUGHT_IRON_COLOR,
                    )
                    .of(23.0)
                    .showing(SlabFaces::FRONT_ONLY),
                );
            }
        }
        add_wall_slab(mesh, WallSlab::new(0.0, 5.5, balcony_width, 0.07, 1.38, 1.46, WROUGHT_IRON_COLOR).of(23.0));
        for i in 0..balcony_width.ceil() as u32 {
            mesh.block(-balcony_width / 2.0 + 0.5 + f64::from(i), 4.95, 1.45, 0.05, 0.4, 0.04, 11.0, GILT).block(
                -balcony_width / 2.0 + 0.5 + f64::from(i),
                5.12,
                1.45,
                0.4,
                0.05,
                0.04,
                11.0,
                GILT,
            );
        }
        for side in [1.0, -1.0] {
            add_wall_slab(mesh, WallSlab::new(side * (balcony_width / 2.0 - 0.4), 3.7, 0.4, 0.75, 0.3, 1.2, STUCCO_WHITE));
        }
    };
    let main_corner = [308.4, -360.8];
    let moika_end = [237.0, -343.8];
    let moika_facade = build_facade(
        mesh,
        &[main_corner, moika_end],
        &FacadeSpec {
            floor_rows: &floors,
            bay_width: 3.0,
            start_margin: 0.7,
            end_margin: 0.7,
            skip: Some(&|bay: WindowBay| (bay.offset - 36.7).abs() < 8.6),
            ..facade_style
        },
    );
    add_window_decor(mesh, &moika_facade);
    add_attic_pediment(mesh, &moika_facade, 8.3, 4.6);
    add_attic_pediment(mesh, &moika_facade, 65.0, 4.6);
    add_balcony(mesh, &moika_facade, 8.3, 4.4);
    add_balcony(mesh, &moika_facade, 65.0, 4.4);
    moika_facade.go(mesh, 36.7);
    add_wall_slab(mesh, WallSlab::new(0.0, 0.7, 10.0, 14.3, 0.3, 1.05, FACADE_PINK).showing(SlabFaces::SIDES));
    add_wall_slab(mesh, WallSlab::new(0.0, 0.0, 10.2, 0.8, 0.3, 1.2, GRANITE_RED).of(2.0).showing(SlabFaces::SIDES));
    add_wall_slab(mesh, WallSlab::new(0.0, 3.9, 10.2, 0.4, 0.3, 1.3, STUCCO_WHITE));
    for side in [1.0, -1.0] {
        for column_offset in [3.3, 4.5, 7.6] {
            let column_depth = if column_offset > 5.0 { 0.5 } else { 1.15 };
            add_wall_slab(mesh, WallSlab::new(side * column_offset, 0.7, 1.05, 3.3, 0.3, column_depth + 0.55, FACADE_PINK));
            add_column(mesh, side * column_offset, 4.3, column_depth + 0.1, 0.4, 8.8, ColumnStyle::plain(STUCCO_WHITE, 8));
            add_wall_slab(
                mesh,
                WallSlab::new(side * column_offset, 13.0, 1.1, 1.9, 0.3, column_depth + 0.75, STUCCO_WHITE)
                    .showing(SlabFaces::SIDES | SlabFaces::BOTTOM),
            );
        }
        add_window(mesh, side * 6.1, 5.1, 1.4, 3.3, 0.35, WindowStyle { frame_color: STUCCO_WHITE, ..WindowStyle::default() });
        add_medallion(mesh, [side * 6.1, 11.6, 0.37], [1.0, 1.1], Medallion::Oval(STUCCO_WHITE), 0.08, 12);
        add_flat_polygon(
            mesh,
            Polygon::new(&arch_outline(side * 6.1, 10.8, 1.3, 1.6, 0.65, 6), 0.5, [44.0, 50.0, 56.0]).of(18.0).tiled([2.0, 2.0]),
        );
        add_window(mesh, side * 6.1, 1.0, 1.3, 1.9, 0.35, WindowStyle { frame_color: STUCCO_WHITE, ..WindowStyle::default() });
    }
    add_wall_slab(mesh, WallSlab::new(0.0, 13.7, 10.6, 0.4, 0.3, 1.9, STUCCO_WHITE));
    add_wall_slab(mesh, WallSlab::new(0.0, 14.1, 11.4, 0.9, 0.3, 2.3, STUCCO_WHITE));
    add_pediment(mesh, 0.0, 14.9, 10.8, 2.7, -1.4, 2.1, STUCCO_WHITE, true);
    add_pediment(mesh, 0.0, 14.95, 9.2, 2.1, 1.0, 2.15, FACADE_PINK, true);
    add_medallion(mesh, [0.0, 15.8, 2.15], [1.3, 0.95], Medallion::Oval(STUCCO_WHITE), 0.35, 10);
    mesh.lathe(0.0, 17.4, 1.4, &[[0.7, 0.0], [0.8, 0.4], [0.55, 0.8]], 15.0, STUCCO_WHITE, LatheOptions::segments(8));
    add_window(mesh, 0.0, 5.1, 1.8, 3.6, 1.05, WindowStyle { frame_color: STUCCO_WHITE, arch_rise: 0.9, ..WindowStyle::default() });
    add_pediment(mesh, 0.0, 9.1, 2.9, 1.0, 1.05, 1.5, STUCCO_WHITE, true);
    add_medallion(mesh, [0.0, 11.7, 1.07], [1.0, 1.1], Medallion::Oval(STUCCO_WHITE), 0.08, 12);
    add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 10.9, 1.3, 1.6, 0.65, 6), 1.2, [44.0, 50.0, 56.0]).of(18.0).tiled([2.0, 2.0]));
    add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 0.05, 3.3, 3.7, 1.65, 8), 1.12, [30.0, 30.0, 32.0]));
    for i in -3..=3 {
        add_wall_slab(
            mesh,
            WallSlab::new(f64::from(i) * 0.46, 0.1, 0.05, 3.3 - f64::from(i).abs() * 0.22, 1.14, 1.18, GILT)
                .of(23.0)
                .showing(SlabFaces::FRONT_ONLY),
        );
    }
    add_balcony(mesh, &moika_facade, 36.7, 4.0);
    let side_facade = build_facade(
        mesh,
        &[moika_end, [223.8, -393.2]],
        &FacadeSpec {
            floor_rows: &floors,
            bay_width: 2.75,
            start_margin: 0.5,
            end_margin: 0.5,
            skip: Some(&|bay: WindowBay| (bay.offset - 24.6).abs() < 6.9),
            ..facade_style
        },
    );
    add_window_decor(mesh, &side_facade);
    add_attic_pediment(mesh, &side_facade, 5.2, 4.0);
    add_attic_pediment(mesh, &side_facade, 46.0, 4.0);
    side_facade.go(mesh, 24.6);
    for i in -2..=2 {
        let x = f64::from(i) * 2.62;
        add_window(mesh, x, 1.0, 1.4, 1.9, 0.35, WindowStyle { frame_color: STUCCO_WHITE, ..WindowStyle::default() });
        add_window(
            mesh,
            x,
            5.0,
            1.65,
            4.1,
            0.35,
            WindowStyle { frame_color: STUCCO_WHITE, arch_rise: 0.82, panes: [2.0, 5.0], ..WindowStyle::default() },
        );
        add_medallion(mesh, [x, 9.55, 0.6], [0.6, 0.35], Medallion::Oval(STUCCO_WHITE), 0.16, 8);
        add_pediment(mesh, x, 10.1, 2.1, 0.6, 0.35, 0.8, STUCCO_WHITE, false);
        add_window(mesh, x, 11.2, 1.45, 1.35, 0.35, WindowStyle { frame_color: STUCCO_WHITE, arch_rise: 0.2, ..WindowStyle::default() });
    }
    for column_x in [-3.93, -1.31, 1.31, 3.93] {
        add_wall_slab(mesh, WallSlab::new(column_x, 3.7, 0.9, 0.8, 0.3, 1.7, STUCCO_WHITE));
        add_column(mesh, column_x, 4.5, 1.0, 0.42, 8.6, ColumnStyle::plain(STUCCO_WHITE, 8));
        add_wall_slab(
            mesh,
            WallSlab::new(column_x, 13.0, 1.1, 1.95, 0.3, 1.75, STUCCO_WHITE).showing(SlabFaces::SIDES | SlabFaces::BOTTOM),
        );
    }
    for side in [1.0, -1.0] {
        add_wall_slab(mesh, WallSlab::new(side * 6.6, 4.5, 0.95, 8.6, 0.3, 0.62, STUCCO_WHITE).showing(SlabFaces::SIDES));
        add_wall_slab(mesh, WallSlab::new(side * 6.6, 12.0, 1.2, 1.0, 0.3, 0.85, STUCCO_WHITE));
        add_medallion(mesh, [side * 6.6, 2.9, 0.4], [0.5, 1.0], Medallion::Oval(STUCCO_WHITE), 0.2, 9);
    }
    add_wall_slab(mesh, WallSlab::new(0.0, 14.1, 9.7, 0.9, 0.3, 2.0, STUCCO_WHITE));
    add_pediment(mesh, 0.0, 14.95, 10.0, 2.9, -1.4, 1.7, STUCCO_WHITE, false);
    add_pediment(mesh, 0.0, 15.15, 7.8, 2.1, 1.0, 1.75, FACADE_PINK, false);
    add_medallion(mesh, [0.0, 16.3, 1.75], [1.15, 1.35], Medallion::Oval(STUCCO_WHITE), 0.4, 10);
    mesh.lathe(0.0, 17.4, 1.4, &[[0.6, 0.0], [0.85, 0.7], [0.6, 0.8]], 15.0, STUCCO_WHITE, LatheOptions::segments(8));
    add_balcony(mesh, &side_facade, 24.6, 9.6);
}
