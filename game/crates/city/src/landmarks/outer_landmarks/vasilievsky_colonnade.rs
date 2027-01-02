use shared::geometry::{LatheOptions, MeshBuilder};

pub fn add_vasilievsky_colonnade(mesh: &mut MeshBuilder) {
    let white_color = [232.0, 230.0, 222.0];
    let yellow_color = [222.0, 196.0, 146.0];
    mesh.at(-3588.85, -762.95, 119.5);
    mesh.block(0.0, 0.0, 0.12, 26.6, 2.1, 0.5, 16.0, [128.0, 92.0, 84.0])
        .block(0.0, 8.1, 0.35, 27.4, 0.55, 1.2, 15.0, white_color)
        .block(0.0, 18.2, 0.5, 27.4, 1.5, 1.5, 15.0, white_color)
        .block(0.0, 19.7, 0.7, 28.4, 0.5, 2.0, 15.0, white_color)
        .block(0.0, 20.2, -0.6, 26.5, 2.0, 2.4, 15.0, yellow_color)
        .block(0.0, 22.2, -0.5, 27.2, 0.4, 3.0, 15.0, white_color);
    for i in 0..8 {
        let column_x = (i as f64 - 3.5) * 3.55;
        mesh.lathe(
            column_x,
            8.65,
            0.5,
            &[[0.78, 0.0], [0.78, 0.35], [0.62, 0.5], [0.54, 8.7], [0.62, 8.8], [0.62, 8.95], [0.8, 9.2], [0.8, 9.55]],
            15.0,
            white_color,
            LatheOptions::segments(14),
        );
        if i < 7 {
            for i in 0..5 {
                mesh.block(column_x + 0.9 + i as f64 * 0.44, 8.65, 0.8, 0.16, 0.9, 0.16, 15.0, white_color);
            }
        }
        if i < 7 {
            mesh.block(column_x + 1.775, 9.5, 0.8, 2.3, 0.14, 0.3, 15.0, white_color);
        }
    }
    mesh.block(0.0, 0.0, 1.0, 11.0, 0.9, 2.6, 16.0, [128.0, 92.0, 84.0]).block(0.0, 5.4, 0.9, 10.6, 1.6, 1.7, 15.0, white_color);
    for pedestal_x in [-4.7, -1.65, 1.65, 4.7] {
        mesh.block(pedestal_x, 0.9, 0.9, 1.2, 4.5, 1.5, 15.0, white_color);
    }
    for door_x in [-3.2, 0.0, 3.2] {
        mesh.block(door_x, 0.9, 0.3, 1.8, 4.4, 0.2, 18.0, [40.0, 46.0, 50.0]);
    }
    mesh.solid(0.0, 1.0, 11.0, 2.6);
}
