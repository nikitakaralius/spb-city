use crate::landmarks::city_landmarks::aurora_cruiser::kit::{PORTHOLE_COLOR, half_beam};
use crate::landmarks::city_landmarks::kit::RAIL_COLOR;
use shared::geometry::{HullOptions, MeshBuilder, Rgb, TubeOptions};
use shared::js::max;

const HULL_DARK: Rgb = [112.0, 122.0, 128.0];

/// Сечения корпуса от кормы к носу
fn build_hull_section(from: f64, to: f64, deck_height: f64, steps: f64) -> Vec<[f64; 4]> {
    let mut stations = vec![];
    for i in (0..=steps as i32).map(f64::from) {
        let along = from + ((to - from) * i) / steps;
        let width = max(0.12, half_beam(along));
        stations.push([
            along,
            width,
            if along > 40.0 { width + (along - 40.0) * 0.03 } else { width * 0.97 },
            deck_height + (if along > 30.0 { (along - 30.0) * 0.02 } else { 0.0 }),
        ]);
    }
    stations
}

/// Корпус из трёх частей с тараном на носу
pub fn add_hull(mesh: &mut MeshBuilder) {
    mesh.hull(&build_hull_section(-61.0, -21.0, 5.5, 14.0), -2.1, HULL_DARK, HullOptions::default())
        .hull(&build_hull_section(-21.0, 34.0, 7.0, 10.0), -2.1, HULL_DARK, HullOptions::default())
        .hull(&build_hull_section(34.0, 61.2, 9.0, 14.0), -2.1, HULL_DARK, HullOptions::default())
        .tube(
            &[[52.0, -3.6, 0.0, 1.2, 0.5], [62.6, -3.4, 0.0, 0.7, 0.3], [64.4, -3.2, 0.0, 0.2, 0.12]],
            40.0,
            [60.0, 84.0, 76.0],
            TubeOptions { segments: Some(8), ..TubeOptions::default() },
        );
}

/// Иллюминаторы вдоль борта
pub fn add_portholes(mesh: &mut MeshBuilder, side: f64) {
    for i in 0..42 {
        let along = -52.0 + f64::from(i) * 2.6;
        let z = side * (half_beam(along) * 0.99 + 0.02);
        mesh.tapered_bar([along, 1.4, z], [along, 1.4, z + side * 0.06], [0.24, 0.02], 18.0, PORTHOLE_COLOR);
        if along > -20.0 && i % 2 != 0 {
            mesh.tapered_bar(
                [along, 4.3, side * (half_beam(along) * 0.975 + 0.03)],
                [along, 4.3, side * (half_beam(along) * 0.975 + 0.09)],
                [0.24, 0.02],
                18.0,
                PORTHOLE_COLOR,
            );
        }
    }
}

/// Леера вдоль борта
pub fn add_side_railings(mesh: &mut MeshBuilder, side: f64) {
    mesh.rail(
        &[[-60.0, 1.6], [-54.0, 3.4], [-48.0, 5.0], [-40.0, 6.2], [-30.0, 6.8], [-21.0, 6.9]].map(|[x, z]| [x, side * z]),
        5.5,
        1.05,
        RAIL_COLOR,
    )
    .rail(&[[-21.0, 6.9], [0.0, 7.1], [20.0, 7.0], [34.0, 6.4]].map(|[x, z]| [x, side * z]), 7.0, 1.05, RAIL_COLOR)
    .rail(&[[34.0, 6.4], [42.0, 5.8], [50.0, 4.7], [56.0, 2.8], [60.5, 0.5]].map(|[x, z]| [x, side * z]), 9.3, 1.05, RAIL_COLOR);
}
