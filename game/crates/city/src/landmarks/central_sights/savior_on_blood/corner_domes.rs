use super::super::kit::ORNAMENT_WHITE;
use super::brick_decor::Kokoshnik;
use super::brick_decor::{MOSAIC_BLUE, RED_BRICK, WINDOW_NAVY, add_kokoshnik_ring};
use shared::geometry::{LatheOptions, LatheUv, MeshBuilder, OnionOptions};
use shared::js::{cos, sin};

/// Четыре пёстрых купола вокруг шатра.
pub fn add_corner_domes(builder: &mut MeshBuilder) {
    for (x, z, dome_color, is_opaque) in [
        (-7.0, 8.8, [44.0, 110.0, 180.0], 1.0),
        (13.0, 8.8, [60.0, 150.0, 90.0], 0.0),
        (-7.0, -8.8, [214.0, 160.0, 50.0], 1.0),
        (13.0, -8.8, [70.0, 120.0, 190.0], 0.0),
    ] {
        builder.block(x, 24.0, z, 8.4, 2.4, 8.4, 27.0, RED_BRICK);
        add_kokoshnik_ring(builder, x, z, 4.0, 25.8, 6.4, 3.6, 4, Kokoshnik { fill: MOSAIC_BLUE, ..Kokoshnik::in_ring() }, 0.0);
        builder
            .lathe(x, 26.0, z, &[[3.5, 0.0], [3.5, 9.8], [4.2, 10.2], [4.2, 11.0]], 15.0, ORNAMENT_WHITE, LatheOptions::segments(16))
            .lathe(x, 33.6, z, &[[3.56, 0.0], [3.56, 1.5]], 15.0, MOSAIC_BLUE, LatheOptions::segments(16))
            .lathe(x, 28.4, z, &[[3.55, 0.0], [3.55, 1.0]], 27.0, RED_BRICK, LatheOptions::segments(16));
        for i in 0..8 {
            let angle = f64::from(i) * 0.7854;
            builder.lathe(
                x,
                29.9,
                z,
                &[[3.58, 0.0], [3.58, 3.0]],
                18.0,
                WINDOW_NAVY,
                LatheOptions { start_angle: angle - 0.13, arc: Some(0.26), ..LatheOptions::segments(1) },
            );
            builder.lathe(
                x + cos(angle + 0.39) * 3.6,
                29.4,
                z + sin(angle + 0.39) * 3.6,
                &[[0.36, 0.0], [0.24, 0.4], [0.24, 3.8], [0.4, 4.2]],
                15.0,
                ORNAMENT_WHITE,
                LatheOptions::segments(6),
            );
        }
        add_kokoshnik_ring(
            builder,
            x,
            z,
            3.7,
            35.0,
            2.5,
            1.5,
            8,
            Kokoshnik { segments: 6, fill: [206.0, 168.0, 82.0], inner: None, ..Kokoshnik::in_ring() },
            0.0,
        );
        builder.onion(
            x,
            36.8,
            z,
            5.0,
            12.2,
            21.0,
            dome_color,
            OnionOptions {
                lathe: LatheOptions {
                    uv: LatheUv::Turn { u_repeats: 10.0, v_repeats: 4.0 },
                    alpha: if is_opaque != 0.0 { 255.0 } else { 120.0 },
                    ..LatheOptions::segments(32)
                },
                without_cross: false,
            },
        );
    }
}
