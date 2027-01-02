use crate::landmarks::align_to_edge;
use shared::geometry::{LatheOptions, MeshBuilder, Rgb};
use shared::js::{max, pow};
use shared::landmarks::statues::add_double_eagle;
use std::f64::consts::PI;

/// Троицкий мост: опоры, арки, торшеры и обелиски с орлами.
pub fn add_trinity_bridge(mesh: &mut MeshBuilder) {
    let bridge_length = align_to_edge(mesh, [751.0, 848.0], [543.0, 1337.0]);
    const BRIDGE_GREEN: Rgb = [84.0, 112.0, 98.0];
    const BRIDGE_GREEN_LIGHT: Rgb = [104.0, 132.0, 114.0];
    const PIER_GRANITE: Rgb = [156.0, 140.0, 130.0];
    const OBELISK_GRANITE: Rgb = [150.0, 148.0, 144.0];
    const SPAN_COUNT: f64 = 7.0;
    const FIRST_PIER: f64 = 22.0;
    const LAST_PIER: f64 = 508.0;
    const SPAN_LENGTH: f64 = (LAST_PIER - FIRST_PIER) / SPAN_COUNT;
    let deck_height = |distance: f64| 8.0 * (1.0 - pow((2.0 * (distance + 22.6)) / 554.3 - 1.0, 2.0));
    let side_sign = if mesh.to_scene(0.0, 10.0)[0] > mesh.to_scene(0.0, 0.0)[0] { 1.0 } else { -1.0 };
    let lamp_rows = [10.75 * side_sign, -11.85 * side_sign];
    for i in 0..=SPAN_COUNT as u32 {
        let distance = FIRST_PIER + f64::from(i) * SPAN_LENGTH;
        let pier_x = distance - bridge_length / 2.0;
        let deck_y = deck_height(distance);
        let pier_offset = -0.55 * side_sign;
        mesh.block(pier_x, -4.0, pier_offset, 4.6, 4.9, 27.0, 2.0, PIER_GRANITE).block(
            pier_x,
            0.9,
            pier_offset,
            3.8,
            0.4,
            25.6,
            2.0,
            PIER_GRANITE,
        );
        if deck_y > 2.6 {
            mesh.block(pier_x, 1.3, pier_offset, 2.2, deck_y - 2.5, 23.0, 17.0, BRIDGE_GREEN);
        }
        for lamp_z in lamp_rows {
            mesh.block(pier_x, deck_y - 1.4, lamp_z, 2.0, 2.9, 1.2, 17.0, BRIDGE_GREEN_LIGHT)
                .block(pier_x, deck_y + 1.5, lamp_z, 1.5, 0.3, 1.5, 17.0, BRIDGE_GREEN)
                .lathe(
                    pier_x,
                    deck_y + 1.8,
                    lamp_z,
                    &[[0.5, 0.0], [0.32, 0.5], [0.24, 3.0], [0.4, 3.2], [0.2, 3.5], [0.12, 4.8]],
                    17.0,
                    BRIDGE_GREEN,
                    LatheOptions::segments(7),
                )
                .ball(pier_x, deck_y + 6.9, lamp_z, [0.36, 0.42, 0.36], 19.0, [240.0, 232.0, 206.0], 5);
            for side in [1.0, -1.0] {
                mesh.bar([pier_x, deck_y + 5.0, lamp_z], [pier_x + side * 1.0, deck_y + 5.3, lamp_z], 0.12, 17.0, BRIDGE_GREEN).ball(
                    pier_x + side * 1.05,
                    deck_y + 5.7,
                    lamp_z,
                    [0.3, 0.34, 0.3],
                    19.0,
                    [240.0, 232.0, 206.0],
                    5,
                );
            }
        }
        if f64::from(i) < SPAN_COUNT {
            let arch_height = |distance2: f64| {
                let span_share = ((distance2 - distance) / SPAN_LENGTH) * 2.0 - 1.0;
                max(0.7, (deck_height(distance2) - 1.75) * (1.0 - span_share * span_share) + 0.9 * span_share * span_share)
            };
            for [rib_z, is_outer] in [[lamp_rows[0], 1.0], [lamp_rows[1], 1.0], [-0.6, 0.0]] {
                for i in 0..10 {
                    let from = distance + 1.0 + ((SPAN_LENGTH - 2.0) * f64::from(i)) / 10.0;
                    let to = distance + 1.0 + ((SPAN_LENGTH - 2.0) * (f64::from(i) + 1.0)) / 10.0;
                    mesh.bar(
                        [from - bridge_length / 2.0, arch_height(from), rib_z],
                        [to - bridge_length / 2.0, arch_height(to), rib_z],
                        if is_outer != 0.0 { 0.42 } else { 0.36 },
                        17.0,
                        BRIDGE_GREEN_LIGHT,
                    );
                    if is_outer != 0.0 {
                        let deck_from = deck_height(from) - 1.2;
                        let deck_to = deck_height(to) - 1.2;
                        if i != 0 && deck_from - arch_height(from) > 0.35 {
                            mesh.bar(
                                [from - bridge_length / 2.0, arch_height(from), rib_z],
                                [from - bridge_length / 2.0, deck_from, rib_z],
                                0.15,
                                17.0,
                                BRIDGE_GREEN,
                            );
                        }
                        if deck_from - arch_height(from) > 0.6 || deck_to - arch_height(to) > 0.6 {
                            if f64::from(i) < 10.0 / 2.0 {
                                mesh.bar(
                                    [from - bridge_length / 2.0, deck_from, rib_z],
                                    [to - bridge_length / 2.0, arch_height(to), rib_z],
                                    0.1,
                                    17.0,
                                    BRIDGE_GREEN,
                                );
                            } else {
                                mesh.bar(
                                    [from - bridge_length / 2.0, arch_height(from), rib_z],
                                    [to - bridge_length / 2.0, deck_to, rib_z],
                                    0.1,
                                    17.0,
                                    BRIDGE_GREEN,
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    for side in [1.0, -1.0] {
        let obelisk_x = 9.0 - bridge_length / 2.0;
        let obelisk_z = -0.55 * side_sign + side * 13.4;
        let bank_y = deck_height(0.0);
        mesh.block(obelisk_x, -2.0, obelisk_z, 3.0, bank_y + 2.5, 3.0, 2.0, OBELISK_GRANITE)
            .block(obelisk_x, bank_y + 0.5, obelisk_z, 2.4, 1.5, 2.4, 16.0, OBELISK_GRANITE)
            .block(obelisk_x, bank_y + 2.0, obelisk_z, 2.7, 0.3, 2.7, 16.0, OBELISK_GRANITE)
            .beam(
                [obelisk_x, bank_y + 2.3, obelisk_z],
                [obelisk_x, bank_y + 10.4, obelisk_z],
                [0.85, 0.85],
                [0.52, 0.52],
                16.0,
                OBELISK_GRANITE,
            )
            .block(obelisk_x, bank_y + 10.4, obelisk_z, 1.5, 0.35, 1.5, 23.0, BRIDGE_GREEN_LIGHT)
            .ball(obelisk_x, bank_y + 11.1, obelisk_z, [0.42, 0.42, 0.42], 11.0, [255.0, 190.0, 70.0], 10);
        mesh.placed(obelisk_x, obelisk_z, PI / 2.0, |mesh| {
            add_double_eagle(mesh, [0.0, bank_y + 11.4, 0.0], 1.9, 23.0, [60.0, 64.0, 56.0]);
        });
        mesh.block(obelisk_x, bank_y + 6.4, obelisk_z, 1.75, 0.3, 1.75, 23.0, [74.0, 82.0, 70.0]);
    }
}
