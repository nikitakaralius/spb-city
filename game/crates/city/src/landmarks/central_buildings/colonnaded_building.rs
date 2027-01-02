use super::kit::{GRANITE_RED, STUCCO_WHITE};
use crate::landmarks::facade_kit::{
    ColumnStyle, FacadeBelt, FacadeSpec, FloorRow, WindowBay, WindowStyle, add_column, add_window, arch_outline, build_facade,
};
use shared::geometry::{Medallion, MeshBuilder, Polygon, Rgb, SlabFaces, WallSlab, add_flat_polygon, add_medallion, add_wall_slab};

/// Светлое здание с большим ордером и зелёной крышей, смысл не ясен.
pub fn add_colonnaded_building(mesh: &mut MeshBuilder) {
    const FACADE_SAND: Rgb = [226.0, 212.0, 172.0];
    let main_style = FacadeSpec {
        wall_height: 22.4,
        depth: 0.6,
        wall_color: FACADE_SAND,
        trim: STUCCO_WHITE,
        back: 4.0,
        roof: Some([92.0, 112.0, 88.0]),
        bay_width: 5.05,
        start_margin: 4.7,
        end_margin: 4.7,
        plinth: Some((0.8, GRANITE_RED)),
        floor_rows: &[
            FloorRow::new(1.7, 1.5, 2.5),
            FloorRow::new(5.3, 1.5, 2.0),
            FloorRow::new(9.8, 1.5, 3.0),
            FloorRow::new(14.6, 1.5, 2.4),
        ],
        belts: &[
            FacadeBelt::new(8.3, 0.55, 0.3),
            FacadeBelt::new(18.5, 1.4, 0.3),
            FacadeBelt::new(19.9, 0.35, 0.7),
            FacadeBelt::new(20.25, 0.55, 1.3),
            FacadeBelt::new(22.1, 0.3, 0.35),
        ],
        ..FacadeSpec::default()
    };
    let wing_style = FacadeSpec {
        wall_height: 20.6,
        depth: 0.35,
        back: 0.0,
        start_margin: 1.0,
        end_margin: 1.0,
        bay_width: 4.4,
        belts: &[FacadeBelt::new(8.3, 0.5, 0.2), FacadeBelt::new(18.2, 1.0, 0.2), FacadeBelt::new(19.2, 1.4, 0.7)],
        ..main_style
    };
    build_facade(mesh, &[[50.0, 163.4], [59.2, 151.2]], &wing_style);
    build_facade(mesh, &[[98.2, 99.0], [106.6, 88.0]], &wing_style);
    let main_facade = build_facade(
        mesh,
        &[[51.6, 145.4], [91.0, 93.4]],
        &FacadeSpec { skip: Some(&|bay: WindowBay| bay.index == 0 || bay.index == bay.count - 1), ..main_style },
    );
    let facade_length = main_facade.total_length();
    let column_step = (facade_length - 9.4) / 11.0;
    for i in 0..12 {
        main_facade.go(mesh, 4.7 + column_step * f64::from(i));
        add_column(mesh, 0.0, 8.85, 1.2, 0.56, 9.65, ColumnStyle::plain(STUCCO_WHITE, 8));
        add_wall_slab(mesh, WallSlab::new(0.0, 8.3, 1.7, 0.6, 0.6, 2.0, STUCCO_WHITE));
        if i != 0 && i < 11 {
            add_medallion(mesh, [0.0, 4.6, 0.62], [0.45, 2.7], Medallion::Oval(STUCCO_WHITE), 0.12, 8);
        }
        add_wall_slab(mesh, WallSlab::new(0.0, 18.5, 1.4, 1.4, 0.6, 1.9, STUCCO_WHITE).showing(SlabFaces::SIDES | SlabFaces::BOTTOM));
    }
    for offset in [1.2, facade_length - 1.2] {
        main_facade.go(mesh, offset);
        add_wall_slab(mesh, WallSlab::new(0.0, 8.85, 1.7, 9.65, 0.6, 0.95, STUCCO_WHITE).showing(SlabFaces::SIDES));
    }
    main_facade.go(mesh, facade_length / 2.0);
    add_wall_slab(mesh, WallSlab::new(0.0, 18.45, facade_length - 7.6, 0.5, 0.6, 2.0, STUCCO_WHITE));
    add_wall_slab(mesh, WallSlab::new(0.0, 20.25, facade_length - 6.0, 0.55, 0.6, 2.6, STUCCO_WHITE));
    for offset in [4.7 + column_step * 0.5, facade_length - 4.7 - column_step * 0.5] {
        main_facade.go(mesh, offset);
        add_wall_slab(mesh, WallSlab::new(0.0, 0.0, 4.3, 8.0, 0.6, 1.15, STUCCO_WHITE).showing(SlabFaces::SIDES | SlabFaces::TOP));
        add_wall_slab(mesh, WallSlab::new(0.0, 7.6, 5.0, 0.55, 0.6, 1.6, STUCCO_WHITE));
        add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 0.2, 2.9, 7.0, 0.0, 6), 1.2, [210.0, 204.0, 190.0]));
        add_window(mesh, 0.0, 4.7, 2.3, 2.3, 1.2, WindowStyle { frame_color: STUCCO_WHITE, panes: [3.0, 3.0], ..WindowStyle::default() });
        add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 0.2, 2.0, 3.4, 0.0, 6), 1.24, [126.0, 88.0, 52.0]));
        for side in [1.0, -1.0] {
            add_wall_slab(mesh, WallSlab::new(side * 1.2, 0.2, 0.2, 4.0, 1.2, 1.35, STUCCO_WHITE));
        }
        add_window(mesh, 0.0, 9.8, 1.5, 3.0, 0.6, WindowStyle { frame_color: STUCCO_WHITE, ..WindowStyle::default() });
        add_window(mesh, 0.0, 14.6, 1.5, 2.4, 0.6, WindowStyle { frame_color: STUCCO_WHITE, ..WindowStyle::default() });
    }
}
