use crate::landmarks::city_landmarks::aurora_cruiser::kit::{FITTINGS_DARK, PORTHOLE_COLOR, SHIP_GREY};
use shared::geometry::{LatheOptions, MeshBuilder};

/// Три трубы
pub fn add_funnels(mesh: &mut MeshBuilder) {
    for funnel_x in [23.5, 11.8, 0.2] {
        mesh.lathe(
            funnel_x,
            8.0,
            0.0,
            &[[2.0, 0.0], [2.0, 1.4], [1.62, 1.8], [1.62, 14.6], [1.72, 14.8], [1.72, 15.0]],
            40.0,
            SHIP_GREY,
            LatheOptions::segments(22),
        )
        .lathe(
            funnel_x,
            22.8,
            0.0,
            &[[1.66, 0.0], [1.66, 2.0], [1.86, 2.1], [1.86, 2.4], [1.45, 2.4], [1.4, 0.4], [0.01, 0.4]],
            40.0,
            PORTHOLE_COLOR,
            LatheOptions::segments(22),
        )
        .bar([funnel_x + 1.85, 8.0, 0.0], [funnel_x + 1.85, 24.8, 0.0], 0.12, 23.0, SHIP_GREY)
        .lathe(funnel_x, 17.4, 0.0, &[[1.7, 0.0], [1.7, 0.15]], 23.0, FITTINGS_DARK, LatheOptions::segments(22));
    }
}

/// Две мачты с площадками, реями и вантами
pub fn add_masts(mesh: &mut MeshBuilder) {
    for (mast_x, mast_height, platforms) in [(28.8, 40.0, [[24.6, 1.2], [35.8, 1.0]]), (-27.6, 40.0, [[19.8, 1.2], [33.8, 1.0]])] {
        mesh.lathe(
            mast_x,
            7.0,
            0.0,
            &[[0.5, 0.0], [0.42, 18.0], [0.26, 22.0], [0.12, mast_height - 7.0]],
            23.0,
            SHIP_GREY,
            LatheOptions::segments(10),
        );
        for [platform_y, platform_radius] in platforms {
            mesh.lathe(
                mast_x,
                platform_y,
                0.0,
                &[[0.3, 0.0], [platform_radius, 0.3], [platform_radius, 1.3], [platform_radius - 0.06, 1.3], [platform_radius - 0.06, 0.4]],
                40.0,
                SHIP_GREY,
                LatheOptions::segments(14),
            );
        }
        for [yard_y, yard_half] in [[22.5, 7.5], [31.0, 5.5]] {
            mesh.bar([mast_x + 0.2, yard_y, -yard_half], [mast_x + 0.2, yard_y, yard_half], 0.11, 23.0, SHIP_GREY);
        }
        for side in [1.0, -1.0] {
            for shroud_x in [-2.4, -1.0, 0.6] {
                mesh.bar([mast_x + shroud_x, 7.0, side * 6.6], [mast_x, 29.0, 0.0], 0.03, 23.0, FITTINGS_DARK);
            }
            mesh.bar(
                [mast_x + 0.2, 31.0, side * 5.4],
                [mast_x + (if mast_x > 0.0 { -1.0 } else { 1.0 }) * 1.0, 8.0, side * 6.4],
                0.02,
                23.0,
                FITTINGS_DARK,
            );
        }
    }
}

/// Тросы между мачтами и флагштоки
pub fn add_rigging(mesh: &mut MeshBuilder) {
    mesh.bar([28.8, 39.0, 0.0], [-27.6, 39.0, 0.0], 0.025, 23.0, FITTINGS_DARK)
        .bar([28.8, 36.0, 0.0], [60.0, 9.6, 0.0], 0.035, 23.0, FITTINGS_DARK)
        .bar([-27.6, 36.0, 0.0], [-60.0, 6.0, 0.0], 0.035, 23.0, FITTINGS_DARK)
        .bar([28.8, 28.0, 0.0], [46.0, 9.4, 0.0], 0.03, 23.0, FITTINGS_DARK);
    mesh.bar([60.7, 9.4, 0.0], [61.2, 17.0, 0.0], 0.07, 23.0, SHIP_GREY).bar([-60.6, 5.5, 0.0], [-61.6, 13.6, 0.0], 0.07, 23.0, SHIP_GREY);
}
