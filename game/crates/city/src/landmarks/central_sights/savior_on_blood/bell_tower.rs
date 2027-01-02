use super::super::kit::{ORNAMENT_WHITE, add_mosaic_icon};
use super::brick_decor::Kokoshnik;
use super::brick_decor::{
    DOME_GOLD, MOSAIC_BLUE, RED_BRICK, ROOF_TEAL, WINDOW_NAVY, add_enamel_tile, add_kokoshnik, add_kokoshnik_ring, place_at,
};
use shared::geometry::{LatheOptions, MeshBuilder, OnionOptions, SlabFaces, WallSlab, add_wall_slab};
use shared::js::{cos, sin};

const TOWER_RADIUS: f64 = 8.0;
/// Круглый ствол колокольни с изразцовыми щитами.
fn add_tower_shaft(builder: &mut MeshBuilder) {
    builder
        .lathe(-24.0, 0.0, 0.0, &[[TOWER_RADIUS, 0.0], [TOWER_RADIUS, 31.0]], 27.0, RED_BRICK, LatheOptions::segments(20))
        .block(-18.0, 0.0, 0.0, 6.0, 24.0, 11.0, 27.0, RED_BRICK)
        .lathe(
            -24.0,
            0.0,
            0.0,
            &[[TOWER_RADIUS + 0.4, 0.0], [TOWER_RADIUS + 0.4, 2.2], [TOWER_RADIUS, 2.4]],
            2.0,
            [172.0, 164.0, 152.0],
            LatheOptions::segments(20),
        );
    for y in [9.4, 14.0, 18.6, 23.2, 27.8] {
        builder.lathe(
            -24.0,
            y,
            0.0,
            &[[TOWER_RADIUS, 0.0], [TOWER_RADIUS + 0.45, 0.05], [TOWER_RADIUS + 0.45, 0.5], [TOWER_RADIUS, 0.6]],
            15.0,
            ORNAMENT_WHITE,
            LatheOptions::segments(20),
        );
    }
    for row in 0..4 {
        for i in 0..11 {
            place_at(builder, -24.0, 0.0, -90.0 + (f64::from(i) - 5.0) * 20.0);
            let tile_color = ([[206.0, 168.0, 82.0], MOSAIC_BLUE, [190.0, 62.0, 54.0], ROOF_TEAL, [226.0, 220.0, 204.0]])
                [((i * 2 + row * 3) % 5) as usize];
            add_wall_slab(
                builder,
                WallSlab::new(0.0, 10.8 + f64::from(row) * 4.6, 1.9, 2.4, TOWER_RADIUS - 0.1, TOWER_RADIUS + 0.14, ORNAMENT_WHITE)
                    .showing(SlabFaces::SIDES),
            );
            add_enamel_tile(builder, 0.0, 10.98 + f64::from(row) * 4.6, 1.56, 2.05, TOWER_RADIUS + 0.2, tile_color, i * 5 + row * 7);
        }
    }
}

/// Распятие под золотым навесом на западной стене.
fn add_crucifixion(builder: &mut MeshBuilder) {
    place_at(builder, -24.0, 0.0, -90.0);
    add_wall_slab(builder, WallSlab::new(0.0, 1.2, 5.4, 6.4, TOWER_RADIUS - 0.6, TOWER_RADIUS + 0.2, [214.0, 172.0, 70.0]).of(11.0));
    add_wall_slab(builder, WallSlab::new(0.0, 1.8, 1.0, 5.4, TOWER_RADIUS + 0.2, TOWER_RADIUS + 0.3, [52.0, 84.0, 140.0]));
    add_wall_slab(builder, WallSlab::new(0.0, 5.0, 3.4, 0.9, TOWER_RADIUS + 0.2, TOWER_RADIUS + 0.3, [52.0, 84.0, 140.0]));
    add_mosaic_icon(builder, 0.0, 1.7, 2.7, 4.6, TOWER_RADIUS + 0.34, [60.0, 66.0, 130.0], DOME_GOLD);
    for x in [-1.95, 1.95] {
        add_mosaic_icon(builder, x, 1.9, 1.0, 2.9, TOWER_RADIUS + 0.34, [130.0, 60.0, 50.0], DOME_GOLD);
    }
    add_kokoshnik(
        builder,
        0.0,
        7.2,
        7.6,
        3.6,
        TOWER_RADIUS - 0.2,
        2.2,
        Kokoshnik {
            has_mosaic: true,
            rim: DOME_GOLD,
            fill: [206.0, 168.0, 82.0],
            inner: Some(MOSAIC_BLUE),
            segments: 14,
            side: DOME_GOLD,
            ..Kokoshnik::default()
        },
    );
    add_wall_slab(builder, WallSlab::new(0.0, -2.6, 7.8, 3.6, TOWER_RADIUS - 0.6, TOWER_RADIUS + 2.1, [150.0, 142.0, 134.0]).of(2.0));
    for x in [-3.4, 3.4] {
        builder.column(x, 1.0, TOWER_RADIUS + 1.6, 0.3, 6.2, 15.0, ORNAMENT_WHITE);
    }
}

