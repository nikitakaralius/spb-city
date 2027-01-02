//! Крейсер «Аврора» у причала, подлодка, парусники и Дом Советов.

use crate::landmarks::add_guard;
use shared::geometry::{HullOptions, LatheOptions, MeshBuilder, Rgb, TubeOptions};
use shared::js::{max, pow};
use shared::landmarks::statues::{FigureOptions, add_statue};
use std::f64::consts::PI;

const SHIP_WHITE: Rgb = [232.0, 232.0, 226.0];
const HULL_BLACK: Rgb = [34.0, 36.0, 40.0];
const PORTHOLE_COLOR: Rgb = [44.0, 54.0, 62.0];
/// Обводы корпуса: острота носа, полнота кормы и подъём палубы к носу.
struct HullShape {
    bow: f64,
    stern_fullness: f64,
    sheer: f64,
}

impl Default for HullShape {
    fn default() -> Self {
        Self { bow: 2.6, stern_fullness: 0.72, sheer: 1.4 }
    }
}

fn hull_sections(hull_length: f64, beam: f64, deck_height: f64, shape: &HullShape) -> Vec<[f64; 4]> {
    let mut sections = Vec::new();
    for i in 0..=14 {
        let s = (f64::from(i) / 14.0) * 2.0 - 1.0;
        let fullness = if s > 0.0 { 1.0 - pow(s, shape.bow) } else { 1.0 - (1.0 - shape.stern_fullness) * pow(-s, 3.0) };
        sections.push([
            (s * hull_length) / 2.0,
            max(0.12, (beam / 2.0) * fullness * (if s > 0.0 { 0.93 - 0.12 * s } else { 0.93 })),
            max(0.25, (beam / 2.0) * fullness),
            deck_height + (if s > 0.0 { shape.sheer * s * s } else { 0.5 * s * s }),
        ]);
    }
    sections
}

/// Ряд иллюминаторов по обоим бортам.
fn add_portholes(builder: &mut MeshBuilder, from_x: f64, to_x: f64, z: f64, sections: &[[f64; 4]], count: u32, size: f64) {
    for i in 0..count {
        let x = from_x + ((to_x - from_x) * f64::from(i)) / (f64::from(count) - 1.0);
        let index = sections.iter().position(|section| section[0] >= x).unwrap_or(0).max(1);
        let previous = sections[index - 1];
        let next = sections[index];
        let t = (x - previous[0]) / (next[0] - previous[0]);
        let lerp_section = |channel: usize| previous[channel] + (next[channel] - previous[channel]) * t;
        let water_half_beam = lerp_section(1);
        let deck_half_beam = lerp_section(2);
        let deck_z = lerp_section(3);
        let chine_z = -2.1 + (deck_z + 2.1) * 0.45;
        let chine_half_beam = (water_half_beam * 2.0 + deck_half_beam) / 3.0;
        let hole_z = z + size * 0.8;
        let half_beam = if hole_z < chine_z {
            water_half_beam + ((chine_half_beam - water_half_beam) * (hole_z + 1.65)) / (chine_z + 1.65)
        } else {
            chine_half_beam + ((deck_half_beam - chine_half_beam) * (hole_z - chine_z)) / (deck_z - chine_z)
        };
        for side in [1.0, -1.0] {
            builder.block(x, z, side * half_beam, size * 1.6, size * 1.6, 0.16, 18.0, PORTHOLE_COLOR);
        }
    }
}

/// Палубная надстройка с крышей и окнами.
#[allow(clippy::too_many_arguments)]
fn add_deckhouse(
    builder: &mut MeshBuilder,
    x: f64,
    z: f64,
    house_length: f64,
    house_width: f64,
    house_height: f64,
    color: Rgb,
    window_count: u32,
) {
    builder.block(x, z, 0.0, house_length, house_height, house_width, 15.0, color).block(
        x,
        z + house_height,
        0.0,
        house_length + 0.7,
        0.18,
        house_width + 0.7,
        15.0,
        SHIP_WHITE,
    );
    for i in 0..window_count {
        for side in [1.0, -1.0] {
            builder.block(
                x - house_length / 2.0 + (house_length * (f64::from(i) + 0.5)) / f64::from(window_count),
                z + house_height * 0.45,
                (side * house_width) / 2.0,
                (house_length / f64::from(window_count)) * 0.5,
                house_height * 0.34,
                0.12,
                18.0,
                PORTHOLE_COLOR,
            );
        }
    }
    for end in [1.0, -1.0] {
        builder.block(
            x + (end * house_length) / 2.0,
            z + house_height * 0.45,
            0.0,
            0.12,
            house_height * 0.34,
            house_width * 0.8,
            18.0,
            PORTHOLE_COLOR,
        );
    }
}

