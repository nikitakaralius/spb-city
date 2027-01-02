use crate::landmarks::city_landmarks::kit::PEDESTAL_GRANITE;
use shared::geometry::MeshBuilder;

/// Фасад концертного зала «Октябрьский»
pub fn add_oktyabrsky_concert_hall(mesh: &mut MeshBuilder) {
    mesh.at(2738.7, -370.8, -119.7)
        .block_with_alpha(0.0, 0.0, 0.4, 67.0, 16.6, 0.8, 18.0, [50.0, 60.0, 70.0], 240.0)
        .block(0.0, 16.4, 1.2, 70.0, 1.9, 3.6, 15.0, [232.0, 228.0, 218.0])
        .block(0.0, 0.0, 1.6, 68.0, 0.6, 3.4, 2.0, PEDESTAL_GRANITE);
    for i in (0..=22).map(f64::from) {
        mesh.block(-33.0 + i * 3.0, 0.6, 1.6, 0.5, 15.9, 1.5, 15.0, [232.0, 228.0, 218.0]);
    }
}
