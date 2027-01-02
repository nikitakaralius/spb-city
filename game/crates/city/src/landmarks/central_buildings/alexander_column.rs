use super::kit::{add_lamp_candelabrum, add_railing_panel};
use crate::landmarks::add_guard;
use crate::landmarks::facade_kit::add_pediment;
use shared::geometry::{LatheOptions, Medallion, MeshBuilder, Rgb, SlabFaces, TubeOptions, WallSlab, add_medallion, add_wall_slab};
use shared::js::pow;
use shared::landmarks::statues::{ArmPose, FigureOptions, add_statue};
use std::f64::consts::PI;

/// Александровская колонна с ангелом, барельефами, оградой и фонарями.
pub fn add_alexander_column(mesh: &mut MeshBuilder) {
    const GRANITE_GREY: Rgb = [156.0, 146.0, 140.0];
    const BRONZE_DARK: Rgb = [74.0, 70.0, 60.0];
    const BRONZE_LIGHT: Rgb = [92.0, 86.0, 72.0];
    const GRANITE_RED: Rgb = [158.0, 112.0, 98.0];
    const MONUMENT_TURN: f64 = 36.0;
    const RELIEF_SHADOW: Rgb = [58.0, 54.0, 46.0];
    mesh.at(0.0, 0.0, MONUMENT_TURN)
        .block(0.0, 0.15, 0.0, 10.0, 0.45, 10.0, 2.0, GRANITE_GREY)
        .block(0.0, 0.6, 0.0, 8.8, 0.45, 8.8, 2.0, GRANITE_GREY)
        .block(0.0, 1.05, 0.0, 7.6, 0.5, 7.6, 2.0, GRANITE_GREY)
        .block(0.0, 1.55, 0.0, 6.8, 1.5, 6.8, 16.0, [150.0, 104.0, 92.0])
        .block(0.0, 3.05, 0.0, 6.9, 0.5, 6.9, 23.0, BRONZE_DARK)
        .block(0.0, 3.55, 0.0, 5.9, 4.3, 5.9, 23.0, BRONZE_DARK)
        .block(0.0, 7.85, 0.0, 6.5, 0.35, 6.5, 23.0, BRONZE_LIGHT)
        .block(0.0, 8.2, 0.0, 7.1, 0.45, 7.1, 23.0, BRONZE_DARK)
        .block(0.0, 8.65, 0.0, 5.2, 0.9, 5.2, 23.0, BRONZE_DARK);
    for i in 0..4 {
        mesh.at(0.0, 0.0, MONUMENT_TURN + f64::from(i) * 90.0);
        add_wall_slab(mesh, WallSlab::new(0.0, 3.9, 5.2, 3.6, 2.95, 3.02, RELIEF_SHADOW).of(23.0).showing(SlabFaces::SIDES));
        for side in [1.0, -1.0] {
            add_guard(mesh, [side * 1.55, 4.0, 3.12], 1.95, 23.0, BRONZE_LIGHT, false);
            let wing_vertex =
                |mesh: &mut MeshBuilder, x: f64, y: f64| mesh.add_vertex([x, y, 3.1], [0.0, 0.0, 1.0], 23.0, BRONZE_LIGHT, [x, y]);
            let wing_corners = [
                wing_vertex(mesh, side * 1.7, 5.2),
                wing_vertex(mesh, side * 2.55, 4.6),
                wing_vertex(mesh, side * 2.45, 6.9),
                wing_vertex(mesh, side * 1.8, 6.6),
            ];
            if side > 0.0 {
                mesh.add_quad(wing_corners);
            } else {
                mesh.add_quad([wing_corners[1], wing_corners[0], wing_corners[3], wing_corners[2]]);
            }
            mesh.ball(side * 2.95, 9.1, 2.95, [0.5, 0.75, 0.5], 23.0, BRONZE_LIGHT, 8);
        }
        add_medallion(mesh, [0.0, 5.5, 3.05], [0.6, 0.85], Medallion::Oval(BRONZE_LIGHT), 0.16, 12);
        add_medallion(mesh, [0.0, 5.5, 3.2], [0.35, 0.5], Medallion::Oval(BRONZE_DARK), 0.1, 10);
        add_pediment(mesh, 0.0, 6.4, 1.1, 0.45, 3.0, 3.2, BRONZE_LIGHT, false);
        for [x, lean] in [[-0.75, 1.0], [0.75, -1.0]] {
            mesh.bar([x, 4.1, 3.12], [x + lean * 1.6, 7.0, 3.12], 0.05, 23.0, BRONZE_LIGHT);
        }
        for x in [-0.7, 0.0, 0.7] {
            add_medallion(mesh, [x, 4.25, 3.05], [0.38, 0.22], Medallion::Oval(BRONZE_LIGHT), 0.2, 7);
        }
        for i in -3..=3 {
            add_medallion(
                mesh,
                [f64::from(i) * 0.62, 9.15 - (1.0 - pow(f64::from(i) / 3.0, 2.0)) * 0.3, 2.65],
                [0.32, 0.3],
                Medallion::Oval(BRONZE_LIGHT),
                0.3,
                7,
            );
        }
    }
    mesh.at(0.0, 0.0, MONUMENT_TURN)
        .lathe(0.0, 9.5, 0.0, &[[2.35, 0.0], [2.45, 0.25], [2.4, 0.6], [2.05, 0.8]], 23.0, BRONZE_LIGHT, LatheOptions::segments(28))
        .lathe(
            0.0,
            10.25,
            0.0,
            &[[1.93, 0.0], [1.9, 2.0], [1.86, 9.0], [1.76, 17.0], [1.6, 24.6]],
            16.0,
            GRANITE_RED,
            LatheOptions::segments(36),
        );
    mesh.lathe(
        0.0,
        34.8,
        0.0,
        &[[1.62, 0.0], [1.75, 0.15], [1.75, 0.35], [1.66, 0.4], [1.72, 0.6], [2.15, 0.95]],
        23.0,
        BRONZE_DARK,
        LatheOptions::segments(28),
    )
    .block(0.0, 35.75, 0.0, 4.7, 0.35, 4.7, 23.0, BRONZE_DARK)
    .block(0.0, 36.1, 0.0, 5.3, 0.55, 5.3, 23.0, BRONZE_LIGHT)
    .block(0.0, 36.65, 0.0, 4.3, 0.25, 4.3, 23.0, BRONZE_DARK)
    .lathe(
        0.0,
        36.9,
        0.0,
        &[[1.7, 0.0], [1.7, 0.25], [1.5, 0.35], [1.5, 1.9], [1.72, 2.05], [1.72, 2.3], [1.5, 2.5], [1.15, 3.1], [0.5, 3.45]],
        23.0,
        BRONZE_DARK,
        LatheOptions::segments(24),
    );
    const ANGEL_BASE_Y: f64 = 40.2;
    add_statue(
        mesh,
        [0.0, ANGEL_BASE_Y, 0.0],
        2.42,
        PI / 2.0,
        23.0,
        [80.0, 82.0, 66.0],
        FigureOptions {
            has_robe: true,
            has_wings: true,
            right_arm: ArmPose::Up,
            left_arm: ArmPose::Forward,
            is_low_detail: Some(false),
            ..FigureOptions::default()
        },
    );
    mesh.block(0.62, ANGEL_BASE_Y - 0.85, 1.42, 0.19, 6.6, 0.19, 23.0, RELIEF_SHADOW)
        .block(0.62, ANGEL_BASE_Y + 4.46, 1.42, 2.2, 0.19, 0.19, 23.0, RELIEF_SHADOW)
        .tube(
            &[
                [-0.5, ANGEL_BASE_Y - 0.5, 0.9, 0.05],
                [-0.1, ANGEL_BASE_Y - 0.1, 1.15, 0.09],
                [0.4, ANGEL_BASE_Y - 0.25, 1.3, 0.09],
                [0.9, ANGEL_BASE_Y - 0.2, 1.1, 0.07],
                [1.1, ANGEL_BASE_Y + 0.1, 0.8, 0.03],
            ],
            23.0,
            RELIEF_SHADOW,
            TubeOptions { segments: Some(6), ..TubeOptions::default() },
        );
    const RAILING_GREEN: Rgb = [44.0, 54.0, 48.0];
    const CANDELABRUM_GREEN: Rgb = [96.0, 78.0, 54.0];
    const FENCE_RADIUS: f64 = 8.4;
    const CORNER_OFFSET: f64 = 11.2;
    for i in 0..4 {
        mesh.at(0.0, 0.0, MONUMENT_TURN + f64::from(i) * 90.0);
        add_railing_panel(mesh, -FENCE_RADIUS, FENCE_RADIUS, 0.1, FENCE_RADIUS, 1.55, RAILING_GREEN);
        for i in 0..8 {
            let x = ((f64::from(i) - 4.0) * FENCE_RADIUS) / 4.0;
            mesh.lathe(
                x,
                0.05,
                FENCE_RADIUS,
                &[[0.17, 0.0], [0.14, 0.8], [0.17, 0.85], [0.12, 1.65], [0.16, 1.7], [0.16, 1.8], [0.02, 2.0]],
                23.0,
                RAILING_GREEN,
                LatheOptions::segments(7),
            );
        }
        mesh.block(CORNER_OFFSET, 0.05, CORNER_OFFSET, 2.3, 0.35, 2.3, 2.0, [150.0, 104.0, 92.0])
            .block(CORNER_OFFSET, 0.4, CORNER_OFFSET, 1.5, 0.9, 1.5, 23.0, CANDELABRUM_GREEN)
            .round(CORNER_OFFSET, CORNER_OFFSET, 1.1);
        mesh.at(0.0, 0.0, MONUMENT_TURN + f64::from(i) * 90.0);
        add_lamp_candelabrum(
            mesh,
            CORNER_OFFSET,
            CORNER_OFFSET,
            8.1,
            &[[6.9, 1.15, 4.0, 0.785], [4.9, 0.8, 4.0, 0.0]],
            CANDELABRUM_GREEN,
            1.15,
        );
    }
    mesh.at(0.0, 0.0, MONUMENT_TURN).solid(0.0, 0.0, 16.9, 16.9);
}
