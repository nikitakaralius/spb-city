use super::super::kit::{GILDED_COLOR, SHOP_GLASS};
use super::kit::{BASE_YAW, TOWER_X, WHITE, YELLOW, add_winged_ornament};
use crate::landmarks::facade_kit::{WindowStyle, add_balustrade, add_pediment, add_urn, add_window};
use crate::landmarks::octagon;
use crate::landmarks::{add_clock_face, add_guard};
use shared::geometry::{LatheOptions, MeshBuilder, WallSlab, add_wall_slab};
use shared::landmarks::statues::add_capital;

/// Объёмы колокольни, сужаются ярусами.
pub fn add_tower_body(builder: &mut MeshBuilder) {
    builder
        .at(37.1, 1240.9, BASE_YAW)
        .block(TOWER_X, 0.0, 0.0, 16.0, 20.0, 26.0, 15.0, YELLOW)
        .block(TOWER_X, 20.0, 0.0, 17.0, 1.0, 27.0, 15.0, WHITE)
        .block(TOWER_X, 21.0, 0.0, 13.0, 12.0, 13.0, 15.0, YELLOW)
        .block(TOWER_X, 33.0, 0.0, 14.2, 1.0, 14.2, 15.0, WHITE)
        .block(TOWER_X, 34.0, 0.0, 10.5, 12.4, 10.5, 15.0, YELLOW)
        .block(TOWER_X, 46.4, 0.0, 12.0, 0.9, 12.0, 15.0, WHITE);
}

/// Два яруса с окнами и часы на четыре стороны.
pub fn add_tower_tiers(builder: &mut MeshBuilder, tower_origin: [f64; 2]) {
    for turn in 0..4 {
        builder.at(tower_origin[0], -tower_origin[1], BASE_YAW + f64::from(turn) * 90.0);
        for [half_width, y, tier_height, window_radius, window_height] in [[6.5, 21.0, 12.0, 1.25, 6.4], [5.25, 34.0, 12.4, 1.2, 7.0]] {
            for side in [1.0, -1.0] {
                for x in [half_width - 0.6, half_width - 2.0] {
                    add_wall_slab(builder, WallSlab::new(side * x, y, 0.95, tier_height, half_width, half_width + 0.35, WHITE));
                    add_capital(builder, [side * x, y + tier_height - 1.3, half_width + 0.1], 0.44, 1.3, 15.0, WHITE, true);
                }
            }
            add_window(
                builder,
                0.0,
                y + 2.4,
                window_radius * 2.0,
                window_height,
                half_width,
                WindowStyle {
                    arch_rise: window_radius,
                    frame_color: WHITE,
                    panes: [3.0, 6.0],
                    frame_width: 0.45,
                    segments: 10,
                    ..WindowStyle::default()
                },
            );
            add_winged_ornament(builder, 0.0, y + window_height + 3.35, half_width + 0.2, 1.1, WHITE, 15.0);
            add_wall_slab(
                builder,
                WallSlab::new(0.0, y + tier_height - 0.05, half_width * 2.0 + 0.9, 0.3, half_width, half_width + 0.75, WHITE),
            );
            if y > 30.0 {
                for side in [1.0, -1.0] {
                    add_urn(builder, side * (half_width + 0.75), y, half_width + 0.75, 1.15, WHITE);
                }
            }
            add_pediment(builder, 0.0, y + window_height + 3.1, 4.6, 1.0, half_width, half_width + 0.45, WHITE, true);
            add_balustrade(builder, -1.6, 1.6, y + 1.1, half_width + 0.35, WHITE, 1.1, 0.5);
        }
        add_clock_face(builder, 0.0, 50.4, 5.9, 1.5);
        builder.lathe(0.0, 48.2, 5.1, &[[2.0, 0.0], [2.0, 4.2], [1.2, 5.0]], 11.0, GILDED_COLOR, LatheOptions::segments(12));
    }
}

/// Восьмигранная главка, шпиль и ангел.
pub fn add_spire(builder: &mut MeshBuilder) {
    builder.at(37.1, 1240.9, BASE_YAW);
    builder
        .lathe(TOWER_X, 47.3, 0.0, &[[6.2, 0.0], [6.4, 1.8], [5.4, 4.6], [3.8, 6.8], [3.3, 8.4]], 11.0, GILDED_COLOR, octagon())
        .lathe(TOWER_X, 55.6, 0.0, &[[3.2, 0.0], [3.2, 5.6], [3.8, 5.9], [3.6, 6.6]], 15.0, WHITE, octagon())
        .lathe(TOWER_X, 62.0, 0.0, &[[3.5, 0.0], [3.0, 2.0], [2.1, 3.4], [1.9, 3.8]], 11.0, GILDED_COLOR, octagon())
        .lathe(TOWER_X, 65.6, 0.0, &[[1.9, 0.0], [1.9, 3.0], [2.3, 3.3]], 15.0, WHITE, octagon())
        .lathe(TOWER_X, 68.8, 0.0, &[[2.2, 0.0], [1.5, 1.6], [1.2, 3.0], [0.22, 43.0], [0.12, 45.6]], 11.0, GILDED_COLOR, octagon());
    for i in 0..8 {
        let angle = f64::from(i) * 0.7854;
        builder.lathe(
            TOWER_X,
            56.8,
            0.0,
            &[[3.24, 0.0], [3.24, 3.4]],
            18.0,
            SHOP_GLASS,
            LatheOptions { start_angle: angle - 0.17, arc: Some(0.34), ..LatheOptions::segments(1) },
        );
        builder.lathe(
            TOWER_X,
            66.0,
            0.0,
            &[[1.94, 0.0], [1.94, 2.1]],
            18.0,
            SHOP_GLASS,
            LatheOptions { start_angle: angle - 0.15, arc: Some(0.3), ..LatheOptions::segments(1) },
        );
    }
    builder.ball(TOWER_X, 115.0, 0.0, [0.8, 0.8, 0.8], 11.0, GILDED_COLOR, 14);
    add_guard(builder, [TOWER_X, 115.8, 0.0], 2.0, 11.0, GILDED_COLOR, true);
    builder.cross(TOWER_X, 116.4, 0.0, 3.4);
}
