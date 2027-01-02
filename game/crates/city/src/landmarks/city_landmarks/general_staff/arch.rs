use std::f64::consts::PI;

use crate::landmarks::city_landmarks::colors::PLASTER_WHITE;
use crate::landmarks::city_landmarks::general_staff::facades::{STAFF_GRANITE, STAFF_YELLOW};
use crate::landmarks::facade_kit::add_roof_statue;
use crate::landmarks::facade_kit::{ColumnStyle, add_column};
use shared::geometry::{ArchOptions, Medallion, MeshBuilder, Rgb, SlabFaces, WallSlab, add_medallion, add_wall_slab};
use shared::js::{cos, sin};
use shared::landmarks::statues::add_winged_glory;

const SCULPTURE_BRONZE: Rgb = [104.0, 102.0, 78.0];

/// Кессоны внутри свода
fn add_coffers(mesh: &mut MeshBuilder) {
    for i in (0..9).map(f64::from) {
        let angle = ((i + 0.5) / 9.0) * PI;
        for depth_offset in [-4.3, -1.5, 1.5, 4.3] {
            let radial = [cos(angle), sin(angle)];
            let coffer_point = |radius: f64, across: f64, depth: f64| {
                [radial[0] * radius - radial[1] * across, 10.8 + radial[1] * radius + radial[0] * across, depth]
            };
            mesh.face(
                [
                    coffer_point(8.42, -1.05, depth_offset - 1.0),
                    coffer_point(8.42, 1.05, depth_offset - 1.0),
                    coffer_point(8.42, 1.05, depth_offset + 1.0),
                    coffer_point(8.42, -1.05, depth_offset + 1.0),
                ],
                [-radial[0], -radial[1], 0.0],
                15.0,
                [120.0, 96.0, 62.0],
            );
        }
    }
}

/// Колонны, трофеи и фриз на обеих сторонах арки
fn add_arch_decor(mesh: &mut MeshBuilder) {
    for side in [1.0, -1.0] {
        mesh.at(81.0, -109.0, 36.2 + (if side > 0.0 { 0.0 } else { 180.0 }));
        for column_x in [-12.2, -9.9, 9.9, 12.2] {
            mesh.block(column_x, 0.0, 7.0, 1.7, 3.8, 1.6, 2.0, STAFF_GRANITE);
            add_wall_slab(mesh, WallSlab::new(column_x, 3.8, 1.5, 6.0, 6.5, 7.7, STAFF_YELLOW));
            add_wall_slab(mesh, WallSlab::new(column_x, 9.8, 1.7, 0.6, 6.5, 8.0, PLASTER_WHITE));
            add_column(mesh, column_x, 10.4, 7.2, 0.56, 10.2, ColumnStyle::plain(PLASTER_WHITE, 8));
            add_wall_slab(mesh, WallSlab::new(column_x, 20.6, 1.5, 1.9, 6.5, 8.1, PLASTER_WHITE));
        }
        for flank in [-1.0, 1.0] {
            mesh.block(flank * 11.05, 0.0, 6.9, 3.4, 3.75, 1.5, 2.0, STAFF_GRANITE).block(
                flank * 11.05,
                3.4,
                7.0,
                2.0,
                0.5,
                1.9,
                2.0,
                STAFF_GRANITE,
            );
            add_medallion(mesh, [flank * 11.05, 6.4, 7.05], [1.25, 2.3], Medallion::Oval(SCULPTURE_BRONZE), 0.7, 9);
            add_medallion(mesh, [flank * 11.05, 8.9, 7.2], [0.5, 0.6], Medallion::Oval(SCULPTURE_BRONZE), 0.4, 8);
            add_roof_statue(mesh, flank * 11.05, 10.6, 7.0, 2.2, SCULPTURE_BRONZE, 2);
            add_medallion(mesh, [flank * 11.05, 17.9, 6.6], [0.75, 1.6], Medallion::Oval(SCULPTURE_BRONZE), 0.35, 9);
            add_medallion(mesh, [flank * 11.05, 19.3, 6.6], [0.95, 0.35], Medallion::Oval(SCULPTURE_BRONZE), 0.3, 8);
            add_winged_glory(mesh, [flank * 7.35, 17.35, 6.95], 1.85, flank, 23.0, SCULPTURE_BRONZE);
            add_medallion(mesh, [flank * 8.6, 15.9, 6.6], [0.42, 0.42], Medallion::Oval(SCULPTURE_BRONZE), 0.25, 8);
        }
        for i in 0..13 {
            add_medallion(
                mesh,
                [(f64::from(i) - 6.0) * 1.75, 25.3, 6.72],
                [if i & 1 != 0 { 0.55 } else { 0.7 }, 0.72],
                Medallion::Oval(SCULPTURE_BRONZE),
                0.18,
                8,
            );
        }
        add_wall_slab(mesh, WallSlab::new(0.0, 24.3, 23.6, 0.14, 6.7, 6.85, SCULPTURE_BRONZE));
        add_wall_slab(mesh, WallSlab::new(0.0, 26.2, 23.6, 0.14, 6.7, 6.85, SCULPTURE_BRONZE));
        for i in (0..22).map(f64::from) {
            add_wall_slab(
                mesh,
                WallSlab {
                    faces: SlabFaces::SIDES | SlabFaces::BOTTOM,
                    ..WallSlab::new((i - 10.5) * 1.2, 22.0, 0.55, 0.5, 7.1, 7.6, PLASTER_WHITE)
                },
            );
        }
    }
}

