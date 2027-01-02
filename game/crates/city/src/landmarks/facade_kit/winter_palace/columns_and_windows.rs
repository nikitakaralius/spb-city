use shared::geometry::{Medallion, MeshBuilder, Polygon, SlabFaces, WallSlab, add_flat_polygon, add_medallion, add_wall_slab};

use super::layout::FacadeLayout;
use super::{CORNICE_BASE, FIRST_FLOOR_TOP, PEDESTAL_HEIGHT, UPPER_COLUMN_BASE, WALL_DEPTH};
use crate::landmarks::facade_kit::{ColumnStyle, TRIM_WHITE, WindowStyle, add_column, add_pediment, add_window, arch_outline};

const PILASTER_FRONT: f64 = WALL_DEPTH + 0.58;

/// Колонны в два яруса.
pub fn add_columns(builder: &mut MeshBuilder, facade: &FacadeLayout) {
    for &x in &facade.columns {
        let slab =
            |y: f64, width: f64, height: f64, out: f64| WallSlab::new(x, y, width, height, WALL_DEPTH, PILASTER_FRONT + out, TRIM_WHITE);
        let column = |builder: &mut MeshBuilder, y: f64, height: f64| {
            add_column(builder, x, y, PILASTER_FRONT, 0.46, height, ColumnStyle::default());
        };
        add_wall_slab(builder, slab(0.0, 1.14, PEDESTAL_HEIGHT, 0.6).showing(SlabFaces::SIDES | SlabFaces::TOP));
        column(builder, PEDESTAL_HEIGHT, FIRST_FLOOR_TOP - PEDESTAL_HEIGHT);
        column(builder, UPPER_COLUMN_BASE, CORNICE_BASE - UPPER_COLUMN_BASE);
        add_wall_slab(builder, slab(FIRST_FLOOR_TOP, 1.2, 1.1, 0.6));
        add_wall_slab(builder, slab(9.1, 1.5, 0.5, 0.85));
        add_wall_slab(builder, slab(9.6, 1.2, 1.0, 0.6).showing(SlabFaces::SIDES | SlabFaces::TOP));
        add_wall_slab(builder, slab(CORNICE_BASE, 1.2, 1.2, 0.6).showing(SlabFaces::SIDES | SlabFaces::BOTTOM));
        add_wall_slab(builder, slab(21.1, 1.6, 1.0, 0.95));
    }
}

fn add_gilt(builder: &mut MeshBuilder, x: f64, y: f64, z: f64, radii: [f64; 2]) {
    add_medallion(builder, [x, y, z], radii, Medallion::GiltEmblem, 0.1, 10);
}

/// Окна трёх этажей с лепниной.
pub fn add_windows(builder: &mut MeshBuilder, facade: &FacadeLayout) {
    let wall = WALL_DEPTH;
    for (i, &x) in facade.windows.iter().enumerate() {
        let is_rounded = (i + facade.index % 2).is_multiple_of(2);
        if !facade.is_main_front || x.abs() > 14.0 {
            let style = WindowStyle { arch_rise: 0.6, panes: [3.0, 6.0], has_sill: true, ..WindowStyle::default() };
            add_window(builder, x, 2.3, 1.75, 3.9, wall, style);
            add_gilt(builder, x, 6.75, wall + 0.12, [0.62, 0.42]);
            let cellar = arch_outline(x, 0.12, 1.3, 0.75, 0.6, 4);
            add_flat_polygon(builder, Polygon::new(&cellar, WALL_DEPTH + 0.16, [34.0, 36.0, 40.0]));
        }
        add_window(builder, x, 11.0, 1.65, 3.7, wall, WindowStyle { panes: [2.0, 5.0], has_sill: true, ..WindowStyle::default() });
        add_wall_slab(builder, WallSlab::new(x, 14.9, 2.7, 0.26, wall, wall + 0.4, TRIM_WHITE));
        add_pediment(builder, x, 15.16, 2.8, 0.85, wall, wall + 0.34, TRIM_WHITE, is_rounded);
        add_gilt(builder, x, 15.45, wall + 0.34, [0.6, 0.4]);
        add_window(builder, x, 16.9, 1.5, 2.1, wall, WindowStyle { arch_rise: 0.3, panes: [3.0, 4.0], ..WindowStyle::default() });
        add_gilt(builder, x, 19.3, wall + 0.1, [0.6, 0.36]);
        add_gilt(builder, x, 16.35, wall + 0.06, [0.5, 0.24]);
    }
}

/// Большие окна над воротами.
pub fn add_gate_windows(builder: &mut MeshBuilder) {
    for x in [0.0, 3.9, -3.9, 9.8, -9.8] {
        let (width, arch_rise, upper_width) = if x == 0.0 { (2.3, 1.15, 2.2) } else { (2.0, 1.0, 1.9) };
        let style = WindowStyle { arch_rise, panes: [2.0, 5.0], frame_width: 0.34, ..WindowStyle::default() };
        add_window(builder, x, 10.7, width, 4.6, WALL_DEPTH, style);
        add_gilt(builder, x, 15.7, WALL_DEPTH + 0.12, [0.8, 0.5]);
        let style = WindowStyle { arch_rise: 0.5, panes: [4.0, 5.0], ..WindowStyle::default() };
        add_window(builder, x, 16.8, upper_width, 2.5, WALL_DEPTH, style);
        add_gilt(builder, x, 19.6, WALL_DEPTH + 0.1, [0.8, 0.4]);
    }
}
