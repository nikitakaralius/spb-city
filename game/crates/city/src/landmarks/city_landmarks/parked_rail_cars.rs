use shared::city::row_section_placements;
use shared::geometry::{LatheOptions, MeshBuilder};

/// Вагоны на станциях и в депо: место, поворот и признаки, первый бит у вагона метро, второй у головного.
#[rustfmt::skip]
const PARKED_RAIL_CARS: [(f64, f64, f64, u8); 55] = [
    (2647.6, -1318.7, -79.7, 3),
    (2651.3, -1338.9, -79.6, 1),
    (2655.1, -1359.2, -79.6, 1),
    (2658.8, -1379.4, -79.6, 1),
    (2662.5, -1399.7, -79.6, 1),
    (2666.3, -1420.0, -79.6, 3),
    (2654.1, -1242.0, -80.0, 3),
    (2657.6, -1262.3, -80.0, 1),
    (2661.2, -1282.6, -80.0, 1),
    (2664.8, -1302.9, -80.0, 1),
    (2668.3, -1323.2, -80.0, 1),
    (2671.9, -1343.4, -80.0, 3),
    (840.7, -2272.6, -58.8, 2),
    (853.4, -2293.6, -58.8, 0),
    (866.2, -2314.7, -58.8, 0),
    (878.4, -2336.1, -61.1, 0),
    (890.2, -2357.6, -62.6, 0),
    (901.1, -2379.7, -63.6, 0),
    (911.7, -2401.9, -66.1, 0),
    (921.3, -2424.5, -68.1, 0),
    (930.0, -2447.5, -69.4, 0),
    (938.3, -2470.7, -71.0, 2),
    (804.1, -2291.2, -59.6, 3),
    (814.5, -2308.9, -59.6, 1),
    (824.9, -2326.7, -59.6, 1),
    (835.3, -2344.5, -59.6, 1),
    (845.7, -2362.3, -59.6, 1),
    (856.2, -2380.0, -59.6, 1),
    (866.6, -2397.8, -59.6, 3),
    (822.5, -2280.7, 120.5, 3),
    (832.9, -2298.4, 120.5, 1),
    (843.4, -2316.2, 120.5, 1),
    (853.9, -2333.9, 120.5, 1),
    (864.3, -2351.7, 120.5, 1),
    (874.8, -2369.4, 120.0, 1),
    (885.0, -2387.3, 119.8, 3),
    (-965.8, -3719.6, -94.1, 3),
    (-967.3, -3740.2, -94.1, 1),
    (-968.8, -3760.7, -94.1, 1),
    (-970.3, -3781.3, -94.1, 1),
    (-971.8, -3801.8, -94.1, 1),
    (-973.3, -3822.4, -94.1, 3),
    (-942.3, -3723.6, 86.1, 2),
    (-944.0, -3748.1, 86.1, 0),
    (-945.6, -3772.7, 86.1, 0),
    (-947.3, -3797.2, 86.1, 0),
    (-948.9, -3821.8, 86.1, 0),
    (-950.6, -3846.3, 86.1, 0),
    (-952.2, -3870.8, 86.1, 2),
    (-925.4, -3723.0, -93.9, 3),
    (-926.8, -3743.5, -93.9, 1),
    (-928.2, -3764.1, -93.9, 1),
    (-929.6, -3784.6, -93.9, 1),
    (-931.0, -3805.2, -93.9, 1),
    (-932.3, -3825.7, -93.9, 3),
];

/// Вагоны на путях и в депо
pub fn add_parked_rail_cars(mesh: &mut MeshBuilder) {
    let row_sections = row_section_placements().map(|section| (section.x, section.y, section.degrees, section.flags));
    for (x, y, turn, car_flags) in PARKED_RAIL_CARS.into_iter().chain(row_sections) {
        let is_short_car = car_flags & 1 != 0;
        let car_length = if is_short_car { 19.8 } else { 23.8 };
        let body_color = if is_short_car { [202.0, 204.0, 206.0] } else { [172.0, 177.0, 182.0] };
        let stripe_red = [176.0, 42.0, 38.0];
        mesh.at(x, y, turn)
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
            if car_flags & 2 != 0 && is_short_car {
                mesh.block(end * (car_length / 2.0 + 0.02), 2.3, 0.0, 0.08, 1.2, 2.4, 18.0, [30.0, 36.0, 44.0]);
            }
        }
        mesh.solid(0.0, 0.0, car_length, 3.1);
    }
}
