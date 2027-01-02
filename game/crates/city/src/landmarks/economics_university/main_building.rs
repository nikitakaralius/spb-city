use crate::landmarks::facade_kit::{WindowStyle, add_balustrade, add_pediment, add_window};
use shared::geometry::{ArchOptions, Medallion, MeshBuilder, Polygon, SlabFaces, WallSlab, add_flat_polygon, add_medallion, add_wall_slab};
use shared::landmarks::statues::{ColumnShaft, add_column_shaft};

use crate::landmarks::city_landmarks::kit::add_man;
use crate::landmarks::economics_university::bank_kit::{
    BANK_OCHRE, BANK_PLINTH, BANK_ROOF, BANK_WHITE, BANK_YELLOW, EMBLEM_GOLD, LETTERING_BRONZE, add_arched_door, add_dentils,
    add_griffin_emblem,
};
use crate::landmarks::economics_university::campus::{place_campus, use_campus_frame};

/// Стены, карнизы и вальмовая крыша с трубами
fn add_body(mesh: &mut MeshBuilder) {
    mesh.block(1.6, 0.0, -54.75, 46.8, 17.2, 20.7, 15.0, BANK_YELLOW)
        .block(2.15, 0.0, -66.4, 21.3, 17.2, 2.8, 15.0, BANK_YELLOW)
        .block(1.6, 0.0, -54.75, 47.2, 0.9, 21.1, 2.0, BANK_PLINTH)
        .block(1.6, 6.0, -54.75, 47.3, 0.5, 21.2, 15.0, BANK_WHITE)
        .block(1.6, 15.3, -54.75, 47.1, 0.22, 21.0, 15.0, BANK_WHITE)
        .block(1.6, 16.45, -54.75, 48.4, 0.75, 22.3, 15.0, BANK_WHITE)
        .block(2.15, 16.45, -66.6, 22.9, 0.75, 3.4, 15.0, BANK_WHITE);
    let roof_point = |[x, y, z]: [f64; 3]| [1.6 + x, y, -54.75 + z];
    for side in [1.0, -1.0] {
        mesh.face(
            [
                roof_point([-24.2, 17.2, side * 11.15]),
                roof_point([24.2, 17.2, side * 11.15]),
                roof_point([13.5, 21.2, 0.0]),
                roof_point([-13.5, 21.2, 0.0]),
            ],
            [0.0, 1.0, 0.0],
            3.0,
            BANK_ROOF,
        )
        .face(
            [
                roof_point([side * 24.2, 17.2, -11.15]),
                roof_point([side * 24.2, 17.2, 11.15]),
                roof_point([side * 13.5, 21.2, 0.0]),
                roof_point([side * 13.5, 21.2, 0.0]),
            ],
            [side * 0.4, 1.0, 0.0],
            3.0,
            BANK_ROOF,
        );
    }
    for chimney_x in [-15.0, -6.0, 6.0, 15.0] {
        mesh.block(1.6 + chimney_x, 18.6, -54.75 - 3.4, 1.8, 3.2, 1.1, 15.0, BANK_YELLOW).block(
            1.6 + chimney_x,
            21.8,
            -54.75 - 3.4,
            2.05,
            0.2,
            1.35,
            15.0,
            BANK_WHITE,
        );
    }
}

/// Окна трёх этажей друг над другом
fn add_window_stack(mesh: &mut MeshBuilder, x: f64, wall_z: f64) {
    add_window(mesh, x, 1.6, 1.35, 2.2, wall_z, WindowStyle { has_sill: true, ..WindowStyle::default() });
    add_window(mesh, x, 4.6, 1.7, 0.85, wall_z, WindowStyle { arch_rise: 0.85, segments: 6, ..WindowStyle::default() });
    add_window(mesh, x, 7.7, 1.4, 2.7, wall_z, WindowStyle { panes: [2.0, 5.0], has_sill: true, ..WindowStyle::default() });
    add_wall_slab(mesh, WallSlab::new(x, 10.75, 2.3, 0.18, wall_z, wall_z + 0.34, BANK_WHITE));
    add_pediment(mesh, x, 10.93, 2.4, 0.6, wall_z, wall_z + 0.3, BANK_WHITE, false);
    add_window(mesh, x, 12.5, 1.35, 2.1, wall_z, WindowStyle { has_sill: true, ..WindowStyle::default() });
}

