use shared::geometry::{LatheOptions, MeshBuilder, TubeOptions};

use crate::landmarks::economics_university::bank_kit::{BANK_PLINTH, WROUGHT_IRON};

/// Бюст Кваренги на постаменте
fn add_quarenghi_bust(mesh: &mut MeshBuilder) {
    mesh.block(0.6, 0.0, -27.9, 2.2, 0.14, 2.2, 2.0, BANK_PLINTH)
        .block(0.6, 0.14, -27.9, 0.72, 2.5, 0.62, 2.0, [186.0, 180.0, 170.0])
        .solid(0.6, -27.9, 0.9, 0.8);
    let bust_color = [58.0, 55.0, 52.0];
    let add_bust_part = |mesh: &mut MeshBuilder, rings: &[[f64; 5]], sides: u32| {
        mesh.tube(
            &rings
                .iter()
                .map(|&[x, y, z, rx, rz]| [0.6 + x * 1.2, 2.64 + y * 1.2, -27.9 + z * 1.2, rz * 1.2, rx * 1.2])
                .collect::<Vec<_>>(),
            23.0,
            bust_color,
            TubeOptions { segments: Some(sides), steps: Some(3), starts_from_x: true, ..TubeOptions::default() },
        );
    };
    add_bust_part(
        mesh,
        &[
            [0.0, 0.02, 0.0, 0.2, 0.13],
            [0.0, 0.1, 0.0, 0.27, 0.16],
            [0.0, 0.24, 0.0, 0.31, 0.17],
            [0.0, 0.33, -0.01, 0.25, 0.14],
            [0.0, 0.39, -0.01, 0.13, 0.11],
            [0.0, 0.47, 0.01, 0.088, 0.095],
            [0.0, 0.56, 0.02, 0.088, 0.1],
        ],
        18,
    );
    add_bust_part(
        mesh,
        &[
            [0.0, 0.52, 0.05, 0.055, 0.07],
            [0.0, 0.58, 0.055, 0.095, 0.115],
            [0.0, 0.68, 0.045, 0.118, 0.14],
            [0.0, 0.78, 0.03, 0.122, 0.145],
            [0.0, 0.87, 0.01, 0.1, 0.12],
            [0.0, 0.92, 0.0, 0.05, 0.06],
        ],
        16,
    );
    add_bust_part(
        mesh,
        &[
            [0.0, 0.745, 0.165, 0.014, 0.014],
            [0.0, 0.7, 0.185, 0.02, 0.02],
            [0.0, 0.665, 0.198, 0.026, 0.022],
            [0.0, 0.65, 0.18, 0.02, 0.014],
        ],
        7,
    );
    add_bust_part(mesh, &[[0.0, 0.6, 0.165, 0.045, 0.014], [0.0, 0.612, 0.17, 0.045, 0.014]], 7);
    add_bust_part(mesh, &[[0.0, 0.555, 0.15, 0.045, 0.03], [0.0, 0.575, 0.155, 0.04, 0.025]], 7);
    for side in [-1.0, 1.0] {
        add_bust_part(mesh, &[[side * 0.05, 0.752, 0.165, 0.035, 0.018], [side * 0.05, 0.77, 0.166, 0.035, 0.016]], 7);
        add_bust_part(
            mesh,
            &[[side * 0.12, 0.65, 0.03, 0.014, 0.028], [side * 0.128, 0.71, 0.02, 0.018, 0.034], [side * 0.12, 0.755, 0.02, 0.012, 0.024]],
            7,
        );
        add_bust_part(
            mesh,
            &[[side * 0.1, 0.62, -0.05, 0.03, 0.06], [side * 0.115, 0.74, -0.05, 0.035, 0.08], [side * 0.09, 0.86, -0.03, 0.03, 0.06]],
            8,
        );
    }
    mesh.inscription("КВАРЕНГИ", [0.6, 2.2, -27.57], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.1, 23.0, [70.0, 66.0, 60.0]);
}

/// Фонари вдоль дорожки
fn add_court_lamps(mesh: &mut MeshBuilder) {
    for [lamp_x, lamp_z] in [[-6.4, -9.0], [7.6, -9.0], [-6.4, -33.0], [7.6, -33.0]] {
        mesh.lathe(
            lamp_x,
            0.0,
            lamp_z,
            &[[0.16, 0.0], [0.12, 0.4], [0.05, 0.6], [0.045, 3.1], [0.13, 3.2]],
            23.0,
            WROUGHT_IRON,
            LatheOptions::segments(7),
        )
        .lathe(
            lamp_x,
            3.2,
            lamp_z,
            &[[0.13, 0.0], [0.2, 0.42]],
            19.0,
            [255.0, 220.0, 160.0],
            LatheOptions { flat: true, ..LatheOptions::segments(6) },
        )
        .lathe(lamp_x, 3.62, lamp_z, &[[0.26, 0.0], [0.08, 0.2], [0.01, 0.34]], 23.0, WROUGHT_IRON, LatheOptions::segments(6));
    }
}

/// Двор перед главным корпусом, строится в координатах комплекса
pub fn add_courtyard(mesh: &mut MeshBuilder) {
    add_quarenghi_bust(mesh);
    add_court_lamps(mesh);
}
