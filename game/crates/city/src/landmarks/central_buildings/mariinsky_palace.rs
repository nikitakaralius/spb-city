use super::kit::IVORY_WHITE;
use crate::landmarks::align_to_edge;
use crate::landmarks::facade_kit::{
    ColumnStyle, FacadeBelt, FacadeSpec, FloorRow, WindowOrnament, WindowStyle, add_balustrade, add_column, add_pediment, add_window,
    arch_outline, build_facade,
};
use shared::geometry::{Medallion, MeshBuilder, Polygon, Rgb, SlabFaces, WallSlab, add_flat_polygon, add_medallion, add_wall_slab};

/// Мариинский дворец с крыльцом, аркадой и флагштоком.
pub fn add_mariinsky_palace(mesh: &mut MeshBuilder) {
    const FACADE_SAND: Rgb = [200.0, 176.0, 140.0];
    const TRIM_STONE: Rgb = [222.0, 210.0, 188.0];
    let facade_style = FacadeSpec {
        wall_height: 11.5,
        depth: 0.35,
        wall_color: FACADE_SAND,
        trim: TRIM_STONE,
        bay_width: 3.4,
        panes: Some([2.0, 4.0]),
        window_frame_width: 0.24,
        plinth: Some((1.0, [140.0, 128.0, 120.0])),
        floor_rows: &[FloorRow::new(1.5, 1.5, 2.6).arched(0.75), FloorRow::new(6.0, 1.4, 3.1).under(WindowOrnament::MixedPediments)],
        belts: &[
            FacadeBelt::new(4.8, 0.4, 0.25),
            FacadeBelt::new(9.9, 0.35, 0.12),
            FacadeBelt::new(10.6, 0.35, 0.3),
            FacadeBelt::new(10.95, 0.55, 0.8),
        ],
        has_balustrade: true,
        ..FacadeSpec::default()
    };
    for wing_path in [[[-275.0, -942.4], [-311.6, -866.4]], [[-325.4, -880.4], [-347.8, -890.6]], [[-365.8, -899.0], [-388.0, -909.2]]] {
        build_facade(mesh, &wing_path, &facade_style);
    }
    for [pavilion_start, pavilion_end] in [[[-311.6, -866.4], [-328.4, -874.2]], [[-391.0, -902.8], [-407.4, -910.2]]] {
        build_facade(mesh, &[pavilion_start, pavilion_end], &FacadeSpec { has_balustrade: false, bay_width: 5.0, ..facade_style });
        let pavilion_width = align_to_edge(mesh, pavilion_start, pavilion_end);
        for i in 0..8 {
            add_column(
                mesh,
                ((-3.5 + f64::from(i)) * (pavilion_width - 1.6)) / 7.0 + (if i & 1 == 1 { -0.55 } else { 0.55 }),
                5.2,
                0.75,
                0.36,
                5.4,
                ColumnStyle::plain(TRIM_STONE, 7),
            );
        }
        mesh.pediment(0.0, 11.5, -2.2, pavilion_width + 1.6, 3.0, 6.0, 15.0, FACADE_SAND, 0.0);
        add_pediment(mesh, 0.0, 11.5, pavilion_width + 1.8, 3.2, 0.7, 1.1, TRIM_STONE, false);
        add_flat_polygon(
            mesh,
            Polygon::new(&[[-pavilion_width / 2.0 + 2.0, 12.0], [pavilion_width / 2.0 - 2.0, 12.0], [0.0, 14.0]], 0.85, TRIM_STONE),
        );
        add_medallion(mesh, [0.0, 12.6, 0.85], [0.6, 0.6], Medallion::Oval(FACADE_SAND), 0.15, 10);
    }
    let center_start = [-350.6, -884.4];
    let center_end = [-368.8, -892.6];
    let center_width = align_to_edge(mesh, center_start, center_end);
    mesh.block(0.0, 0.0, -3.0, center_width, 15.4, 6.6, 15.0, FACADE_SAND)
        .block(0.0, 10.6, -3.0, center_width + 1.6, 0.9, 8.4, 15.0, TRIM_STONE)
        .block(0.0, 15.2, -3.0, center_width + 1.2, 0.6, 7.8, 15.0, TRIM_STONE);
    mesh.block(0.0, 3.8, 3.1, center_width + 1.0, 0.7, 6.0, 15.0, TRIM_STONE);
    add_wall_slab(mesh, WallSlab::new(0.0, 0.0, center_width + 0.5, 3.8, 5.0, 5.75, FACADE_SAND));
    for i in 0..5 {
        add_flat_polygon(mesh, Polygon::new(&arch_outline((f64::from(i) - 2.0) * 3.8, 0.0, 3.0, 3.5, 1.5, 10), 5.8, TRIM_STONE));
        add_flat_polygon(mesh, Polygon::new(&arch_outline((f64::from(i) - 2.0) * 3.8, 0.0, 2.5, 3.25, 1.25, 10), 5.84, [62.0, 56.0, 52.0]));
    }
    for i in 0..=5 {
        add_wall_slab(mesh, WallSlab::new((f64::from(i) - 2.5) * 3.8, 0.0, 0.5, 3.8, 5.7, 5.95, TRIM_STONE).showing(SlabFaces::SIDES));
    }
    for i in 0..5 {
        let x = (f64::from(i) - 2.0) * 3.8;
        add_flat_polygon(mesh, Polygon::new(&arch_outline(x, 0.2, 2.4, 3.4, 1.2, 6), 0.35, [90.0, 80.0, 72.0]));
        add_window(
            mesh,
            x,
            5.6,
            1.6,
            3.6,
            0.3,
            WindowStyle { arch_rise: 0.8, frame_color: TRIM_STONE, panes: [3.0, 5.0], ..WindowStyle::default() },
        );
        add_wall_slab(mesh, WallSlab::new(x, 12.0, 2.9, 2.4, 0.3, 0.45, TRIM_STONE).showing(SlabFaces::SIDES));
        add_medallion(mesh, [x, 13.2, 0.45], [1.0, 0.8], Medallion::Oval(FACADE_SAND), 0.15, 9);
    }
    for i in 0..=5 {
        add_column(mesh, (f64::from(i) - 2.5) * 3.8, 5.0, 0.85, 0.45, 5.6, ColumnStyle::plain(TRIM_STONE, 8));
    }
    add_balustrade(mesh, -center_width / 2.0, center_width / 2.0, 4.5, 5.7, TRIM_STONE, 0.9, 0.6);
    mesh.bar([0.0, 15.8, -1.0], [0.0, 22.0, -1.0], 0.07, 15.0, IVORY_WHITE);
}
