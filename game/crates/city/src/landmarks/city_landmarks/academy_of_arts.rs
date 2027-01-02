use crate::landmarks::city_landmarks::colors::PLASTER_WHITE;
use crate::landmarks::city_landmarks::kit::{add_man, add_waving_man};
use shared::geometry::{LatheOptions, MeshBuilder};
use shared::landmarks::statues::{ColumnShaft, add_column_shaft};

/// Портик Академии художеств на Университетской набережной
pub fn add_academy_of_arts(mesh: &mut MeshBuilder) {
    mesh.at(-1414.6, -190.2, 30.3);
    let academy_ochre = [232.0, 216.0, 178.0];
    mesh.block(0.0, 6.4, 4.6, 20.6, 0.9, 3.6, 15.0, PLASTER_WHITE);
    for i in (0..4).map(f64::from) {
        mesh.block(-8.7 + i * 5.8, 0.0, 5.0, 2.1, 6.4, 2.6, 2.0, [176.0, 168.0, 156.0]);
    }
    for i in (0..4).map(f64::from) {
        add_column_shaft(
            mesh,
            [-8.7 + i * 5.8, 7.3, 5.0],
            0.78,
            11.6,
            15.0,
            [238.0, 232.0, 216.0],
            ColumnShaft { is_fluted: true, ..ColumnShaft::default() },
        );
    }
    for i in (0..26).map(f64::from) {
        mesh.block((i - 12.5) * 0.8, 20.75, 6.35, 0.4, 0.35, 0.3, 15.0, PLASTER_WHITE);
    }
    mesh.block(0.0, 18.9, 2.6, 21.0, 2.2, 7.4, 15.0, academy_ochre).block(0.0, 21.1, 2.6, 22.4, 0.7, 8.6, 15.0, PLASTER_WHITE).pediment(
        0.0,
        21.8,
        2.6,
        22.0,
        4.6,
        8.4,
        15.0,
        academy_ochre,
        0.0,
    );
    mesh.block(0.0, 19.0, -9.0, 18.0, 4.4, 16.0, 15.0, academy_ochre)
        .block(0.0, 23.4, -9.0, 19.0, 0.7, 17.0, 15.0, PLASTER_WHITE)
        .lathe(0.0, 24.1, -9.0, &[[8.2, 0.0], [8.2, 2.2], [8.7, 2.4], [8.7, 3.0]], 15.0, academy_ochre, LatheOptions::segments(32))
        .dome(0.0, 27.1, -9.0, 8.2, 5.2, 3.0, [104.0, 146.0, 126.0], LatheOptions::default())
        .block(0.0, 31.8, -9.0, 3.4, 1.6, 3.4, 2.0, [150.0, 142.0, 132.0]);
    add_waving_man(mesh, [0.0, 33.4, -9.0], 4.0, 23.0, [70.0, 88.0, 78.0]);
    for side in [1.0, -1.0] {
        mesh.lathe(side * 14.5, 0.0, 1.2, &[[1.0, 0.0], [1.0, 1.4], [0.7, 1.5]], 2.0, [150.0, 142.0, 132.0], LatheOptions::segments(14));
        add_man(mesh, [side * 14.5, 1.5, 1.2], 2.6, 15.0, PLASTER_WHITE);
    }
    mesh.solid(0.0, 5.0, 20.0, 2.6);
}
