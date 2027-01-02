use shared::geometry::{LatheOptions, MeshBuilder};
use shared::landmarks::southern_details::TALL_MASTS;

pub fn add_tall_masts(mesh: &mut MeshBuilder) {
    let concrete_color = [206.0, 202.0, 194.0];
    let white_color = [226.0, 229.0, 231.0];
    for [x, y] in TALL_MASTS {
        mesh.at(x, y, 0.0)
            .lathe(
                0.0,
                -0.4,
                0.0,
                &[
                    [19.4, 0.0],
                    [19.4, 0.9],
                    [18.7, 0.9],
                    [18.7, 5.2],
                    [19.1, 5.3],
                    [19.1, 5.9],
                    [12.0, 6.1],
                    [12.0, 7.2],
                    [4.0, 7.4],
                    [4.0, 8.6],
                    [2.6, 9.0],
                    [0.01, 9.05],
                ],
                2.0,
                concrete_color,
                LatheOptions { flat: true, ..LatheOptions::segments(40) },
            )
            .lathe(
                0.0,
                8.4,
                0.0,
                &[
                    [2.3, 0.0],
                    [2.3, 1.2],
                    [1.75, 1.5],
                    [1.5, 60.0],
                    [1.1, 120.0],
                    [0.72, 170.0],
                    [0.72, 170.3],
                    [0.95, 170.4],
                    [0.95, 171.0],
                    [0.2, 171.6],
                    [0.01, 171.7],
                ],
                17.0,
                white_color,
                LatheOptions::segments(12),
            )
            .round(0.0, 0.0, 19.5);
    }
}
