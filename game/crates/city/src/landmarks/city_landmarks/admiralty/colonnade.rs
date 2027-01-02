use crate::landmarks::city_landmarks::admiralty::wings::ADMIRALTY_YELLOW;
use crate::landmarks::city_landmarks::colors::PLASTER_WHITE;
use crate::landmarks::facade_kit::add_roof_statue;
use crate::landmarks::facade_kit::{add_balustrade, arch_outline};
use shared::geometry::{MeshBuilder, Polygon, SlabFaces, WallSlab, add_flat_polygon, add_wall_slab};

/// Ярус башни с колоннами и статуями над ними
pub fn add_tower_colonnade(mesh: &mut MeshBuilder) {
    mesh.block(0.0, 25.9, 0.0, 19.6, 3.2, 19.6, 15.0, ADMIRALTY_YELLOW).block(0.0, 29.1, 0.0, 20.4, 0.5, 20.4, 15.0, PLASTER_WHITE).block(
        0.0,
        29.6,
        0.0,
        12.4,
        10.0,
        12.4,
        15.0,
        [214.0, 172.0, 98.0],
    );
    for i in (0..4).map(f64::from) {
        mesh.at(-399.0, -176.0, 37.4 + i * 90.0);
        add_balustrade(mesh, -9.0, 9.0, 29.6, 9.2, PLASTER_WHITE, 1.1, 0.5);
        for i in (0..3).map(f64::from) {
            let x = (i - 1.0) * 3.6;
            add_flat_polygon(mesh, Polygon::new(&arch_outline(x, 30.0, 2.0, 7.0, 1.0, 6), 6.24, [120.0, 96.0, 60.0]));
        }
        for i in 0..8 {
            let x = -9.0 + f64::from(i) * 2.572;
            if i < 7 {
                mesh.column(x, 29.6, 9.0, 0.5, 8.6, 15.0, PLASTER_WHITE);
                add_roof_statue(mesh, x, 41.4, 9.0, 1.55, PLASTER_WHITE, i & 3);
                mesh.block(x, 40.6, 9.0, 0.9, 0.8, 0.9, 15.0, PLASTER_WHITE);
            }
        }
        for i in (0..30).map(f64::from) {
            add_wall_slab(
                mesh,
                WallSlab { faces: SlabFaces::BOTTOM, ..WallSlab::new((i - 14.5) * 0.66, 39.4, 0.3, 0.3, 9.8, 10.1, PLASTER_WHITE) },
            );
        }
    }
    mesh.at(-399.0, -176.0, 37.4);
    mesh.block(0.0, 38.2, 0.0, 19.4, 1.2, 19.4, 15.0, PLASTER_WHITE).block(0.0, 39.7, 0.0, 20.6, 0.5, 20.6, 15.0, PLASTER_WHITE).block(
        0.0,
        40.2,
        0.0,
        19.0,
        0.4,
        19.0,
        3.0,
        [120.0, 72.0, 58.0],
    );
}
