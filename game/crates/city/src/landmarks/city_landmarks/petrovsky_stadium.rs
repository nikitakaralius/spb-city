use std::f64::consts::PI;

use crate::landmarks::city_landmarks::football_pitch::add_football_pitch;
use shared::geometry::{LatheOptions, MeshBuilder};
use shared::js::{atan2, cos, sin};

/// Стадион «Петровский»
pub fn add_petrovsky_stadium(mesh: &mut MeshBuilder) {
    add_football_pitch(mesh, [-1647.7, 1435.8, 54.4], [110.0, 72.0]);
    let stadium_concrete = [186.0, 182.0, 174.0];
    let oval_style = LatheOptions { scale_z: 0.64, hard: true, ..LatheOptions::segments(72) };
    let mut stand_steps = vec![];
    let mut inner_radius = 0.0;
    for i in 0..=13 {
        let radius = 108.0 - f64::from(i) * 2.35;
        let height = 13.0 - f64::from(i) * 0.82;
        stand_steps.push([radius, height]);
        inner_radius = radius;
        if i < 13 {
            stand_steps.push([radius - 2.35, height]);
        }
    }
    stand_steps.push([inner_radius, 0.0]);
    mesh.lathe(
        0.0,
        0.0,
        0.0,
        &[[110.0, 0.0], [111.5, 13.4], [109.0, 14.4], [108.0, 14.4], [108.0, 13.0]],
        2.0,
        stadium_concrete,
        oval_style,
    );
    for (i, step) in stand_steps.windows(2).enumerate() {
        mesh.lathe(
            0.0,
            0.0,
            0.0,
            step,
            15.0,
            if i % 2 != 0 {
                [178.0, 176.0, 170.0]
            } else {
                [[64.0, 112.0, 176.0], [64.0, 112.0, 176.0], [86.0, 142.0, 196.0]][(i / 2) % 3]
            },
            oval_style,
        );
    }
    for i in (0..48).map(f64::from) {
        let angle = (i / 48.0) * PI * 2.0;
        mesh.bar(
            [cos(angle) * 111.2, 0.0, sin(angle) * 111.2 * 0.64],
            [cos(angle) * 112.8, 13.6, sin(angle) * 112.8 * 0.64],
            0.5,
            2.0,
            stadium_concrete,
        );
    }
    for i in (0..40).map(f64::from) {
        let angle = (i / 40.0) * PI * 2.0;
        mesh.lathe(
            0.0,
            0.0,
            0.0,
            &[[110.9, 4.6], [111.4, 10.6]],
            15.0,
            [58.0, 66.0, 74.0],
            LatheOptions { scale_z: 0.64, start_angle: angle + 0.02, arc: Some(0.115), ..LatheOptions::segments(2) },
        );
    }
    for side_x in [1.0, -1.0] {
        for side_z in [1.0, -1.0] {
            let mast_x = side_x * 98.0;
            let mast_z = side_z * 60.0;
            mesh.tapered_bar([mast_x, 0.0, mast_z], [mast_x, 47.0, mast_z], [1.1, 0.6], 17.0, [150.0, 154.0, 158.0]);
            let heading = atan2(-mast_z, -mast_x);
            for column in (-3..=3).map(f64::from) {
                for row in (0..4).map(f64::from) {
                    let lamp_x = mast_x - sin(heading) * column * 1.5 + cos(heading) * 0.5;
                    let lamp_z = mast_z + cos(heading) * column * 1.5 + sin(heading) * 0.5;
                    mesh.ball(lamp_x, 45.0 + row * 1.5, lamp_z, [0.55, 0.55, 0.55], 19.0, [255.0, 246.0, 224.0], 6);
                }
            }
            for bar_y in [45.0, 46.5, 48.0, 49.5] {
                mesh.bar(
                    [mast_x - sin(heading) * 5.0, bar_y, mast_z + cos(heading) * 5.0],
                    [mast_x + sin(heading) * 5.0, bar_y, mast_z - cos(heading) * 5.0],
                    0.12,
                    17.0,
                    [120.0, 124.0, 128.0],
                );
            }
            for offset in [-4.8, 0.0, 4.8] {
                mesh.bar(
                    [mast_x - sin(heading) * offset, if offset != 0.0 { 44.4 } else { 46.5 }, mast_z + cos(heading) * offset],
                    [mast_x - sin(heading) * offset, 50.2, mast_z + cos(heading) * offset],
                    0.2,
                    17.0,
                    [120.0, 124.0, 128.0],
                );
            }
            mesh.bar(
                [mast_x - sin(heading) * 5.0, 44.4, mast_z + cos(heading) * 5.0],
                [mast_x + sin(heading) * 5.0, 44.4, mast_z - cos(heading) * 5.0],
                0.25,
                17.0,
                [120.0, 124.0, 128.0],
            )
            .bar(
                [mast_x - sin(heading) * 5.0, 50.2, mast_z + cos(heading) * 5.0],
                [mast_x + sin(heading) * 5.0, 50.2, mast_z - cos(heading) * 5.0],
                0.25,
                17.0,
                [120.0, 124.0, 128.0],
            );
            mesh.round(mast_x, mast_z, 1.4);
        }
    }
    let mut previous: Option<[f64; 2]> = None;
    for i in (0..=40).map(f64::from) {
        let angle = (i / 40.0) * PI * 2.0;
        let spot = mesh.to_scene(cos(angle) * 111.0, sin(angle) * 71.0);
        if let Some(previous) = previous {
            mesh.solids.push([previous[0], -previous[1], spot[0], -spot[1]]);
        }
        previous = Some(spot);
    }
}
