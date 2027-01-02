use super::kit::{IVORY_WHITE, SPIRE_GOLD};
use crate::landmarks::facade_kit::{
    ColumnStyle, FacadeBelt, FacadeSpec, FloorRow, WindowStyle, add_balustrade, add_column, add_window, build_facade,
};
use crate::landmarks::{align_to_edge, octagon};
use shared::geometry::{LatheOptions, MeshBuilder, Rgb, SlabFaces, TubeOptions, WallSlab, add_wall_slab};
use shared::js::{cos, round, sin};
use std::f64::consts::PI;

/// Кунсткамера с многоярусной башней и армиллярной сферой.
pub fn add_kunstkamera(mesh: &mut MeshBuilder) {
    const FACADE_TEAL: Rgb = [88.0, 152.0, 152.0];
    let facade_style = FacadeSpec {
        wall_height: 11.5,
        depth: 0.3,
        wall_color: FACADE_TEAL,
        trim: IVORY_WHITE,
        bay_width: 2.9,
        panes: Some([2.0, 4.0]),
        window_frame_width: 0.26,
        plinth: Some((1.0, [164.0, 154.0, 146.0])),
        floor_rows: &[FloorRow::new(1.7, 1.15, 2.4), FloorRow::new(6.4, 1.15, 2.8)],
        belts: &[FacadeBelt::new(5.3, 0.35, 0.16), FacadeBelt::new(10.4, 0.4, 0.3), FacadeBelt::new(10.8, 0.7, 0.7)],
        ..FacadeSpec::default()
    };
    let add_wing = |mesh: &mut MeshBuilder, path: &[[f64; 2]]| {
        let facade = build_facade(mesh, path, &facade_style);
        let bay_count = round((facade.total_length() - 0.8) / 2.9);
        for i in 0..=bay_count as u32 {
            facade.go(mesh, 0.4 + ((facade.total_length() - 0.8) * f64::from(i)) / bay_count);
            add_wall_slab(mesh, WallSlab::new(0.0, 1.0, 0.55, 9.4, 0.3, 0.5, IVORY_WHITE).showing(SlabFaces::SIDES));
        }
    };
    add_wing(mesh, &[[-668.8, 248.4], [-654.8, 235.2]]);
    add_wing(mesh, &[[-654.8, 235.2], [-629.0, 265.2]]);
    add_wing(mesh, &[[-619.2, 276.8], [-592.6, 307.6]]);
    add_wing(mesh, &[[-592.6, 307.6], [-604.0, 317.6]]);
    {
        let center_width = align_to_edge(mesh, [-629.0, 265.2], [-619.2, 276.8]);
        mesh.block(0.0, 0.0, 0.0, center_width - 0.6, 11.5, 7.0, 15.0, IVORY_WHITE)
            .block(0.0, 0.0, 0.0, center_width - 0.4, 1.0, 7.3, 2.0, [164.0, 154.0, 146.0])
            .block(0.0, 10.6, 0.0, center_width + 0.6, 0.9, 8.2, 15.0, IVORY_WHITE)
            .block(0.0, 5.3, 0.0, center_width - 0.3, 0.35, 7.3, 15.0, IVORY_WHITE);
        for i in 0..5 {
            for [y, window_height, arch_radius] in [[1.7, 2.4, 0.0], [6.2, 3.4, 0.6]] {
                add_window(
                    mesh,
                    (f64::from(i) - 2.0) * 2.9,
                    y,
                    1.2,
                    window_height,
                    3.5,
                    WindowStyle {
                        arch_rise: arch_radius,
                        frame_color: FACADE_TEAL,
                        frame_width: 0.28,
                        panes: [2.0, 4.0],
                        ..WindowStyle::default()
                    },
                );
            }
        }
    }
    const TOWER_TURN: f64 = 49.5;
    const TOWER_X: f64 = -627.5;
    const TOWER_Z: f64 = 275.5;
    mesh.at(TOWER_X, TOWER_Z, TOWER_TURN)
        .block(0.0, 0.0, 0.0, 15.0, 12.0, 15.0, 15.0, IVORY_WHITE)
        .block(0.0, 11.4, 0.0, 16.0, 0.7, 16.0, 15.0, IVORY_WHITE)
        .block(0.0, 12.1, 0.0, 14.0, 4.4, 14.0, 15.0, FACADE_TEAL)
        .block(0.0, 16.5, 0.0, 15.0, 0.5, 15.0, 15.0, IVORY_WHITE);
    for side in 0..4 {
        mesh.at(TOWER_X, TOWER_Z, TOWER_TURN + f64::from(side) * 90.0);
        for x in [-6.6, -2.6, 2.6, 6.6] {
            add_wall_slab(mesh, WallSlab::new(x, 12.1, 0.8, 4.4, 7.0, 7.25, IVORY_WHITE).showing(SlabFaces::SIDES));
        }
        for x in [-4.6, 0.0, 4.6] {
            add_window(
                mesh,
                x,
                13.0,
                1.5,
                2.5,
                7.0,
                WindowStyle { frame_color: IVORY_WHITE, frame_width: 0.25, panes: [2.0, 3.0], ..WindowStyle::default() },
            );
        }
        add_balustrade(mesh, -7.0, 7.0, 17.0, 7.1, IVORY_WHITE, 1.0, 0.7);
    }
    mesh.at(TOWER_X, TOWER_Z, TOWER_TURN);
    let add_tower_tier = |mesh: &mut MeshBuilder, base_y: f64, radius: f64, tier_height: f64| {
        mesh.lathe(
            0.0,
            base_y,
            0.0,
            &[
                [radius, 0.0],
                [radius, tier_height],
                [radius + 0.7, tier_height + 0.15],
                [radius + 0.7, tier_height + 0.8],
                [radius, tier_height + 0.9],
            ],
            15.0,
            IVORY_WHITE,
            octagon(),
        );
        for i in 0..8 {
            mesh.at(TOWER_X, TOWER_Z, TOWER_TURN + f64::from(i) * 45.0);
            let face_distance = radius * cos(PI / 8.0);
            add_window(
                mesh,
                0.0,
                base_y + 1.0,
                radius * 0.32,
                tier_height - 2.2,
                face_distance,
                WindowStyle {
                    arch_rise: radius * 0.16,
                    frame_color: FACADE_TEAL,
                    frame_width: 0.32,
                    panes: [2.0, 5.0],
                    ..WindowStyle::default()
                },
            );
            for side in [1.0, -1.0] {
                add_column(
                    mesh,
                    side * radius * 0.33,
                    base_y + 0.2,
                    face_distance + 0.2,
                    radius * 0.05,
                    tier_height - 0.4,
                    ColumnStyle::plain(IVORY_WHITE, 6),
                );
            }
        }
        mesh.at(TOWER_X, TOWER_Z, TOWER_TURN);
    };
    add_tower_tier(mesh, 17.0, 5.6, 8.4);
    mesh.lathe(0.0, 26.2, 0.0, &[[6.2, 0.0], [6.2, 0.9]], 15.0, IVORY_WHITE, octagon());
    add_tower_tier(mesh, 26.6, 3.6, 6.4);
    mesh.lathe(
        0.0,
        33.9,
        0.0,
        &[[4.1, 0.0], [4.0, 1.0], [3.3, 2.6], [2.2, 3.8], [1.6, 4.2], [1.6, 5.8], [1.9, 6.0], [1.0, 7.0], [0.25, 7.6], [0.2, 9.0]],
        3.0,
        [92.0, 78.0, 72.0],
        LatheOptions::segments(16),
    );
    mesh.ball(0.0, 43.8, 0.0, [0.35, 0.35, 0.35], 11.0, SPIRE_GOLD, 8).bar([0.0, 42.7, 0.0], [0.0, 44.8, 0.0], 0.05, 11.0, SPIRE_GOLD);
    for i in 0..3 {
        let mut ring = Vec::new();
        for j in 0..=12 {
            let angle = (f64::from(j) / 12.0) * 6.2832;
            let cos_a = cos(angle);
            let sin_a = sin(angle);
            ring.push(if i == 0 {
                [cos_a, 43.8 + sin_a, 0.0, 0.07, 0.07]
            } else if i == 1 {
                [0.0, 43.8 + sin_a, cos_a, 0.07, 0.07]
            } else {
                [cos_a, 43.8, sin_a, 0.07, 0.07]
            });
        }
        mesh.tube(&ring, 11.0, SPIRE_GOLD, TubeOptions { segments: Some(5), steps: Some(1), ..TubeOptions::default() });
    }
}
