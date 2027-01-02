use crate::landmarks::facade_kit::{FacadeBelt, FacadeSpec, WindowStyle, add_pediment, add_window, build_facade};
use shared::geometry::{LatheOptions, Medallion, MeshBuilder, Rgb, SlabFaces, WallSlab, add_medallion, add_wall_slab};
use shared::js::{cos, sin};
use std::f64::consts::PI;

/// Дом с угловой башней, зелёным куполом и шпилем.
pub fn add_corner_tower_building(mesh: &mut MeshBuilder) {
    const STONE_GREY: Rgb = [186.0, 182.0, 166.0];
    const TERRACOTTA: Rgb = [142.0, 82.0, 62.0];
    const COPPER_GREEN: Rgb = [120.0, 176.0, 158.0];
    let facade_style = FacadeSpec {
        wall_height: 25.0,
        depth: 0.4,
        wall_color: STONE_GREY,
        trim: STONE_GREY,
        bay_width: 4.5,
        start_margin: 1.1,
        end_margin: 1.1,
        floor_rows: &[],
        roof: Some([84.0, 88.0, 90.0]),
        back: 4.0,
        belts: &[FacadeBelt::new(4.7, 0.35, 0.25), FacadeBelt::new(19.9, 0.3, 0.35), FacadeBelt::new(24.1, 0.9, 0.9)],
        ..FacadeSpec::default()
    };
    let add_wing = |mesh: &mut MeshBuilder, start: [f64; 2], end: [f64; 2]| {
        let facade = build_facade(mesh, &[start, end], &facade_style);
        for &offset in &facade.bays {
            facade.go(mesh, offset);
            add_window(
                mesh,
                0.0,
                0.7,
                3.3,
                3.7,
                0.4,
                WindowStyle { frame_color: STONE_GREY, frame_width: 0.12, panes: [4.0, 2.0], ..WindowStyle::default() },
            );
            for y in [5.3, 9.5] {
                add_window(
                    mesh,
                    0.0,
                    y,
                    3.2,
                    3.2,
                    0.4,
                    WindowStyle { frame_color: STONE_GREY, frame_width: 0.12, panes: [4.0, 3.0], ..WindowStyle::default() },
                );
                add_wall_slab(mesh, WallSlab::new(0.0, y + 3.35, 3.3, 0.55, 0.4, 0.5, TERRACOTTA).showing(SlabFaces::FRONT_ONLY));
            }
            add_window(
                mesh,
                0.0,
                13.6,
                3.2,
                3.9,
                0.4,
                WindowStyle { arch_rise: 1.6, frame_color: STONE_GREY, frame_width: 0.14, panes: [4.0, 4.0], ..WindowStyle::default() },
            );
            for side in [1.0, -1.0] {
                add_window(
                    mesh,
                    side * 0.85,
                    20.5,
                    1.15,
                    2.7,
                    0.4,
                    WindowStyle {
                        arch_rise: 0.57,
                        frame_color: STONE_GREY,
                        frame_width: 0.12,
                        panes: [2.0, 3.0],
                        ..WindowStyle::default()
                    },
                );
            }
            add_pediment(mesh, 0.0, 25.0, 3.0, 1.1, -0.6, 0.9, STONE_GREY, true);
            add_wall_slab(mesh, WallSlab::new(2.25, 4.9, 0.55, 15.2, 0.4, 0.72, STONE_GREY));
            add_medallion(mesh, [2.25, 18.9, 0.72], [0.5, 1.3], Medallion::Oval(STONE_GREY), 0.2, 8);
        }
        facade.go(mesh, facade.total_length() / 2.0);
        add_wall_slab(mesh, WallSlab::new(0.0, 25.0, 9.5, 1.5, -0.4, 1.1, TERRACOTTA).showing(SlabFaces::SIDES | SlabFaces::TOP));
    };
    add_wing(mesh, [-92.8, -668.0], [-62.4, -655.4]);
    add_wing(mesh, [-60.4, -645.4], [-90.2, -605.4]);
    mesh.at(-62.6, -650.6, 0.0).lathe(
        0.0,
        0.0,
        0.0,
        &[[4.9, 0.0], [4.9, 24.1], [5.6, 24.4], [5.6, 25.0]],
        15.0,
        STONE_GREY,
        LatheOptions::segments(8),
    );
    for i in 0..8 {
        mesh.at(-62.6, -650.6, f64::from(i) * 45.0 + 22.5);
        const FACE_Z: f64 = 4.55;
        for y in [5.3, 9.5, 14.2, 19.8] {
            add_window(
                mesh,
                0.0,
                y,
                2.6,
                3.1,
                FACE_Z,
                WindowStyle { frame_color: STONE_GREY, frame_width: 0.14, panes: [3.0, 3.0], ..WindowStyle::default() },
            );
        }
        for y in [8.7, 12.9] {
            add_wall_slab(mesh, WallSlab::new(0.0, y, 2.8, 0.5, FACE_Z, FACE_Z + 0.15, TERRACOTTA).showing(SlabFaces::FRONT_ONLY));
        }
        add_wall_slab(mesh, WallSlab::new(0.0, 18.4, 3.0, 0.3, FACE_Z, FACE_Z + 1.2, STONE_GREY));
        add_window(mesh, 0.0, 0.6, 2.4, 3.7, FACE_Z, WindowStyle { frame_color: STONE_GREY, panes: [2.0, 3.0], ..WindowStyle::default() });
    }
    mesh.at(-62.6, -650.6, 0.0)
        .lathe(0.0, 25.0, 0.0, &[[4.6, 0.0], [4.6, 2.2], [4.9, 2.4], [4.2, 2.9]], 17.0, COPPER_GREEN, LatheOptions::segments(8))
        .lathe(
            0.0,
            27.9,
            0.0,
            &[[3.9, 0.0], [4.1, 1.2], [4.05, 3.2], [3.5, 5.2], [2.4, 6.9], [1.5, 7.8], [1.25, 8.4]],
            18.0,
            [96.0, 120.0, 118.0],
            LatheOptions::segments(12),
        );
    let rib_profile = [[3.95, 0.0], [4.15, 1.2], [4.1, 3.2], [3.55, 5.2], [2.45, 6.9], [1.55, 7.8]];
    for i in 0..8 {
        let angle = (f64::from(i) * PI) / 4.0 + 0.39;
        let cos_a = cos(angle);
        let sin_a = sin(angle);
        for j in 0..5 {
            mesh.bar(
                [cos_a * rib_profile[j][0], 27.9 + rib_profile[j][1], sin_a * rib_profile[j][0]],
                [cos_a * rib_profile[j + 1][0], 27.9 + rib_profile[j + 1][1], sin_a * rib_profile[j + 1][0]],
                0.55,
                17.0,
                COPPER_GREEN,
            );
        }
    }
    mesh.lathe(0.0, 30.6, 0.0, &[[4.12, 0.0], [4.22, 0.3], [4.1, 0.6]], 17.0, COPPER_GREEN, LatheOptions::segments(12)).lathe(
        0.0,
        35.6,
        0.0,
        &[
            [1.9, 0.0],
            [2.1, 0.4],
            [1.1, 1.0],
            [0.9, 3.2],
            [1.7, 3.7],
            [1.7, 4.0],
            [0.6, 4.4],
            [0.5, 7.0],
            [0.75, 7.3],
            [0.35, 7.7],
            [0.12, 13.0],
        ],
        17.0,
        COPPER_GREEN,
        LatheOptions::segments(9),
    );
    for side in [1.0, -1.0] {
        mesh.bar([0.0, 48.2, 0.0], [side * 1.0, 48.9, 0.0], 0.1, 17.0, COPPER_GREEN);
    }
}
