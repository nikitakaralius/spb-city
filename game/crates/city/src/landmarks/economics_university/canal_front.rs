use crate::landmarks::facade_kit::{
    ColumnStyle, FacadeBelt, FacadeSpec, FloorRow, WindowOrnament, WindowStyle, add_column, add_pediment, add_window, build_facade,
};
use shared::geometry::{MeshBuilder, Polygon, SlabFaces, WallSlab, add_flat_polygon, add_wall_slab};

use crate::landmarks::economics_university::bank_kit::{
    BANK_PLINTH, BANK_ROOF, BANK_WHITE, BANK_YELLOW, EMBLEM_GOLD, LETTERING_BRONZE, WROUGHT_IRON, add_arched_door, add_dentils,
    add_griffin_emblem,
};
use crate::landmarks::economics_university::campus::{add_rustication, place_campus, to_world_path};

const SECOND_FLOOR: FloorRow = FloorRow::new(6.1, 1.25, 1.35);
const THIRD_FLOOR: FloorRow = FloorRow::new(9.9, 1.4, 2.6).under(WindowOrnament::Pediment);

const CENTER_BELTS: [FacadeBelt; 4] = [
    FacadeBelt::new(8.35, 0.3, 0.16),
    FacadeBelt::new(8.65, 0.35, 0.55),
    FacadeBelt::new(13.6, 0.22, 0.12),
    FacadeBelt::new(14.85, 0.55, 0.65),
];

fn center_style() -> FacadeSpec<'static> {
    FacadeSpec {
        wall_height: 15.4,
        wall_color: BANK_YELLOW,
        back: 13.0,
        roof: Some(BANK_ROOF),
        plinth: Some((0.9, BANK_PLINTH)),
        belts: &CENTER_BELTS,
        ..FacadeSpec::default()
    }
}

/// Крыло сбоку от портика с частью вывески
fn add_portal_wing(mesh: &mut MeshBuilder, wing_start: [f64; 2], wing_end: [f64; 2], sign_text: &str) {
    let facade = build_facade(
        mesh,
        &to_world_path(&[wing_start, wing_end]),
        &FacadeSpec {
            bay_width: 3.6,
            floor_rows: &[FloorRow::new(1.6, 1.25, 2.6), SECOND_FLOOR, THIRD_FLOOR],
            has_balustrade: true,
            ..center_style()
        },
    );
    add_rustication(mesh, &facade, 0.4, 1.5, 8.2, 0.62);
    add_rustication(mesh, &facade, 0.4, 9.4, 13.4, 0.42);
    facade.go(mesh, facade.total_length() / 2.0);
    add_dentils(mesh, -facade.total_length() / 2.0, facade.total_length() / 2.0, 8.42, 0.55);
    add_dentils(mesh, -facade.total_length() / 2.0, facade.total_length() / 2.0, 14.6, 0.5);
    mesh.inscription(sign_text, [0.0, 13.98, 0.46], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.62, 15.0, LETTERING_BRONZE);
}

