use crate::landmarks::facade_kit::{ColumnStyle, WindowStyle, add_column, add_window};
use shared::geometry::{Medallion, MeshBuilder, SlabFaces, WallSlab, add_medallion, add_wall_slab};
use shared::js;

use crate::landmarks::economics_university::bank_kit::{BANK_PLINTH, BANK_ROOF, BANK_WHITE, BANK_YELLOW, add_dentils};
use crate::landmarks::economics_university::campus::place_campus;

/// Галереи с колоннами между главным корпусом и подковой
pub fn add_court_galleries(mesh: &mut MeshBuilder) {
    for [from_x, to_x] in [[25.0, 61.2], [-60.1, -21.9]] {
        let wing_width = to_x - from_x;
        let center_x = (from_x + to_x) / 2.0;
        let bay_count = 9.0;
        let bay_width = wing_width / bay_count;
        place_campus(mesh, center_x, -53.5, 0.0);
        mesh.block(0.0, 0.0, -8.1, wing_width, 10.6, 16.2, 15.0, BANK_YELLOW);
        add_wall_slab(mesh, WallSlab::new(0.0, 0.0, wing_width, 0.8, 0.0, 0.35, BANK_PLINTH).of(2.0));
        add_wall_slab(mesh, WallSlab::new(0.0, 7.5, wing_width, 0.7, 0.0, 0.5, BANK_WHITE));
        add_wall_slab(mesh, WallSlab::new(0.0, 10.0, wing_width, 0.6, 0.0, 0.75, BANK_WHITE));
        add_dentils(mesh, -wing_width / 2.0, wing_width / 2.0, 9.78, 0.1);
        for i in 0..=bay_count as usize {
            add_column(
                mesh,
                js::max(-wing_width / 2.0 + 0.5, js::min(wing_width / 2.0 - 0.5, -wing_width / 2.0 + i as f64 * bay_width)),
                0.8,
                0.3,
                0.4,
                6.7,
                ColumnStyle::plain(BANK_WHITE, 8),
            );
        }
        for i in 0..bay_count as usize {
            let bay_x = -wing_width / 2.0 + (i as f64 + 0.5) * bay_width;
            add_window(
                mesh,
                bay_x,
                1.3,
                2.1,
                4.9,
                0.0,
                WindowStyle { arch_rise: 1.05, panes: [3.0, 7.0], segments: 6, ..WindowStyle::default() },
            );
            add_wall_slab(mesh, WallSlab::new(bay_x, 8.45, 2.4, 1.1, 0.0, 0.1, BANK_WHITE).showing(SlabFaces::FRONT_ONLY));
            add_medallion(mesh, [bay_x, 9.0, 0.1], [0.8, 0.38], Medallion::Oval(BANK_WHITE), 0.12, 8);
        }
        for side in [1.0, -1.0] {
            mesh.face(
                [
                    [-wing_width / 2.0 - 3.0, 10.6, -8.1 + side * 8.9],
                    [wing_width / 2.0 + 3.0, 10.6, -8.1 + side * 8.9],
                    [wing_width / 2.0 + 3.0, 14.4, -8.1],
                    [-wing_width / 2.0 - 3.0, 14.4, -8.1],
                ],
                [0.0, 1.0, 0.0],
                3.0,
                BANK_ROOF,
            );
        }
    }
}
