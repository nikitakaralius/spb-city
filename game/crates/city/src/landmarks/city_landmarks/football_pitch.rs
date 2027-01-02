use shared::geometry::MeshBuilder;
use shared::js::{cos, sin};

/// Футбольное поле с разметкой и воротами: точка на карте с поворотом и размер газона
pub fn add_football_pitch(mesh: &mut MeshBuilder, [x, y, turn]: [f64; 3], [length, width]: [f64; 2]) {
    mesh.at(x, y, turn).block(0.0, 1.0, 0.0, length, 0.45, width, 9.0, [62.0, 84.0, 38.0]);
    let line_white = [232.0, 236.0, 228.0];
    let add_line = |mesh: &mut MeshBuilder, x: f64, z: f64, size_x: f64, size_z: f64| {
        mesh.block(x, 1.4, z, size_x, 0.1, size_z, 15.0, line_white);
    };
    for side in [1.0, -1.0] {
        add_line(mesh, 0.0, side * 34.0, 105.0, 0.25);
        add_line(mesh, side * 52.5, 0.0, 0.25, 68.0);
        add_line(mesh, side * 36.0, 0.0, 0.25, 40.3);
        add_line(mesh, side * 47.0, 0.0, 0.25, 18.3);
        for flank in [1.0, -1.0] {
            add_line(mesh, side * 44.25, flank * 20.15, 16.5, 0.25);
            add_line(mesh, side * 49.75, flank * 9.15, 5.5, 0.25);
        }
        mesh.bar([side * 52.6, 1.2, -3.66], [side * 52.6, 3.65, -3.66], 0.07, 15.0, line_white)
            .bar([side * 52.6, 1.2, 3.66], [side * 52.6, 3.65, 3.66], 0.07, 15.0, line_white)
            .bar([side * 52.6, 3.65, -3.66], [side * 52.6, 3.65, 3.66], 0.07, 15.0, line_white);
    }
    add_line(mesh, 0.0, 0.0, 0.25, 68.0);
    for i in (0..32).map(f64::from) {
        let angle = (i / 32.0) * 6.2832;
        let next_angle = ((i + 1.0) / 32.0) * 6.2832;
        mesh.bar(
            [cos(angle) * 9.15, 1.42, sin(angle) * 9.15],
            [cos(next_angle) * 9.15, 1.42, sin(next_angle) * 9.15],
            0.11,
            15.0,
            line_white,
        );
    }
}
