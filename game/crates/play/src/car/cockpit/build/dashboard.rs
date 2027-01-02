use shared::js::pow;

use super::colors::{BLACK_PLASTIC, CHROME};
use super::mesh::{CockpitMesh, Skin};

/// передняя панель и козырёк над приборами
pub(super) fn add_dashboard(mesh: &mut CockpitMesh) {
    mesh.paint(BLACK_PLASTIC, Skin::Plastic);
    for [x_from, x_to] in [[-0.69, -0.618], [-0.102, 0.69]] {
        mesh.extrude(
            &[
                [0.893, -0.68],
                [0.905, -0.6],
                [0.907, -0.5],
                [0.902, -0.43],
                [0.888, -0.405],
                [0.868, -0.396],
                [0.835, -0.4],
                [0.822, -0.408],
                [0.822, -0.6],
            ],
            [x_from, x_to],
        );
    }
    mesh.extrude(&[[0.822, -0.408], [0.8, -0.425], [0.68, -0.44], [0.655, -0.45], [0.63, -0.5], [0.6, -0.62], [0.6, -0.76]], [-0.69, 0.69]);
    mesh.paint(CHROME, Skin::Chrome);
    mesh.block([0.12, 0.818, -0.4075], [0.52, 0.0035, 0.003], 0.002);
    mesh.paint(BLACK_PLASTIC, Skin::Plastic);
    mesh.surface(
        |u, v| {
            let across = u * 2.0 - 1.0;
            let edge_falloff = 1.0 - pow(across.abs(), 5.0);
            [
                -0.36 + across * 0.262,
                0.9 + (0.1 - 0.014 * v) * pow(edge_falloff, 0.5) * (0.9 + 0.1 * v),
                -0.62 + v * 0.265 + 0.012 * v * across * across,
            ]
        },
        22,
        8,
    );
    mesh.surface(
        |u, v| {
            let across = u * 2.0 - 1.0;
            let edge_falloff = 1.0 - pow(across.abs(), 5.0);
            [
                -0.36 + across * (0.262 - 0.012 * v),
                0.9 + 0.086 * pow(edge_falloff, 0.5) - 0.012 * v * edge_falloff - 0.0,
                -0.355 - 0.075 * v + 0.012 * across * across,
            ]
        },
        22,
        3,
    );
}
