use shared::geometry::{LatheOptions, MeshBuilder};

pub fn add_kirovsky_zavod_pavilion(mesh: &mut MeshBuilder) {
    let column_green = [82.0, 112.0, 98.0];
    let dark_green = [58.0, 84.0, 74.0];
    let cream_color = [214.0, 206.0, 176.0];
    mesh.at(-2989.4, -6408.55, 63.9);
    mesh.block(0.0, 0.0, -14.6, 25.6, 10.4, 23.4, 2.0, cream_color)
        .block(0.0, 0.0, -14.6, 26.0, 1.0, 23.8, 16.0, dark_green)
        .block(-3.0, 0.0, -43.0, 46.0, 9.4, 23.0, 2.0, cream_color)
        .block(-3.0, 9.4, -43.0, 47.0, 0.5, 24.0, 15.0, column_green)
        .block(0.0, 4.9, -14.6, 25.9, 0.5, 23.7, 15.0, column_green)
        .solid(0.0, -14.6, 25.6, 23.4)
        .solid(-3.0, -43.0, 46.0, 23.0);
    mesh.block(0.0, 0.0, -1.6, 20.6, 0.45, 4.2, 16.0, [128.0, 122.0, 116.0])
        .block(0.0, 8.7, -1.5, 20.4, 1.5, 4.0, 15.0, dark_green)
        .block(0.0, 10.2, -1.4, 22.0, 0.4, 5.2, 15.0, cream_color)
        .block(0.0, 10.4, -14.0, 27.4, 0.45, 25.2, 15.0, cream_color)
        .block(0.0, 10.8, -14.0, 20.0, 1.2, 18.0, 15.0, cream_color)
        .block(0.0, 12.0, -14.0, 21.0, 0.35, 19.0, 15.0, column_green);
    for i in 0..7 {
        let column_x = (i as f64 - 3.0) * 2.95;
        mesh.lathe(
            column_x,
            0.45,
            -0.4,
            &[[0.72, 0.0], [0.72, 0.25], [0.6, 0.35], [0.54, 7.4], [0.6, 7.45], [0.6, 7.6], [0.8, 7.8], [0.8, 8.25]],
            15.0,
            column_green,
            LatheOptions::segments(16),
        )
        .solid(column_x, -0.4, 1.2, 1.2);
    }
    for i in 0..6 {
        let x = (i as f64 - 2.5) * 2.95;
        mesh.block_with_alpha(x, 0.5, -2.8, 1.7, 3.6, 0.15, 18.0, [40.0, 48.0, 50.0], 191.0).block_with_alpha(
            x,
            5.7,
            -2.8,
            1.7,
            2.6,
            0.15,
            18.0,
            [40.0, 48.0, 50.0],
            191.0,
        );
    }
    for side in [1.0, -1.0] {
        for i in 0..5 {
            for window_y in [1.2, 5.8] {
                mesh.block_with_alpha(side * 12.85, window_y, -6.0 - i as f64 * 4.2, 0.15, 2.8, 1.8, 18.0, [40.0, 48.0, 50.0], 191.0);
            }
        }
    }
    for pylon_x in [14.6, 20.4] {
        mesh.block(pylon_x, 0.0, -3.0, 1.7, 6.0, 1.7, 2.0, column_green)
            .block(pylon_x, 6.0, -3.0, 2.1, 0.4, 2.1, 15.0, dark_green)
            .lathe(pylon_x, 6.4, -3.0, &[[1.1, 0.0], [0.05, 1.3]], 15.0, column_green, LatheOptions::segments(4))
            .solid(pylon_x, -3.0, 1.7, 1.7);
    }
    for i in 0..13 {
        mesh.bar([15.7 + i as f64 * 0.32, 0.2, -3.0], [15.7 + i as f64 * 0.32, 3.6, -3.0], 0.03, 17.0, dark_green);
    }
    mesh.solid(17.5, -3.0, 4.0, 0.3);
}
