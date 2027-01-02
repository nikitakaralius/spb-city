use shared::city::{RowSection, row_section_placements};
use shared::geometry::{LatheOptions, MeshBuilder};

use crate::traffic::PARKED_RAIL_CARS;

/// Вагоны на путях и в депо
pub fn add_parked_rail_cars(mesh: &mut MeshBuilder) {
    for RowSection { x, y, degrees, flags } in PARKED_RAIL_CARS.into_iter().chain(row_section_placements()) {
        let is_short_car = flags & 1 != 0;
        let car_length = if is_short_car { 19.8 } else { 23.8 };
        let body_color = if is_short_car { [202.0, 204.0, 206.0] } else { [172.0, 177.0, 182.0] };
        let stripe_red = [176.0, 42.0, 38.0];
        mesh.at(x, y, degrees)
            .block(0.0, 2.0, 0.0, car_length, 2.05, 3.06, 15.0, body_color)
            .block(0.0, 1.15, 0.0, car_length, 0.85, 3.06, 15.0, if is_short_car { stripe_red } else { [92.0, 98.0, 106.0] })
            .lathe(0.0, 0.0, 0.0, &[], 15.0, body_color, LatheOptions::default());
        for side in [1.0, -1.0] {
            let roof_vertex = |mesh: &mut MeshBuilder, x: f64, y: f64, z: f64, normal_y: f64| {
                mesh.add_vertex([x, y, z], [0.0, normal_y, side * 0.6], 15.0, [128.0, 132.0, 136.0], [x, z])
            };
            let slope = [
                roof_vertex(mesh, -car_length / 2.0, 4.05, side * 1.53, 0.3),
                roof_vertex(mesh, car_length / 2.0, 4.05, side * 1.53, 0.3),
                roof_vertex(mesh, car_length / 2.0, 4.62, side * 0.8, 1.0),
                roof_vertex(mesh, -car_length / 2.0, 4.62, side * 0.8, 1.0),
            ];
            let crest = [roof_vertex(mesh, -car_length / 2.0, 4.72, 0.0, 1.0), roof_vertex(mesh, car_length / 2.0, 4.72, 0.0, 1.0)];
            if side > 0.0 {
                mesh.add_quad(slope);
                mesh.add_quad([slope[3], slope[2], crest[1], crest[0]]);
            } else {
                mesh.add_quad([slope[1], slope[0], slope[3], slope[2]]);
                mesh.add_quad([slope[2], slope[3], crest[0], crest[1]]);
            }
            let window_count = if is_short_car { 3.0 } else { 9.0 };
            for i in (0..window_count as i32).map(f64::from) {
                let x = (i - (window_count - 1.0) / 2.0) * (if is_short_car { 5.7 } else { 2.15 });
                mesh.block(x, 2.35, side * 1.54, if is_short_car { 3.6 } else { 1.35 }, 1.0, 0.06, 18.0, [40.0, 48.0, 58.0]);
            }
            for &door_x in if is_short_car { &[-8.6, -2.85, 2.85, 8.6][..] } else { &[-10.7, 10.7] } {
                mesh.block(
                    door_x,
                    1.35,
                    side * 1.54,
                    if is_short_car { 1.3 } else { 0.9 },
                    2.35,
                    0.07,
                    15.0,
                    if is_short_car { [150.0, 36.0, 34.0] } else { [120.0, 126.0, 132.0] },
                );
            }
        }
        for end in [1.0, -1.0] {
            mesh.block(end * car_length * 0.34, 0.28, 0.0, 3.6, 0.85, 2.3, 15.0, [40.0, 42.0, 44.0]);
            if flags & 2 != 0 && is_short_car {
                mesh.block(end * (car_length / 2.0 + 0.02), 2.3, 0.0, 0.08, 1.2, 2.4, 18.0, [30.0, 36.0, 44.0]);
            }
        }
        mesh.solid(0.0, 0.0, car_length, 3.1);
    }
}
