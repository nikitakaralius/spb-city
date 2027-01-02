use shared::geometry::{LatheOptions, MeshBuilder};

use super::kit::{PLINTH_GRANITE, WHITE_STONE};

/// Башня с часами и шпилем
fn add_clock_tower(mesh: &mut MeshBuilder) {
    mesh.at(2233.6, 1848.4, -16.0);
    let tower_stone = [214.0, 210.0, 200.0];
    mesh.block(0.0, 0.0, 0.0, 8.0, 33.0, 8.0, 15.0, tower_stone)
        .block(0.0, 10.0, 0.0, 6.0, 22.0, 8.2, 18.0, [90.0, 104.0, 112.0])
        .block(0.0, 10.0, 0.0, 8.2, 22.0, 6.0, 18.0, [90.0, 104.0, 112.0])
        .block(0.0, 33.0, 0.0, 9.4, 1.0, 9.4, 15.0, WHITE_STONE)
        .block(0.0, 34.0, 0.0, 6.4, 4.0, 6.4, 15.0, tower_stone)
        .lathe(0.0, 38.0, 0.0, &[[3.0, 0.0], [0.6, 3.0], [0.12, 17.0]], 17.0, [170.0, 174.0, 176.0], LatheOptions::segments(8));
    for side in [1.0, -1.0] {
        mesh.lathe(0.0, 0.0, 0.0, &[[0.01, 0.0], [0.01, 0.01]], 15.0, tower_stone, LatheOptions::segments(3))
            .block(0.0, 34.7, side * 3.3, 2.8, 2.8, 0.1, 19.0, [236.0, 232.0, 214.0])
            .block(side * 3.3, 34.7, 0.0, 0.1, 2.8, 2.8, 19.0, [236.0, 232.0, 214.0])
            .bar([0.0, 36.1, side * 3.4], [0.0, 37.2, side * 3.4], 0.13, 9.0, [24.0, 24.0, 26.0])
            .bar([0.0, 36.1, side * 3.4], [0.75, 36.5, side * 3.4], 0.17, 9.0, [24.0, 24.0, 26.0])
            .bar([side * 3.4, 36.1, 0.0], [side * 3.4, 37.2, 0.0], 0.13, 9.0, [24.0, 24.0, 26.0])
            .bar([side * 3.4, 36.1, 0.0], [side * 3.4, 36.5, 0.75], 0.17, 9.0, [24.0, 24.0, 26.0]);
    }
}

/// Стеклянный фасад с козырьком
fn add_station_front(mesh: &mut MeshBuilder) {
    mesh.at(2262.3, 1832.4, -15.8);
    let station_stone = [222.0, 216.0, 202.0];
    let canopy_stone = [196.0, 188.0, 172.0];
    mesh.block(0.0, 0.6, 0.5, 86.0, 9.4, 0.3, 18.0, [86.0, 104.0, 114.0])
        .block(0.0, 0.0, 0.9, 88.0, 0.6, 2.2, 2.0, PLINTH_GRANITE)
        .block(0.0, 10.0, 0.6, 90.0, 1.7, 2.2, 15.0, station_stone)
        .block(0.0, 11.7, 0.6, 91.0, 0.35, 2.8, 15.0, WHITE_STONE);
    for i in 0..=20 {
        mesh.block(-43.0 + i as f64 * 4.3, 0.6, 1.1, 0.75, 9.4, 1.3, 15.0, station_stone);
    }
    for i in 0..20 {
        mesh.block(-40.85 + i as f64 * 4.3, 5.2, 0.72, 3.5, 0.16, 0.18, 17.0, [120.0, 122.0, 120.0]).block(
            -40.85 + i as f64 * 4.3,
            0.6,
            0.72,
            0.1,
            9.4,
            0.18,
            17.0,
            [120.0, 122.0, 120.0],
        );
    }
    mesh.block(0.0, 3.5, 3.2, 34.0, 0.4, 4.6, 15.0, canopy_stone);
    for x in [-15.0, -5.0, 5.0, 15.0] {
        mesh.block(x, 0.0, 5.0, 0.32, 3.5, 0.32, 17.0, [110.0, 112.0, 112.0]);
    }
    for i in 0..6 {
        mesh.block(-12.5 + i as f64 * 5.0, 0.05, 0.9, 2.6, 3.1, 0.4, 18.0, [50.0, 60.0, 66.0]);
    }
}

/// Финляндский вокзал
pub fn add_finland_station(mesh: &mut MeshBuilder) {
    add_clock_tower(mesh);
    add_station_front(mesh);
}