/// Окна и руст по бокам от портика
fn add_side_bays(mesh: &mut MeshBuilder) {
    for side in [-1.0, 1.0] {
        for offset in [10.95, 15.4, 19.85] {
            add_window_stack(mesh, 1.6 + side * offset, -44.4);
        }
        add_dentils(mesh, if side > 0.0 { 1.6 + 8.7 } else { 1.6 - 23.4 }, if side > 0.0 { 1.6 + 23.4 } else { 1.6 - 8.7 }, 16.2, -44.4);
        let mut y = 1.4;
        while y < 5.9 {
            add_wall_slab(
                mesh,
                WallSlab::new(1.6 + side * 16.2, y, 14.6, 0.05, -44.4, -44.4 + 0.03, BANK_OCHRE).showing(SlabFaces::FRONT_ONLY),
            );
            y += 0.6;
        }
    }
}

/// Аркада под портиком: двери, арки, медальоны
fn add_arcade(mesh: &mut MeshBuilder) {
    for i in -2..3 {
        let i = f64::from(i);
        let x = 1.6 + i * 3.48;
        add_window(mesh, x, 7.4, 1.4, 2.9, -44.4, WindowStyle { panes: [2.0, 5.0], ..WindowStyle::default() });
        add_wall_slab(mesh, WallSlab::new(x, 10.65, 2.3, 0.18, -44.4, -44.4 + 0.34, BANK_WHITE));
        add_pediment(mesh, x, 10.83, 2.4, 0.6, -44.4, -44.4 + 0.3, BANK_WHITE, false);
        add_window(mesh, x, 12.4, 1.35, 2.1, -44.4, WindowStyle::default());
        if i.abs() < 2.0 {
            add_arched_door(mesh, x, 0.5, 1.9, 3.9, -44.4);
        }
        let solid_count = mesh.solids.len();
        mesh.arch(
            x,
            0.0,
            -40.35,
            [3.48, 6.0, 1.0],
            [if i != 0.0 && i % 2.0 == 0.0 { 1.7 } else { 2.3 }, if i % 2.0 == 0.0 && i != 0.0 { 4.1 } else { 4.5 }],
            15.0,
            BANK_YELLOW,
            ArchOptions { trim: if i % 2.0 == 0.0 && i != 0.0 { BANK_WHITE } else { BANK_OCHRE }, ..ArchOptions::default() },
        );
        mesh.solids.truncate(solid_count);
        if i % 2.0 == 0.0 && i != 0.0 {
            add_window(mesh, x, 1.3, 1.5, 2.7, -40.6, WindowStyle { arch_rise: 0.75, segments: 8, ..WindowStyle::default() });
        }
        add_medallion(mesh, [x, 5.25, -39.8], [0.24, 0.3], Medallion::Oval(BANK_WHITE), 0.24, 8);
    }
    for side in [-1.0, 1.0] {
        mesh.block(1.6 + side * 8.5, 0.0, -42.6, 0.45, 6.0, 3.7, 15.0, BANK_YELLOW);
        add_wall_slab(mesh, WallSlab::new(1.6 + side * 8.35, 6.45, 0.7, 8.6, -44.4, -44.4 + 0.3, BANK_WHITE));
    }
    let mut y = 1.4;
    while y < 4.4 {
        for i in 0..6 {
            add_wall_slab(
                mesh,
                WallSlab::new(1.6 - 8.7 + i as f64 * 3.48, y, if i % 5 != 0 { 1.0 } else { 0.6 }, 0.05, -39.86, -39.82, BANK_OCHRE)
                    .showing(SlabFaces::FRONT_ONLY),
            );
        }
        y += 0.6;
    }
    mesh.block(1.6, 0.0, -40.4, 17.9, 0.5, 1.5, 2.0, BANK_PLINTH)
        .block(1.6, 0.0, -39.3, 11.6, 0.18, 2.0, 2.0, BANK_PLINTH)
        .block(1.6, 6.0, -42.1, 18.0, 0.45, 4.9, 15.0, BANK_WHITE);
}

