use crate::landmarks::align_to_edge;
use crate::landmarks::facade_kit::{
    ColumnStyle, FacadeBelt, FacadeSpec, FloorRow, WindowOrnament, WindowStyle, add_balustrade, add_column, add_pediment, add_roof_statue,
    add_window, arch_outline, build_facade,
};
use shared::geometry::{
    Medallion, MeshBuilder, Polygon, Rgb, SlabFaces, TubeOptions, WallSlab, add_flat_polygon, add_medallion, add_wall_slab,
};

/// Михайловский дворец: флигели, восьмиколонный портик, лестница и львы.
pub fn add_mikhailovsky_palace(mesh: &mut MeshBuilder) {
    const FACADE_YELLOW: Rgb = [232.0, 200.0, 140.0];
    const TRIM_WHITE: Rgb = [232.0, 226.0, 210.0];
    const GRANITE_BASE: Rgb = [168.0, 150.0, 140.0];
    let facade_style = FacadeSpec {
        wall_height: 15.4,
        depth: 0.4,
        wall_color: FACADE_YELLOW,
        trim: TRIM_WHITE,
        back: 12.0,
        roof: Some([140.0, 146.0, 142.0]),
        panes: Some([2.0, 4.0]),
        plinth: Some((1.2, GRANITE_BASE)),
        belts: &[
            FacadeBelt::new(5.6, 0.4, 0.3),
            FacadeBelt::new(6.1, 0.3, 0.15),
            FacadeBelt::new(13.4, 0.35, 0.25),
            FacadeBelt::new(14.4, 0.4, 0.5),
            FacadeBelt::new(14.8, 0.6, 1.0),
        ],
        has_balustrade: true,
        ..FacadeSpec::default()
    };
    let add_colonnade_wing = |mesh: &mut MeshBuilder, path: &[[f64; 2]], bay_count: u32| {
        let facade = build_facade(mesh, path, &FacadeSpec { floor_rows: &[], ..facade_style });
        let bay_width = (facade.total_length() - 1.0) / f64::from(bay_count);
        for i in 0..=bay_count {
            facade.go(mesh, 0.5 + f64::from(i) * bay_width);
            add_column(mesh, 0.0, 6.4, 0.85, 0.42, 7.0, ColumnStyle::plain(TRIM_WHITE, 8));
            if i < bay_count {
                facade.go(mesh, 0.5 + (f64::from(i) + 0.5) * bay_width);
                add_window(
                    mesh,
                    0.0,
                    2.0,
                    1.4,
                    2.3,
                    0.4,
                    WindowStyle { frame_color: TRIM_WHITE, panes: [2.0, 3.0], ..WindowStyle::default() },
                );
                add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 4.35, 1.9, 0.95, 0.95, 6), 0.52, TRIM_WHITE));
                add_window(
                    mesh,
                    0.0,
                    7.0,
                    1.7,
                    4.0,
                    0.4,
                    WindowStyle {
                        arch_rise: 0.85,
                        frame_color: TRIM_WHITE,
                        frame_width: 0.35,
                        panes: [2.0, 5.0],
                        ..WindowStyle::default()
                    },
                );
                add_wall_slab(mesh, WallSlab::new(0.0, 11.8, 2.2, 1.1, 0.4, 0.5, TRIM_WHITE).showing(SlabFaces::SIDES));
                for relief_x in [-0.7, 0.0, 0.7] {
                    add_medallion(mesh, [relief_x, 12.3, 0.5], [0.3, 0.4], Medallion::Oval(FACADE_YELLOW), 0.12, 6);
                }
            }
        }
    };
    add_colonnade_wing(mesh, &[[881.6, -47.6], [901.8, -52.2]], 5);
    add_colonnade_wing(mesh, &[[931.0, -59.4], [952.4, -64.4]], 5);
    for side_path in [[[860.4, -50.6], [879.8, -55.2]], [[950.8, -71.4], [969.4, -75.6]]] {
        build_facade(
            mesh,
            &side_path,
            &FacadeSpec {
                bay_width: 3.7,
                floor_rows: &[FloorRow::new(2.0, 1.4, 2.3), FloorRow::new(7.0, 1.6, 3.8).arched(0.8).under(WindowOrnament::Keystone)],
                ..facade_style
            },
        );
    }
    let center_width = align_to_edge(mesh, [900.4, -58.8], [929.6, -65.6]);
    mesh.block(0.0, 0.0, -5.2, center_width, 16.6, 11.0, 15.0, FACADE_YELLOW).block(
        0.0,
        0.0,
        2.0,
        center_width + 0.6,
        1.2,
        7.0,
        2.0,
        GRANITE_BASE,
    );
    for i in 0..6 {
        mesh.block(0.0, 0.0, 5.7 + f64::from(i) * 0.42, 15.0, 1.2 - (f64::from(i) + 1.0) * 0.18, 0.44, 2.0, GRANITE_BASE);
    }
    mesh.block(0.0, 5.2, 2.6, center_width, 0.9, 4.6, 15.0, FACADE_YELLOW).block(
        0.0,
        6.1,
        2.6,
        center_width + 0.5,
        0.35,
        5.0,
        15.0,
        TRIM_WHITE,
    );
    for i in 0..8 {
        let column_x = (f64::from(i) - 3.5) * 4.0;
        mesh.block(column_x, 1.2, 4.1, 1.2, 4.1, 1.4, 15.0, FACADE_YELLOW).block(column_x, 4.7, 4.1, 1.5, 0.3, 1.7, 15.0, TRIM_WHITE);
        mesh.column(column_x, 6.4, 4.0, 0.62, 8.4, 15.0, TRIM_WHITE);
        if i < 7 {
            let bay_x = column_x + 2.0;
            add_flat_polygon(mesh, Polygon::new(&arch_outline(bay_x, 1.2, 2.2, 3.9, 1.1, 6), 0.45, [96.0, 84.0, 70.0]));
            add_window(
                mesh,
                bay_x,
                7.0,
                1.8,
                4.4,
                0.3,
                WindowStyle { arch_rise: 0.9, frame_color: TRIM_WHITE, panes: [2.0, 5.0], ..WindowStyle::default() },
            );
            add_wall_slab(mesh, WallSlab::new(bay_x, 12.4, 3.0, 1.0, 0.3, 0.4, TRIM_WHITE).showing(SlabFaces::SIDES));
            add_balustrade(mesh, column_x + 0.7, column_x + 3.3, 6.45, 4.4, TRIM_WHITE, 1.0, 0.5);
        }
    }
    mesh.block(0.0, 14.8, 1.6, center_width + 0.4, 1.2, 6.8, 15.0, FACADE_YELLOW).block(
        0.0,
        16.0,
        1.6,
        center_width + 1.6,
        0.6,
        8.2,
        15.0,
        TRIM_WHITE,
    );
    for i in 0..30 {
        add_wall_slab(
            mesh,
            WallSlab::new((f64::from(i) - 14.5) * 1.0, 15.55, 0.45, 0.45, 4.9, 5.4, TRIM_WHITE).showing(SlabFaces::SIDES | SlabFaces::TOP),
        );
    }
    mesh.pediment(0.0, 16.6, 1.2, center_width + 1.6, 4.4, 8.4, 15.0, FACADE_YELLOW, 0.0);
    add_pediment(mesh, 0.0, 16.6, center_width + 2.0, 4.7, 5.3, 5.8, TRIM_WHITE, false);
    for i in -5..=5 {
        let figure_height = (1.0 - f64::from(i).abs() / 6.2) * 1.9 + 0.35;
        add_roof_statue(mesh, f64::from(i) * 1.9, 16.8, 5.5, figure_height, TRIM_WHITE, 1);
    }
    add_medallion(mesh, [0.0, 18.3, 5.75], [1.0, 1.2], Medallion::Oval(TRIM_WHITE), 0.3, 10);
    for side in [1.0, -1.0] {
        mesh.block(side * 10.6, 0.0, 7.4, 2.2, 1.7, 4.0, 2.0, GRANITE_BASE);
        mesh.tube(
            &[
                [side * 10.6, 2.5, 6.0, 0.5, 0.6],
                [side * 10.6, 2.6, 7.2, 0.5, 0.6],
                [side * 10.6, 2.7, 8.4, 0.55, 0.65],
                [side * 10.6, 3.3, 8.9, 0.5, 0.55],
            ],
            15.0,
            TRIM_WHITE,
            TubeOptions { segments: Some(9), ..TubeOptions::default() },
        )
        .ball(side * 10.6, 3.55, 9.2, [0.5, 0.55, 0.5], 15.0, TRIM_WHITE, 9);
        for paw_offset in [0.5, -0.5] {
            mesh.bar([side * 10.6 + paw_offset, 2.6, 8.6], [side * 10.6 + paw_offset, 1.7, 9.0], 0.17, 15.0, TRIM_WHITE).bar(
                [side * 10.6 + paw_offset, 2.5, 6.1],
                [side * 10.6 + paw_offset, 1.7, 6.0],
                0.2,
                15.0,
                TRIM_WHITE,
            );
        }
    }
    mesh.solid(0.0, 2.0, center_width, 7.0);
}
