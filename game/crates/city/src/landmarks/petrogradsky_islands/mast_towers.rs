use shared::geometry::{LatheOptions, MeshBuilder, Rgb};

const MAST_WHITE: Rgb = [234.0, 236.0, 238.0];

/// Четыре гранитные башни с мачтами
pub fn add_mast_towers(mesh: &mut MeshBuilder) {
    for [mast_x, mast_y] in [[336.5, 4423.0], [306.0, 4392.5], [334.5, 4369.0], [365.5, 4399.5]] {
        mesh.at(mast_x, mast_y, 45.8);
        mesh.lathe(
            0.0,
            -4.0,
            0.0,
            &[[3.4, 0.0], [3.1, 11.4], [3.4, 11.5], [3.4, 12.0]],
            2.0,
            [184.0, 150.0, 134.0],
            LatheOptions::segments(16),
        )
        .lathe(0.0, -4.0, 0.0, &[[3.4, 12.0], [0.05, 12.0]], 2.0, [184.0, 150.0, 134.0], LatheOptions::segments(16))
        .lathe(
            0.0,
            8.0,
            0.0,
            &[[0.5, 0.0], [0.5, 1.0], [0.3, 1.2], [0.22, 13.6], [0.03, 15.0]],
            17.0,
            MAST_WHITE,
            LatheOptions::segments(8),
        );
        for cross_y in [17.4, 20.0] {
            mesh.block(0.0, cross_y, 0.0, if cross_y < 19.0 { 3.6 } else { 2.4 }, 0.22, 0.22, 17.0, MAST_WHITE).block(
                0.0,
                cross_y,
                0.0,
                0.22,
                0.22,
                if cross_y < 19.0 { 3.6 } else { 2.4 },
                17.0,
                MAST_WHITE,
            );
        }
    }
}
