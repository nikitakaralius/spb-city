use std::f64::consts::PI;

use shared::geometry::{LatheOptions, MeshBuilder};
use shared::js::{cos, pow, sin};

/// Телебашня на Аптекарском острове
pub fn add_television_tower(mesh: &mut MeshBuilder) {
    mesh.at(286.8, 4177.3, 0.0);
    let tower_red = [196.0, 84.0, 70.0];
    let tower_radius = |y: f64| if y < 180.0 { 30.0 * pow(1.0 - y / 205.0, 1.25) + 2.4 } else { 3.4 };
    for i in (0..6).map(f64::from) {
        let angle = (i / 6.0) * PI * 2.0;
        let next_angle = ((i + 1.0) / 6.0) * PI * 2.0;
        for section in 0..10 {
            let y = f64::from(section) * 20.0;
            let lower_radius = tower_radius(y);
            let upper_radius = tower_radius(y + 20.0);
            let band_color = if section % 2 != 0 { tower_red } else { [214.0, 210.0, 204.0] };
            let strut_size = 0.5 - 0.0015 * y;
            mesh.bar(
                [cos(angle) * lower_radius, y, sin(angle) * lower_radius],
                [cos(angle) * upper_radius, y + 20.0, sin(angle) * upper_radius],
                strut_size,
                15.0,
                band_color,
            );
            mesh.bar(
                [cos(angle) * upper_radius, y + 20.0, sin(angle) * upper_radius],
                [cos(next_angle) * upper_radius, y + 20.0, sin(next_angle) * upper_radius],
                strut_size * 0.6,
                15.0,
                band_color,
            );
            mesh.bar(
                [cos(angle) * lower_radius, y, sin(angle) * lower_radius],
                [cos(next_angle) * upper_radius, y + 20.0, sin(next_angle) * upper_radius],
                strut_size * 0.4,
                15.0,
                band_color,
            );
            mesh.bar(
                [cos(next_angle) * lower_radius, y, sin(next_angle) * lower_radius],
                [cos(angle) * upper_radius, y + 20.0, sin(angle) * upper_radius],
                strut_size * 0.4,
                15.0,
                band_color,
            );
        }
    }
    mesh.lathe(
        0.0,
        196.0,
        0.0,
        &[[5.0, 0.0], [5.0, 5.0], [2.0, 6.0], [1.6, 40.0], [1.0, 41.0], [0.8, 80.0], [0.3, 81.0], [0.2, 114.0]],
        15.0,
        tower_red,
        LatheOptions::segments(10),
    )
    .round(0.0, 0.0, 31.0);
}
