use shared::geometry::MeshBuilder;
use shared::js::max;

/// Стеклянные двускатные крыши дворов, вероятно Главного штаба
pub fn add_atrium_roofs(mesh: &mut MeshBuilder) {
    let glass_color = [225.0, 236.0, 240.0];
    let frame_color = [150.0, 152.0, 150.0];
    let eave_y = 20.0;
    for z in [24.0, -16.0, -56.0, -98.0, -140.0] {
        let east_edge = 168.0 - max(0.0, 1.5 - z) * 0.163 - 9.0 + max(0.0, 1.5 - z) * 0.326;
        let west_edge = if z > -60.0 { 125.0 } else { 118.0 };
        let center_x = (east_edge + west_edge) / 2.0;
        let half_width = (east_edge - west_edge) / 2.0;
        let half_depth = 11.0;
        mesh.at(center_x, z, 0.0);
        for side in [1.0, -1.0] {
            mesh.block(0.0, eave_y - 0.8, side * half_depth, half_width * 2.0 + 0.6, 2.0, 0.5, 15.0, frame_color)
                .block(side * half_width, eave_y - 0.8, 0.0, 0.5, 2.0, half_depth * 2.0, 15.0, frame_color)
                .face(
                    [
                        [-half_width, eave_y + 1.1, side * half_depth],
                        [half_width, eave_y + 1.1, side * half_depth],
                        [half_width, eave_y + 4.4, 0.0],
                        [-half_width, eave_y + 4.4, 0.0],
                    ],
                    [0.0, 0.9, side * 0.4],
                    18.0,
                    glass_color,
                );
            let gable = [
                [side * half_width, eave_y + 1.1, half_depth],
                [side * half_width, eave_y + 1.1, -half_depth],
                [side * half_width, eave_y + 4.4, 0.0],
            ];
            mesh.face([gable[0], gable[1], gable[2], gable[2]], [side, 0.0, 0.0], 18.0, glass_color);
        }
        mesh.block(0.0, eave_y + 4.3, 0.0, half_width * 2.0, 0.25, 0.35, 15.0, frame_color);
    }
}

/// Две стеклянные крыши и надстройки между ними, здание не ясно
pub fn add_skylights(mesh: &mut MeshBuilder) {
    let glass_color = [196.0, 212.0, 218.0];
    let frame_color = [122.0, 126.0, 124.0];
    let eave_y = 29.5;
    for [x, y, half_width] in [[342.0, -121.0, 18.0], [375.0, -117.0, 24.0]] {
        mesh.at(x, y, 76.5);
        let half_depth = 7.0;
        for side in [1.0, -1.0] {
            mesh.block(0.0, eave_y - 0.8, side * half_depth, half_width * 2.0 + 0.5, 1.9, 0.4, 15.0, frame_color)
                .block(side * half_width, eave_y - 0.8, 0.0, 0.4, 1.9, half_depth * 2.0, 15.0, frame_color)
                .face(
                    [
                        [-half_width, eave_y + 1.0, side * half_depth],
                        [half_width, eave_y + 1.0, side * half_depth],
                        [half_width, eave_y + 4.0, 0.0],
                        [-half_width, eave_y + 4.0, 0.0],
                    ],
                    [0.0, 0.9, side * 0.4],
                    18.0,
                    glass_color,
                );
            let gable = [
                [side * half_width, eave_y + 1.0, half_depth],
                [side * half_width, eave_y + 1.0, -half_depth],
                [side * half_width, eave_y + 4.0, 0.0],
            ];
            mesh.face([gable[0], gable[1], gable[2], gable[2]], [side, 0.0, 0.0], 18.0, glass_color);
            for i in (-4..=4).map(f64::from) {
                mesh.face(
                    [
                        [(i * half_width) / 4.0 - 0.12, eave_y + 1.06, side * (half_depth - 0.02)],
                        [(i * half_width) / 4.0 + 0.12, eave_y + 1.06, side * (half_depth - 0.02)],
                        [(i * half_width) / 4.0 + 0.12, eave_y + 4.08, 0.0],
                        [(i * half_width) / 4.0 - 0.12, eave_y + 4.08, 0.0],
                    ],
                    [0.0, 0.9, side * 0.4],
                    15.0,
                    frame_color,
                );
            }
        }
        mesh.block(0.0, eave_y + 3.9, 0.0, half_width * 2.0, 0.3, 0.4, 15.0, frame_color);
    }
    mesh.at(358.0, -119.0, 76.5);
    for [x, z, width, height] in [[-13.0, 0.0, 5.0, 1.7], [-3.0, 0.6, 3.4, 2.2], [9.0, -0.4, 6.0, 1.5]] {
        mesh.block(x, eave_y - 0.8, z, width, height + 0.6, 2.6, 15.0, [156.0, 158.0, 156.0]);
    }
}