/// Портик в середине: колонны, окна, фронтон с грифонами
fn add_portico(mesh: &mut MeshBuilder) {
    let middle_facade = build_facade(
        mesh,
        &to_world_path(&[[8.3, -151.9], [-6.3, -151.9]]),
        &FacadeSpec { bay_width: 4.7, floor_rows: &[SECOND_FLOOR, THIRD_FLOOR], start_margin: 0.2, end_margin: 0.2, ..center_style() },
    );
    add_rustication(mesh, &middle_facade, 0.4, 1.5, 8.2, 0.62);
    add_rustication(mesh, &middle_facade, 0.4, 9.4, 13.4, 0.42);
    place_campus(mesh, 1.0, -151.9, 180.0);
    add_dentils(mesh, -7.3, 7.3, 8.42, 0.55);
    add_dentils(mesh, -7.3, 7.3, 14.6, 0.5);
    for column_x in [-6.75, -2.85, -1.95, 1.95, 2.85, 6.75] {
        add_column(mesh, column_x, 9.0, 0.75, 0.34, 4.6, ColumnStyle::plain(BANK_WHITE, 8));
    }
    add_wall_slab(mesh, WallSlab::new(0.0, 13.6, 14.6, 0.92, 0.4, 1.15, BANK_WHITE));
    for side in [-1.0, 1.0] {
        add_window(mesh, side * 2.35, 5.9, 0.8, 1.6, 0.4, WindowStyle { arch_rise: 0.4, ..WindowStyle::default() });
        add_wall_slab(mesh, WallSlab::new(side * 2.35, 5.8, 0.82, 1.8, 0.4, 0.62, BANK_WHITE));
        add_pediment(mesh, side * 2.35, 7.75, 1.3, 0.35, 0.4, 0.7, BANK_WHITE, false);
    }
    mesh.inscription("ЭКОНОМИЧЕСКИЙ", [0.0, 14.06, 1.17], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.62, 15.0, LETTERING_BRONZE);
    add_pediment(mesh, 0.0, 15.4, 15.9, 3.1, -0.6, 1.15, BANK_WHITE, false);
    add_flat_polygon(mesh, Polygon::new(&[[-6.6, 15.72], [6.6, 15.72], [0.0, 18.05]], 1.19, BANK_YELLOW));
    add_griffin_emblem(mesh, [0.0, 15.95, 1.24], 1.5, EMBLEM_GOLD);
    mesh.block(0.0, 15.4, -1.6, 14.8, 2.7, 1.8, 15.0, BANK_YELLOW).block(0.0, 18.1, -1.6, 15.2, 0.25, 2.2, 15.0, BANK_WHITE);
}

/// Двери и железный козырёк с фонарями, стоят в координатах портика
fn add_entrance_canopy(mesh: &mut MeshBuilder) {
    for window_x in [-4.4, 0.0, 4.4] {
        add_arched_door(mesh, window_x, 0.75, 2.0, 4.1, 0.4);
    }
    mesh.block(0.0, 0.0, 1.3, 14.0, 0.35, 2.6, 2.0, BANK_PLINTH).block(0.0, 0.35, 0.9, 13.0, 0.35, 1.6, 2.0, BANK_PLINTH);
    mesh.block(0.0, 5.25, 1.6, 12.6, 0.12, 2.6, 23.0, WROUGHT_IRON);
    for i in 0..=20 {
        add_wall_slab(
            mesh,
            WallSlab::new(-6.2 + i as f64 * 0.62, 5.0, 0.3, 0.27, 2.85, 2.9, WROUGHT_IRON).of(23.0).showing(SlabFaces::FRONT_ONLY),
        );
    }
    for bracket_x in [-6.0, -2.2, 2.2, 6.0] {
        mesh.bar([bracket_x, 5.25, 2.6], [bracket_x, 3.9, 0.45], 0.05, 23.0, WROUGHT_IRON).bar(
            [bracket_x, 3.2, 0.5],
            [bracket_x, 5.2, 0.5],
            0.05,
            23.0,
            WROUGHT_IRON,
        );
    }
    for side in [-1.0, 1.0] {
        mesh.bar([side * 2.2, 5.0, 1.6], [side * 2.2, 4.75, 1.6], 0.02, 23.0, WROUGHT_IRON).ball(
            side * 2.2,
            4.6,
            1.6,
            [0.17, 0.2, 0.17],
            19.0,
            [255.0, 226.0, 170.0],
            8,
        );
    }
}

/// Фасад со стороны канала Грибоедова
pub fn add_canal_front(mesh: &mut MeshBuilder) {
    add_portal_wing(mesh, [19.5, -149.9], [8.2, -151.5], "ГОСУДАРСТВЕННЫЙ");
    add_portal_wing(mesh, [-6.2, -151.5], [-17.5, -149.9], "УНИВЕРСИТЕТ");
    add_portico(mesh);
    add_entrance_canopy(mesh);
}
