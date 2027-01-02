use shared::geometry::MeshBuilder;

/// Вход станции метро «Пушкинская»
pub fn add_pushkinskaya_station(mesh: &mut MeshBuilder) {
    for (x, y, turn, wall_color) in [(727.2, -2104.4, 217.0, [232.0, 220.0, 192.0])] {
        mesh.at(x, y, turn).block(0.0, 0.0, 0.1, 11.4, 4.6, 0.3, 15.0, wall_color).block(
            0.0,
            4.2,
            1.4,
            12.0,
            0.22,
            2.8,
            17.0,
            [52.0, 58.0, 56.0],
        );
        for door_x in [-3.4, 0.0, 3.4] {
            mesh.block(door_x, 0.15, 0.2, 2.2, 3.4, 0.3, 15.0, [92.0, 62.0, 42.0])
                .block(door_x, 0.6, 0.3, 1.5, 2.6, 0.16, 18.0, [50.0, 56.0, 62.0])
                .bar([door_x * 1.6, 4.4, 2.6], [door_x * 1.6, 6.4, 0.1], 0.04, 17.0, [40.0, 44.0, 44.0]);
        }
    }
}
