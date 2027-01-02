use std::f64::consts::PI;

use crate::landmarks::city_landmarks::colors::PLASTER_WHITE;
use shared::geometry::MeshBuilder;
use shared::js::atan2;
use shared::math::length2;

const AIRPORT_RUNWAYS: [[f64; 4]; 2] = [[-5430.0, -15503.0, -1840.0, -16569.0], [-3921.0, -14408.0, -694.0, -15369.0]];

/// Аэропорт Пулково и самолёты на стоянке
pub fn add_pulkovo_airport(mesh: &mut MeshBuilder) {
    let parked_planes = [
        [-2712.0, -15634.0, -17.0],
        [-2790.0, -15644.0, 5.0],
        [-2779.0, -15579.0, -42.0],
        [-2820.0, -15682.0, 42.0],
        [-2762.0, -15535.0, 101.0],
        [-2826.0, -15755.0, -32.0],
        [-2748.0, -15490.0, 105.0],
        [-2852.0, -15577.0, -88.0],
        [-2833.0, -15524.0, -100.0],
        [-2878.0, -15672.0, -93.0],
        [-2840.0, -15801.0, 102.0],
        [-2748.0, -15427.0, -5.0],
        [-2806.0, -15427.0, -94.0],
        [-2897.0, -15716.0, 179.0],
        [-2882.0, -15836.0, 106.0],
        [-2916.0, -15761.0, 157.0],
        [-2921.0, -15553.0, 161.0],
        [-2863.0, -15886.0, 104.0],
        [-2902.0, -15491.0, 162.0],
        [-2949.0, -15648.0, 164.0],
        [-2977.0, -15541.0, -3.0],
        [-2964.0, -15699.0, 163.0],
    ];
    let liveries = [[196.0, 40.0, 44.0], [30.0, 64.0, 140.0], [36.0, 132.0, 86.0], [232.0, 120.0, 30.0], [40.0, 120.0, 190.0]];
    for (i, [x, y, turn]) in parked_planes.into_iter().enumerate() {
        mesh.at(x, y, turn).plane(liveries[(i * 7) % 5]);
    }
    for [x1, y1, x2, y2] in AIRPORT_RUNWAYS {
        let runway_length = length2(x2 - x1, y2 - y1);
        mesh.at((x1 + x2) / 2.0, (y1 + y2) / 2.0, (atan2(y2 - y1, x2 - x1) * 180.0) / PI);
        let mut x = -runway_length / 2.0 + 130.0;
        while x < runway_length / 2.0 - 130.0 {
            mesh.block(x, 0.02, 0.0, 30.0, 0.24, 0.9, 15.0, PLASTER_WHITE);
            x += 60.0;
        }
        for end in [1.0, -1.0] {
            for i in 0..12 {
                mesh.block(
                    end * (runway_length / 2.0 - 22.0),
                    0.02,
                    (f64::from(i) - 5.5) * 4.4 + (if i > 5 { 1.0 } else { -1.0 }),
                    30.0,
                    0.24,
                    1.9,
                    15.0,
                    PLASTER_WHITE,
                );
            }
            for side in [1.0, -1.0] {
                mesh.block(end * (runway_length / 2.0 - 400.0), 0.02, side * 9.0, 55.0, 0.24, 7.0, 15.0, PLASTER_WHITE);
            }
            for i in (0..11).map(f64::from) {
                mesh.block((end * runway_length) / 2.0, 0.0, (i - 5.0) * 5.6, 0.4, 0.5, 0.4, 19.0, [80.0, 255.0, 120.0]);
            }
        }
        let mut x = -runway_length / 2.0;
        while x <= runway_length / 2.0 {
            for side in [1.0, -1.0] {
                mesh.block(x, 0.0, side * 30.5, 0.4, 0.5, 0.4, 19.0, [255.0, 236.0, 190.0]);
            }
            x += 60.0;
        }
    }
}