/// Портик над аркадой: колонны, фронтон с грифонами, статуи
fn add_portico(mesh: &mut MeshBuilder) {
    for i in 0..6 {
        let column_x = -6.5 + i as f64 * 3.24;
        add_column_shaft(
            mesh,
            [column_x, 6.45, -40.5],
            0.5,
            8.6,
            15.0,
            BANK_WHITE,
            ColumnShaft { capital_height: Some(1.25), ..ColumnShaft::default() },
        );
        if i < 5 {
            add_balustrade(mesh, column_x + 0.6, column_x + 2.64, 6.45, -40.45, BANK_WHITE, 0.95, 0.3);
        }
    }
    mesh.block(1.6, 15.05, -42.3, 17.9, 1.4, 4.7, 15.0, BANK_YELLOW)
        .block(1.6, 15.05, -42.3, 18.1, 0.3, 4.9, 15.0, BANK_WHITE)
        .block(1.6, 16.45, -42.3, 19.3, 0.75, 6.2, 15.0, BANK_WHITE);
    add_dentils(mesh, 1.6 - 8.9, 1.6 + 8.9, 16.2, -39.95);
    mesh.inscription(
        "ГОСУДАРСТВЕННЫЙ  ЭКОНОМИЧЕСКИЙ  УНИВЕРСИТЕТ",
        [1.6, 15.58, -39.9],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        0.46,
        15.0,
        LETTERING_BRONZE,
    );
    add_pediment(mesh, 1.6, 17.2, 19.7, 3.7, -52.0, -39.05, BANK_WHITE, false);
    add_flat_polygon(mesh, Polygon::new(&[[1.6 - 8.1, 17.2 + 0.4], [1.6 + 8.1, 17.2 + 0.4], [1.6, 17.2 + 3.15]], -39.0, BANK_YELLOW));
    add_griffin_emblem(mesh, [1.6, 17.2 + 0.65, -38.95], 1.7, EMBLEM_GOLD);
    for side in [1.0, -1.0] {
        mesh.face(
            [
                [1.6 + side * 9.9, 17.2 + 0.05, -39.15],
                [1.6 + side * 9.9, 17.2 + 0.05, -51.0],
                [1.6, 17.2 + 3.76, -51.0],
                [1.6, 17.2 + 3.76, -39.15],
            ],
            [0.0, 1.0, 0.0],
            3.0,
            BANK_ROOF,
        );
    }
    for i in -9..10 {
        let i = f64::from(i);
        if i != 0.0 {
            add_wall_slab(
                mesh,
                WallSlab::new(1.6 + i * 0.95, 17.2 + 3.5 - i.abs() * 0.357 - 0.32, 0.4, 0.22, -39.05, -38.8, BANK_WHITE)
                    .showing(SlabFaces::SIDES | SlabFaces::BOTTOM),
            );
        }
    }
    for [statue_x, statue_y] in [[1.6 - 9.1, 17.2], [1.6, 17.2 + 3.5], [1.6 + 9.1, 17.2]] {
        mesh.block(statue_x, statue_y, -40.0, 1.0, 0.7, 1.0, 15.0, BANK_WHITE);
        add_man(mesh, [statue_x, statue_y + 0.7, -40.0], 1.35, 15.0, BANK_WHITE);
    }
}

/// Окна задней и боковых стен
fn add_rear_windows(mesh: &mut MeshBuilder) {
    use_campus_frame(mesh, 180.0);
    for window_x in [-22.2, -17.6, 7.6 + 3.8, 16.1] {
        add_window_stack(mesh, window_x, if window_x < -13.0 || window_x > 9.0 { 65.1 } else { 67.8 });
    }
    for window_x in [-10.2, -6.0, -1.8, 2.4, 6.2] {
        add_window_stack(mesh, window_x, 67.8);
    }
    for side in [-1.0, 1.0] {
        place_campus(mesh, 1.6 + side * 23.4, -49.0, side * 90.0);
        for window_x in [-2.2, 2.2] {
            add_window_stack(mesh, window_x, 0.0);
        }
    }
}

/// Главный корпус посреди двора
pub fn add_main_building(mesh: &mut MeshBuilder) {
    use_campus_frame(mesh, 0.0);
    add_body(mesh);
    add_side_bays(mesh);
    add_arcade(mesh);
    add_portico(mesh);
    add_rear_windows(mesh);
}
