use std::f64::consts::PI;

use shared::geometry::MeshBuilder;
use shared::landmarks::statues::add_sphinx;

/// Сфинксы на Университетской набережной
pub fn add_universitetskaya_sphinxes(mesh: &mut MeshBuilder) {
    mesh.at(-1392.6, -227.2, 30.3);
    let sphinx_granite = [158.0, 116.0, 102.0];
    let pedestal_granite_dark = [136.0, 108.0, 100.0];
    for side in [1.0, -1.0] {
        let mirror_x = |offset: f64| side * (8.0 + offset);
        mesh.block(mirror_x(2.4), 0.0, 0.0, 6.4, 0.5, 3.2, 2.0, pedestal_granite_dark)
            .block(mirror_x(2.4), 0.5, 0.0, 5.7, 1.9, 2.5, 2.0, pedestal_granite_dark)
            .block(mirror_x(2.4), 2.4, 0.0, 6.1, 0.3, 2.9, 2.0, pedestal_granite_dark)
            .block(mirror_x(2.5), 2.7, 0.0, 5.2, 0.35, 1.7, 16.0, sphinx_granite);
        add_sphinx(mesh, [mirror_x(2.95), 3.02, 0.0], 1.72, if side > 0.0 { PI } else { 0.0 }, 16.0, sphinx_granite);
        mesh.solid(mirror_x(2.4), 0.0, 6.4, 3.2);
    }
}
