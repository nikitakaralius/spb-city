use crate::landmarks::city_landmarks::kit::PEDESTAL_GRANITE;
use shared::geometry::{LatheOptions, MeshBuilder};
use shared::js::{max, min};

/// Настил поднимается к середине моста и полого сходит на въезды.
fn deck_profile(end_height: f64, rise: f64, ramp_length: f64) -> impl Fn(f64) -> f64 {
    move |x| {
        let share = min(1.0, max(0.0, (x.abs() - 200.0) / ramp_length));
        end_height + rise * (1.0 - share * share * (3.0 - 2.0 * share))
    }
}

/// Вантовые мосты: два на ЗСД и Обуховский
pub fn add_cable_stayed_bridges(mesh: &mut MeshBuilder) {
    let pylon_white = [226.0, 229.0, 232.0];
    let cable_grey = [206.0, 212.0, 218.0];
    let beacon_red = [255.0, 40.0, 30.0];
    let add_pylon_leg = |mesh: &mut MeshBuilder,
                         x1: f64,
                         y1: f64,
                         z1: f64,
                         x2: f64,
                         y2: f64,
                         z2: f64,
                         bottom_width: f64,
                         bottom_depth: f64,
                         top_width: f64,
                         top_depth: f64| {
        mesh.beam([x1, y1, z1], [x2, y2, z2], [bottom_width, bottom_depth], [top_width, top_depth], 15.0, pylon_white);
    };
    let add_cable = |mesh: &mut MeshBuilder, x1: f64, y1: f64, z1: f64, x2: f64, y2: f64, z2: f64| {
        mesh.bar([x1, y1, z1], [x2, y2, z2], 0.13, 17.0, cable_grey);
    };
    {
        mesh.at(-5856.5, -2175.5, -95.8);
        let deck_height = deck_profile(9.0, 28.0, 930.0);
        for side in [1.0, -1.0] {
            let pylon_x = side * 160.0;
            let leg_x = |y: f64| pylon_x - side * (y - deck_height(160.0)) * 0.2126;
            for flank in [1.0, -1.0] {
                let leg_z = flank * 20.5;
                mesh.block(pylon_x, -5.0, leg_z, 13.0, 8.5, 9.0, 2.0, PEDESTAL_GRANITE);
                add_pylon_leg(mesh, leg_x(3.0), 3.0, leg_z, leg_x(126.0), 126.0, leg_z - flank * 2.2, 3.6, 2.2, 1.9, 1.5);
                mesh.lathe(
                    leg_x(126.0),
                    126.0,
                    leg_z - flank * 2.2,
                    &[[0.01, 0.0], [0.6, 0.3], [0.6, 0.9], [0.01, 1.3]],
                    19.0,
                    beacon_red,
                    LatheOptions::segments(8),
                );
                for i in (0..17).map(f64::from) {
                    let anchor_y = 66.0 + i * 3.4;
                    let anchor_x = leg_x(anchor_y);
                    for reach in [1.0, -1.0] {
                        let deck_x = pylon_x + reach * (22.0 + i * 7.9);
                        add_cable(
                            mesh,
                            anchor_x,
                            anchor_y,
                            leg_z - flank * ((anchor_y / 126.0) * 2.2),
                            deck_x,
                            deck_height(deck_x) + 0.3,
                            leg_z - flank * 2.4,
                        );
                    }
                }
            }
            mesh.block(pylon_x, deck_height(160.0) - 4.4, 0.0, 5.0, 2.6, 44.0, 15.0, pylon_white);
        }
    }
    {
        mesh.at(-5542.0, 3057.5, 94.4);
        let deck_height = deck_profile(15.4, 12.5, 430.0);
        for side in [1.0, -1.0] {
            let pylon_x = side * 120.0;
            mesh.block(pylon_x, -5.0, 0.0, 15.0, 9.0, 30.0, 2.0, PEDESTAL_GRANITE);
            mesh.block(pylon_x, 4.0, 0.0, 5.0, deck_height(120.0) - 7.0, 5.0, 15.0, pylon_white).block(
                pylon_x,
                deck_height(120.0) - 4.6,
                0.0,
                5.0,
                2.4,
                40.0,
                15.0,
                pylon_white,
            );
            add_pylon_leg(mesh, pylon_x, deck_height(120.0) - 3.0, 0.0, pylon_x, 124.0, 0.0, 2.6, 1.5, 1.5, 1.1);
            mesh.lathe(
                pylon_x,
                124.0,
                0.0,
                &[[0.01, 0.0], [0.6, 0.3], [0.6, 0.9], [0.01, 1.3]],
                19.0,
                beacon_red,
                LatheOptions::segments(8),
            );
            for i in (0..10).map(f64::from) {
                let anchor_y = 70.0 + i * 5.2;
                for reach in [1.0, -1.0] {
                    let deck_x = pylon_x + reach * (18.0 + i * 9.9);
                    for cable_z in [-18.6, 0.0, 18.6] {
                        add_cable(mesh, pylon_x, anchor_y, cable_z * 0.05, deck_x, deck_height(deck_x) + 0.3, cable_z);
                    }
                }
            }
        }
    }
    for carriageway in [1.0, -1.0] {
        mesh.at(9874.0 - carriageway * 1.2, -9484.0 + carriageway * 17.6, 3.9);
        let deck_height = deck_profile(14.6, 18.0, 640.0);
        for side in [1.0, -1.0] {
            let pylon_x = side * 191.0;
            for flank in [1.0, -1.0] {
                mesh.block(pylon_x, -3.0, flank * 11.5, 11.0, 6.0, 8.0, 2.0, PEDESTAL_GRANITE);
                add_pylon_leg(mesh, pylon_x, 2.0, flank * 11.5, pylon_x, deck_height(191.0) - 2.0, flank * 10.6, 3.0, 1.7, 2.6, 1.5);
                add_pylon_leg(mesh, pylon_x, deck_height(191.0) - 2.0, flank * 10.6, pylon_x, 126.0, flank * 4.4, 2.6, 1.5, 1.7, 1.2);
                mesh.lathe(
                    pylon_x,
                    126.0,
                    flank * 4.4,
                    &[[0.01, 0.0], [0.5, 0.3], [0.5, 0.9], [0.01, 1.3]],
                    19.0,
                    beacon_red,
                    LatheOptions::segments(8),
                );
                for i in (0..14).map(f64::from) {
                    let anchor_y = 78.0 + i * 3.2;
                    for reach in [1.0, -1.0] {
                        let deck_x = pylon_x + reach * (20.0 + i * 12.6);
                        if deck_x.abs() > 375.0 {
                            continue;
                        }
                        let anchor_z = 10.6 - ((anchor_y - deck_height(191.0)) / (126.0 - deck_height(191.0))) * 6.2;
                        add_cable(mesh, pylon_x, anchor_y, flank * anchor_z, deck_x, deck_height(deck_x) + 0.3, flank * 9.2);
                    }
                }
            }
            mesh.block(pylon_x, deck_height(191.0) - 4.2, 0.0, 4.6, 2.4, 21.0, 15.0, pylon_white)
                .block(pylon_x, 74.0, 0.0, 3.6, 3.2, 14.0, 15.0, pylon_white)
                .block(pylon_x, 121.0, 0.0, 3.0, 2.6, 9.0, 15.0, pylon_white);
        }
    }
}