/// Крейсер, подлодка, парусники и заодно Дом Советов.
pub fn build_ships_and_soviet_house(builder: &mut MeshBuilder) {
    {
        const FUNNEL_COLOR: Rgb = [206.0, 160.0, 88.0];
        builder.at(-2608.7, -1247.9, 73.8);
        let cruiser_hull = hull_sections(93.0, 20.0, 4.2, &HullShape { sheer: 1.8, ..HullShape::default() });
        builder.hull(&cruiser_hull, -2.1, HULL_BLACK, HullOptions { below_waterline: [112.0, 40.0, 32.0], deck: [132.0, 104.0, 78.0] });
        add_portholes(builder, -34.0, 26.0, 2.1, &cruiser_hull, 14, 0.32);
        add_deckhouse(builder, -6.0, 4.2, 52.0, 13.5, 2.7, FUNNEL_COLOR, 16);
        add_deckhouse(builder, -4.0, 6.9, 44.0, 11.0, 2.6, FUNNEL_COLOR, 13);
        add_deckhouse(builder, 19.0, 9.6, 10.0, 10.5, 2.6, SHIP_WHITE, 4);
        builder.block(20.0, 12.3, 0.0, 5.0, 2.4, 14.5, 15.0, SHIP_WHITE).block(22.4, 13.0, 0.0, 0.2, 1.1, 13.0, 18.0, PORTHOLE_COLOR);
        for funnel_x in [-13.0, 3.0] {
            builder.lathe(funnel_x, 9.5, 0.0, &[[2.0, 0.0], [2.0, 10.4]], 15.0, FUNNEL_COLOR, LatheOptions::segments(20)).lathe(
                funnel_x,
                19.9,
                0.0,
                &[[2.12, 0.0], [2.12, 2.2], [1.7, 2.25], [1.7, 1.2]],
                15.0,
                HULL_BLACK,
                LatheOptions::segments(20),
            );
            for side in [1.0, -1.0] {
                builder.lathe(
                    funnel_x + 5.0,
                    9.5,
                    side * 3.8,
                    &[[0.45, 0.0], [0.45, 2.2], [0.8, 2.8], [0.7, 3.4]],
                    15.0,
                    FUNNEL_COLOR,
                    LatheOptions::segments(10),
                );
            }
        }
        for [mast_x, mast_height] in [[33.0, 26.0], [-30.0, 23.0]] {
            builder.tapered_bar([mast_x, 4.5, 0.0], [mast_x, mast_height, 0.0], [0.32, 0.14], 15.0, FUNNEL_COLOR).bar(
                [mast_x, mast_height * 0.72, -3.4],
                [mast_x, mast_height * 0.72, 3.4],
                0.09,
                15.0,
                FUNNEL_COLOR,
            );
            for side in [1.0, -1.0] {
                builder.bar([mast_x, mast_height - 1.0, 0.0], [mast_x - 7.0, 5.0, side * 7.0], 0.035, 23.0, HULL_BLACK);
            }
        }
        builder.bar([33.0, 24.0, 0.0], [-30.0, 21.0, 0.0], 0.03, 23.0, HULL_BLACK);
        for x in [-16.0, -6.0, 4.0, 12.0] {
            for side in [1.0, -1.0] {
                builder.ball(x, 10.35, side * 5.7, [2.9, 0.75, 0.95], 15.0, SHIP_WHITE, 14);
            }
        }
        builder.bar([33.0, 6.5, 0.0], [43.0, 12.0, 0.0], 0.2, 15.0, FUNNEL_COLOR).solid(0.0, 0.0, 90.0, 18.0);
    }
    {
        const SUBMARINE_COLOR: Rgb = [58.0, 62.0, 66.0];
        builder.at(-2246.0, -764.2, 42.5);
        builder
            .tube(
                &[
                    [-37.0, -2.4, 0.0, 0.4, 0.3],
                    [-30.0, -1.9, 0.0, 1.8, 1.5],
                    [-15.0, -1.5, 0.0, 3.0, 2.4],
                    [8.0, -1.4, 0.0, 3.2, 2.6],
                    [26.0, -1.4, 0.0, 2.6, 2.3],
                    [35.0, -1.2, 0.0, 1.5, 1.9],
                    [38.0, -1.0, 0.0, 0.4, 1.3],
                ],
                15.0,
                SUBMARINE_COLOR,
                TubeOptions { segments: Some(14), steps: Some(4), ..TubeOptions::default() },
            )
            .block(0.0, 0.75, 0.0, 62.0, 0.42, 2.5, 15.0, [50.0, 54.0, 58.0]);
        builder
            .lathe(
                4.0,
                1.1,
                0.0,
                &[[1.0, 0.0], [0.96, 4.2], [0.86, 4.6]],
                15.0,
                SUBMARINE_COLOR,
                LatheOptions { scale_x: 5.2, scale_z: 1.15, ..LatheOptions::segments(16) },
            )
            .block(4.0, 5.6, 0.0, 8.4, 0.12, 1.6, 15.0, [50.0, 54.0, 58.0]);
        for periscope_x in [2.5, 4.2, 6.0] {
            builder.bar([periscope_x, 5.6, 0.0], [periscope_x, 8.6 + periscope_x * 0.2, 0.0], 0.12, 15.0, SUBMARINE_COLOR);
        }
        for i in 0..4 {
            builder.block(6.8 - f64::from(i) * 1.1, 4.0, 1.12, 0.5, 0.5, 0.12, 18.0, PORTHOLE_COLOR).block(
                6.8 - f64::from(i) * 1.1,
                4.0,
                -1.12,
                0.5,
                0.5,
                0.12,
                18.0,
                PORTHOLE_COLOR,
            );
        }
        builder.tapered_bar([-34.0, -1.0, 0.0], [-37.0, 2.4, 0.0], [0.5, 0.3], 15.0, SUBMARINE_COLOR).solid(0.0, 0.0, 70.0, 5.0);
    }
    for (x, y, yaw, hull_length, beam, hull_color, stripe_color, mast_count) in [
        (694.6, 1403.5, 24.2, 64.0, 11.0, [72.0, 48.0, 36.0], [196.0, 164.0, 96.0], 3),
        (-563.3, 972.7, 229.1, 60.0, 12.5, [84.0, 60.0, 46.0], SHIP_WHITE, 2),
    ] {
        builder.at(x, y, yaw);
        const DECK_Z: f64 = 3.0;
        let sections = hull_sections(hull_length, beam, DECK_Z, &HullShape { sheer: 1.7, stern_fullness: 0.82, ..HullShape::default() });
        builder.hull(&sections, -2.1, hull_color, HullOptions { below_waterline: [52.0, 44.0, 40.0], deck: [158.0, 124.0, 84.0] });
        add_portholes(builder, -hull_length * 0.36, hull_length * 0.24, 1.2, &sections, 13, 0.5);
        builder.block(-hull_length * 0.02, 2.35, 0.0, hull_length * 0.66, 0.28, beam * 0.965, 15.0, stripe_color);
        add_deckhouse(builder, -hull_length * 0.27, DECK_Z + 0.3, hull_length * 0.36, beam * 0.72, 2.7, hull_color, 9);
        add_deckhouse(builder, -hull_length * 0.36, DECK_Z + 3.0, hull_length * 0.2, beam * 0.62, 2.4, hull_color, 5);
        add_deckhouse(builder, hull_length * 0.12, DECK_Z + 0.1, hull_length * 0.22, beam * 0.55, 2.5, hull_color, 6);
        builder.tapered_bar(
            [hull_length * 0.44, DECK_Z + 1.2, 0.0],
            [hull_length * 0.64, DECK_Z + 5.0, 0.0],
            [0.3, 0.12],
            15.0,
            hull_color,
        );
        for i in 0..mast_count {
            let mast_x = hull_length * (0.3 - f64::from(i) * (if mast_count > 2 { 0.27 } else { 0.42 }));
            let mast_height = hull_length * (if i == 1 || mast_count < 3 { 0.5 } else { 0.42 });
            builder.tapered_bar([mast_x, DECK_Z, 0.0], [mast_x, DECK_Z + mast_height, 0.0], [0.36, 0.12], 15.0, hull_color);
            for [yard_level, yard_span] in [[0.42, 0.9], [0.64, 0.7], [0.83, 0.45]] {
                builder
                    .bar(
                        [mast_x + 0.3, DECK_Z + mast_height * yard_level, -beam * yard_span],
                        [mast_x + 0.3, DECK_Z + mast_height * yard_level, beam * yard_span],
                        0.13,
                        15.0,
                        hull_color,
                    )
                    .tube(
                        &[
                            [mast_x + 0.3, DECK_Z + mast_height * yard_level + 0.25, -beam * yard_span * 0.85, 0.2],
                            [mast_x + 0.3, DECK_Z + mast_height * yard_level + 0.32, 0.0, 0.32],
                            [mast_x + 0.3, DECK_Z + mast_height * yard_level + 0.25, beam * yard_span * 0.85, 0.2],
                        ],
                        15.0,
                        SHIP_WHITE,
                        TubeOptions { segments: Some(6), steps: Some(1), ..TubeOptions::default() },
                    );
            }
            for side in [1.0, -1.0] {
                for shroud_offset in [-2.2, 0.0, 2.2] {
                    builder.bar(
                        [mast_x - 1.0 + shroud_offset, DECK_Z + 0.4, side * beam * 0.46],
                        [mast_x, DECK_Z + mast_height * 0.62, 0.0],
                        0.03,
                        23.0,
                        HULL_BLACK,
                    );
                }
            }
        }
        builder.solid(0.0, 0.0, hull_length * 0.94, beam * 0.9);
    }
    {
        const STONE_COLOR: Rgb = [190.0, 182.0, 170.0];
        const FIGURE_COLOR: Rgb = [150.0, 142.0, 130.0];
        builder.at(535.5, -9676.9, 1.7);
        builder.block(-1.4, 0.0, 0.0, 3.4, 6.6, 86.0, 2.0, [142.0, 132.0, 126.0]).block(-1.4, 6.6, 0.0, 3.8, 0.5, 86.8, 15.0, STONE_COLOR);
        for i in 0..14 {
            builder.column(-1.5, 7.1, -39.0 + f64::from(i) * 6.0, 1.15, 20.6, 15.0, STONE_COLOR);
        }
        builder
            .block(-0.9, 27.7, 0.0, 4.4, 1.4, 103.0, 15.0, STONE_COLOR)
            .block(-0.7, 29.1, 0.0, 3.6, 5.2, 101.0, 15.0, STONE_COLOR)
            .block(-1.2, 34.3, 0.0, 5.4, 0.9, 104.0, 15.0, STONE_COLOR);
        for i in 0..40 {
            add_guard(builder, [-2.75, 29.5, -46.8 + f64::from(i) * 2.4], 2.25, 15.0, FIGURE_COLOR, false);
        }
        builder.block(3.0, 35.2, 0.0, 6.0, 3.4, 34.0, 15.0, STONE_COLOR).block(3.0, 38.6, 0.0, 6.8, 0.6, 35.0, 15.0, STONE_COLOR);
        const EMBLEM_X: f64 = 0.2;
        builder
            .lathe(
                EMBLEM_X,
                43.0,
                0.0,
                &[[0.01, 0.0], [2.9, 0.05], [3.2, 0.5], [2.6, 0.9], [0.01, 0.95]],
                23.0,
                FIGURE_COLOR,
                LatheOptions::segments(20),
            )
            .block(EMBLEM_X - 0.6, 39.2, 0.0, 1.6, 4.4, 8.5, 15.0, STONE_COLOR);
        for side in [1.0, -1.0] {
            add_statue(
                builder,
                [EMBLEM_X - 0.8, 39.2, side * 6.2],
                2.3,
                PI,
                23.0,
                FIGURE_COLOR,
                FigureOptions { has_robe: true, ..FigureOptions::default() },
            );
        }
        builder.ball(EMBLEM_X - 1.5, 41.8, 0.0, [0.3, 2.1, 1.8], 23.0, FIGURE_COLOR, 14).solid(-1.2, 0.0, 4.0, 87.0);
    }
}
