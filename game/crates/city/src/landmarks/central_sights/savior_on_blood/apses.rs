use super::super::kit::ORNAMENT_WHITE;
use super::brick_decor::Kokoshnik;
use super::brick_decor::{DOME_GOLD, RED_BRICK, ROOF_TEAL, add_kokoshnik, place_at};
use crate::landmarks::facade_kit::{WindowStyle, add_window};
use shared::geometry::{LatheOptions, MeshBuilder, OnionOptions};
use std::f64::consts::PI;

/// Три алтарных выступа с золотыми главками.
pub fn add_apses(builder: &mut MeshBuilder) {
    place_at(builder, 0.0, 0.0, 0.0);
    for [z, apse_radius, apse_height] in [[0.0, 6.0, 20.0], [8.8, 4.0, 16.0], [-8.8, 4.0, 16.0]] {
        builder
            .lathe(
                23.0,
                0.0,
                z,
                &[[apse_radius, 0.0], [apse_radius, apse_height]],
                27.0,
                RED_BRICK,
                LatheOptions { start_angle: -PI / 2.0, arc: Some(PI), ..LatheOptions::segments(20) },
            )
            .lathe(
                23.0,
                apse_height,
                z,
                &[[apse_radius + 0.5, 0.0], [apse_radius + 0.5, 0.7], [apse_radius * 0.6, 2.0]],
                3.0,
                ROOF_TEAL,
                LatheOptions::segments(20),
            )
            .lathe(
                24.0,
                apse_height + 1.6,
                z,
                &[[apse_radius * 0.42, 0.0], [apse_radius * 0.42, 3.4], [apse_radius * 0.55, 3.8]],
                15.0,
                ORNAMENT_WHITE,
                LatheOptions::segments(14),
            )
            .onion(24.0, apse_height + 5.2, z, apse_radius * 0.6, apse_radius * 1.4, 11.0, DOME_GOLD, OnionOptions::default());
        for y in [2.2, 8.6, apse_height - 2.0] {
            builder.lathe(
                23.0,
                y,
                z,
                &[[apse_radius + 0.05, 0.0], [apse_radius + 0.35, 0.0], [apse_radius + 0.35, 0.5], [apse_radius + 0.05, 0.55]],
                15.0,
                ORNAMENT_WHITE,
                LatheOptions { start_angle: -PI / 2.0, arc: Some(PI), ..LatheOptions::segments(16) },
            );
        }
        for angle in [-50.0, 0.0, 50.0] {
            place_at(builder, 23.0, z, 90.0 + angle);
            add_window(
                builder,
                0.0,
                10.0,
                1.2,
                3.6,
                apse_radius - 0.02,
                WindowStyle { arch_rise: 0.6, frame_color: ORNAMENT_WHITE, panes: [2.0, 4.0], ..WindowStyle::default() },
            );
            add_kokoshnik(
                builder,
                0.0,
                apse_height - 1.3,
                2.6,
                1.6,
                apse_radius,
                0.25,
                Kokoshnik { has_mosaic: true, segments: 8, inner: None, ..Kokoshnik::default() },
            );
        }
        place_at(builder, 0.0, 0.0, 0.0);
    }
}