/// Триумфальная арка
pub fn add_triumphal_arch(mesh: &mut MeshBuilder) {
    mesh.at(81.0, -109.0, 36.2);
    mesh.arch(
        0.0,
        0.0,
        0.0,
        [26.4, 20.6, 13.0],
        [17.0, 19.3],
        15.0,
        STAFF_YELLOW,
        ArchOptions { inner: Some([214.0, 178.0, 112.0]), ..ArchOptions::default() },
    )
    .block(0.0, 20.6, 0.0, 27.0, 1.9, 14.2, 15.0, PLASTER_WHITE)
    .block(0.0, 22.5, 0.0, 28.4, 1.1, 15.8, 15.0, PLASTER_WHITE)
    .block(0.0, 23.6, 0.0, 26.4, 3.4, 13.4, 15.0, STAFF_YELLOW)
    .block(0.0, 27.0, 0.0, 27.6, 0.8, 14.6, 15.0, PLASTER_WHITE)
    .block(0.0, 27.8, 0.0, 17.6, 1.7, 9.0, 15.0, STAFF_YELLOW);
    add_coffers(mesh);
    add_arch_decor(mesh);
}

/// Вторая арка в глубине проезда
pub fn add_rear_arch(mesh: &mut MeshBuilder) {
    mesh.at(100.2, -134.6, 36.2);
    mesh.arch(
        0.0,
        0.0,
        0.0,
        [17.4, 19.4, 7.0],
        [13.4, 17.0],
        13.0,
        STAFF_YELLOW,
        ArchOptions { inner: Some([214.0, 178.0, 112.0]), ..ArchOptions::default() },
    );
    add_wall_slab(mesh, WallSlab::new(0.0, 17.6, 17.4, 0.5, 3.5, 3.8, PLASTER_WHITE));
    mesh.block(0.0, 19.4, 0.0, 18.0, 1.3, 7.8, 15.0, PLASTER_WHITE).block(0.0, 20.7, 0.0, 17.4, 0.9, 7.0, 15.0, STAFF_YELLOW);
    for side in [-1.0, 1.0] {
        add_medallion(mesh, [side * 6.6, 15.6, 3.5], [1.0, 1.2], Medallion::Oval(SCULPTURE_BRONZE), 0.4, 8);
    }
}