/// Звонница: столбы и колокола.
fn add_belfry(builder: &mut MeshBuilder) {
    add_kokoshnik_ring(
        builder,
        -24.0,
        0.0,
        TOWER_RADIUS - 0.3,
        29.6,
        5.2,
        3.4,
        10,
        Kokoshnik { fill: MOSAIC_BLUE, ..Kokoshnik::in_ring() },
        0.0,
    );
    place_at(builder, 0.0, 0.0, 0.0);
    builder.lathe(-24.0, 31.0, 0.0, &[[8.2, 0.0], [8.2, 1.2], [7.0, 1.3]], 15.0, ORNAMENT_WHITE, LatheOptions::segments(20)).lathe(
        -24.0,
        32.2,
        0.0,
        &[[4.4, 0.0], [4.4, 8.4]],
        15.0,
        [74.0, 58.0, 50.0],
        LatheOptions::segments(12),
    );
    for i in 0..8 {
        place_at(builder, 0.0, 0.0, 0.0);
        let angle = (f64::from(i) + 0.5) * 0.7854;
        builder.lathe(
            -24.0 + cos(angle) * 6.6,
            32.2,
            sin(angle) * 6.6,
            &[[1.0, 0.0], [1.0, 0.8], [0.75, 1.0], [0.95, 3.0], [0.75, 5.0], [1.05, 5.6], [1.05, 6.2]],
            15.0,
            ORNAMENT_WHITE,
            LatheOptions::segments(8),
        );
        place_at(builder, -24.0, 0.0, f64::from(i) * 45.0);
        builder.lathe(
            0.0,
            34.6,
            5.4,
            &[[0.85, 0.0], [0.75, 0.2], [0.45, 1.0], [0.05, 1.3]],
            23.0,
            [96.0, 84.0, 56.0],
            LatheOptions::segments(8),
        );
    }
}

/// Барабан и золотой купол над звонницей.
fn add_tower_dome(builder: &mut MeshBuilder) {
    place_at(builder, 0.0, 0.0, 0.0);
    builder
        .lathe(
            -24.0,
            38.4,
            0.0,
            &[[5.6, 0.0], [7.5, 0.0], [7.5, 1.6], [8.0, 1.8], [8.0, 2.4], [5.6, 4.0]],
            27.0,
            RED_BRICK,
            LatheOptions::segments(20),
        )
        .lathe(-24.0, 40.0, 0.0, &[[7.55, 0.0], [8.1, 0.1], [8.1, 0.6], [5.4, 2.2]], 15.0, ORNAMENT_WHITE, LatheOptions::segments(20));
    add_kokoshnik_ring(builder, -24.0, 0.0, 7.1, 39.4, 4.8, 3.2, 8, Kokoshnik { fill: MOSAIC_BLUE, ..Kokoshnik::in_ring() }, 0.0);
    builder
        .lathe(-24.0, 41.0, 0.0, &[[5.2, 0.0], [5.2, 7.0], [5.9, 7.4], [5.9, 8.4]], 15.0, ORNAMENT_WHITE, LatheOptions::segments(20))
        .lathe(-24.0, 46.6, 0.0, &[[5.26, 0.0], [5.26, 0.9]], 15.0, MOSAIC_BLUE, LatheOptions::segments(20));
    for i in 0..12 {
        builder.lathe(
            -24.0,
            43.2,
            0.0,
            &[[5.26, 0.0], [5.26, 2.6]],
            18.0,
            WINDOW_NAVY,
            LatheOptions { start_angle: f64::from(i) * 0.5236 - 0.1, arc: Some(0.2), ..LatheOptions::segments(1) },
        );
    }
    builder
        .onion(-24.0, 49.2, 0.0, 6.3, 14.5, 11.0, DOME_GOLD, OnionOptions { lathe: LatheOptions::segments(36), without_cross: false })
        .cross(-24.0, 63.6, 0.0, 3.4);
}

/// Колокольня.
pub fn add_bell_tower(builder: &mut MeshBuilder) {
    add_tower_shaft(builder);
    add_crucifixion(builder);
    add_belfry(builder);
    add_tower_dome(builder);
}
