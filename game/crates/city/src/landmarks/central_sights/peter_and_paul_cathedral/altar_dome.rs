use super::super::kit::{GILDED_COLOR, SHOP_GLASS};
use super::kit::{ROOF_COLOR, WHITE, YELLOW};
use shared::geometry::{LatheOptions, MeshBuilder, OnionOptions};
use shared::js::{cos, sin};

/// Барабан и купол над алтарём.
pub fn add_altar_dome(builder: &mut MeshBuilder) {
    builder.lathe(18.0, 19.0, 0.0, &[[5.2, 0.0], [5.2, 9.5], [6.0, 10.0], [5.8, 10.8]], 15.0, YELLOW, LatheOptions::segments(16));
    for i in 0..8 {
        let angle = f64::from(i) * 0.7854;
        builder
            .lathe(
                18.0,
                21.6,
                0.0,
                &[[5.26, 0.0], [5.26, 5.4]],
                18.0,
                SHOP_GLASS,
                LatheOptions { start_angle: angle - 0.15, arc: Some(0.3), ..LatheOptions::segments(1) },
            )
            .block(18.0 + cos(angle + 0.39) * 5.2, 20.0, sin(angle + 0.39) * 5.2, 0.8, 8.6, 0.8, 15.0, WHITE);
    }
    builder
        .lathe(18.0, 29.8, 0.0, &[[5.5, 0.0], [5.3, 2.0], [4.4, 4.2], [2.6, 6.0], [1.6, 6.6]], 3.0, ROOF_COLOR, LatheOptions::segments(16))
        .lathe(18.0, 36.2, 0.0, &[[1.5, 0.0], [1.5, 2.4], [1.9, 2.7]], 15.0, YELLOW, LatheOptions::segments(8))
        .onion(18.0, 38.8, 0.0, 1.7, 4.0, 11.0, GILDED_COLOR, OnionOptions::default());
}
