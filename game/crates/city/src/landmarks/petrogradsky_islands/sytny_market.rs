use std::f64::consts::PI;

use crate::landmarks::petrogradsky_islands::place_between::place_between;
use shared::geometry::{ArchOptions, MeshBuilder};
use shared::js::{cos, sin};
use shared::landmarks::extrude_outline;

/// Фасад Сытного рынка с аркой и вывеской
pub fn add_sytny_market(mesh: &mut MeshBuilder) {
    let market_wall = [208.0, 198.0, 190.0];
    let market_red = [204.0, 160.0, 150.0];
    let market_width = place_between(mesh, [-320.0, 1956.0], [-364.2, 2045.0]);
    for i in (0..=16).map(f64::from) {
        let x = (i / 16.0 - 0.5) * (market_width - 1.2);
        if x.abs() > 5.0 {
            mesh.block(x, 0.0, 0.1, 1.2, 8.3, 0.5, 15.0, market_red);
        }
    }
    mesh.block(0.0, 8.3, 0.2, market_width + 0.6, 0.4, 0.9, 15.0, market_red);
    mesh.block(0.0, 5.9, 0.5, 8.4, 6.8, 1.6, 15.0, market_wall)
        .arch(0.0, 0.0, 0.7, [8.4, 5.9, 2.0], [3.4, 5.2], 15.0, market_red, ArchOptions { trim: market_red, ..ArchOptions::default() })
        .block(0.0, 12.7, 0.5, 9.2, 0.5, 2.6, 15.0, market_red)
        .block(0.0, 8.8, 1.34, 2.0, 2.9, 0.1, 18.0, [52.0, 62.0, 74.0])
        .block(0.0, 0.0, 0.12, 3.4, 5.0, 0.1, 18.0, [40.0, 40.0, 42.0])
        .block(0.0, 0.0, 1.9, 3.4, 0.35, 0.8, 2.0, [150.0, 146.0, 140.0]);
    for side in [1.0, -1.0] {
        mesh.block(side * 3.4, 5.9, 0.6, 1.5, 6.8, 1.7, 15.0, market_red);
    }
    let mut clock_arch = vec![];
    for i in (0..=10).map(f64::from) {
        clock_arch.push([cos((i * PI) / 10.0) * 1.6, 3.7 + sin((i * PI) / 10.0) * 1.45]);
    }
    extrude_outline(mesh, &clock_arch, [1.1, 1.3], 15.0, [226.0, 206.0, 70.0]);
    mesh.inscription("СЫТНЫЙ", [0.0, 4.25, 1.33], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.38, 17.0, [70.0, 60.0, 40.0]);
    mesh.inscription("РЫНОК", [0.0, 3.8, 1.33], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.38, 17.0, [70.0, 60.0, 40.0]);
}
