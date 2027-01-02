use std::f64::consts::PI;

use shared::geometry::{LatheOptions, MeshBuilder, Rgb, TubeOptions};
use shared::js;

use crate::landmarks::famous_buildings::kit::DARK_GLASS;

/// Аттракционы: колесо обозрения, вышка, карусель, качели, киоски
pub fn build_amusement_park(builder: &mut MeshBuilder) {
    let white = [226.0, 230.0, 234.0];
    let blue = [58.0, 96.0, 176.0];
    let yellow = [238.0, 190.0, 60.0];
    let red = [206.0, 62.0, 54.0];
    let green = [88.0, 176.0, 92.0];
    let full_turn = 6.2832;
    {
        builder.at(-3470.0, 3731.4, 90.0);
        let wheel_radius = 26.0;
        let hub_height = 30.0;
        let segments = 30.0;
        for side in [-1.0, 1.0] {
            let mut rim_points = vec![];
            for i in 0..=segments as usize {
                rim_points.push([
                    js::cos(i as f64 / segments * full_turn) * wheel_radius,
                    hub_height + js::sin(i as f64 / segments * full_turn) * wheel_radius,
                    side,
                    0.16,
                    0.16,
                ]);
            }
            builder.tube(&rim_points, 15.0, white, TubeOptions { segments: Some(4), steps: Some(1), open: true, ..TubeOptions::default() });
        }
        for i in 0..segments as usize {
            let angle = i as f64 / segments * full_turn;
            let cos_a = js::cos(angle);
            let sin_a = js::sin(angle);
            builder.bar(
                [cos_a * wheel_radius, hub_height + sin_a * wheel_radius, -1.0],
                [cos_a * wheel_radius, hub_height + sin_a * wheel_radius, 1.0],
                0.09,
                15.0,
                white,
            );
            if i % 2 != 0 {
                builder.bar(
                    [0.0, hub_height, 0.0],
                    [cos_a * wheel_radius, hub_height + sin_a * wheel_radius, if i % 4 > 1 { 1.0 } else { -1.0 }],
                    0.07,
                    15.0,
                    white,
                );
            }
            let cabin_x = cos_a * (wheel_radius + 0.4);
            let cabin_y = hub_height + sin_a * (wheel_radius + 0.4) - 1.7;
            builder.bar([cos_a * wheel_radius, hub_height + sin_a * wheel_radius, 0.0], [cabin_x, cabin_y + 0.8, 0.0], 0.12, 15.0, white);
            builder.ball(cabin_x, cabin_y, 0.0, [0.95, 1.1, 0.95], 18.0, [70.0, 92.0, 112.0], 6).block(
                cabin_x,
                cabin_y - 1.15,
                0.0,
                1.5,
                0.45,
                1.5,
                15.0,
                white,
            );
            builder.block(
                cos_a * wheel_radius,
                hub_height + sin_a * wheel_radius - 0.15,
                1.2,
                0.3,
                0.3,
                0.12,
                19.0,
                [[255.0, 120.0, 190.0], [255.0, 220.0, 130.0], [130.0, 200.0, 255.0]][i % 3],
            );
        }
        builder.lathe(0.0, 0.0, 0.0, &[[0.0, 0.0], [0.0, 0.0]], 15.0, white, LatheOptions::segments(3));
        for side in [-1.0, 1.0] {
            for end in [1.0, -1.0] {
                builder.tapered_bar([end * 12.0, 0.0, side * 8.0], [0.0, hub_height, side * 1.6], [0.62, 0.42], 15.0, white);
            }
            builder.solid(12.0, side * 8.0, 2.0, 2.0).solid(-12.0, side * 8.0, 2.0, 2.0);
            add_wheel_hub(builder, [0.0, hub_height, side * 1.75], 2.6, white, side);
        }
        builder
            .bar([0.0, hub_height, -2.2], [0.0, hub_height, 2.2], 0.9, 15.0, white)
            .block(0.0, 0.0, 0.0, 16.0, 1.1, 7.0, 2.0, [150.0, 146.0, 140.0])
            .solid(0.0, 0.0, 16.0, 7.0);
    }
    {
        builder.at(-3677.9, 3738.8, -22.0);
        let tower_height = 46.0;
        for end_x in [1.0, -1.0] {
            for end_z in [1.0, -1.0] {
                builder.bar([end_x * 1.1, 0.0, end_z * 1.1], [end_x * 1.1, tower_height, end_z * 1.1], 0.17, 15.0, white);
            }
        }
        for level in 0..15 {
            for face in [1.0, -1.0] {
                let y = level as f64 * 3.05;
                let slant = if level & 1 != 0 { 1.0 } else { -1.0 };
                let color = if level & 2 != 0 { red } else { white };
                builder.bar([-slant * 1.1, y, face * 1.1], [slant * 1.1, y + 3.05, face * 1.1], 0.08, 15.0, color).bar(
                    [face * 1.1, y, -slant * 1.1],
                    [face * 1.1, y + 3.05, slant * 1.1],
                    0.08,
                    15.0,
                    color,
                );
            }
        }
        builder
            .lathe(0.0, tower_height, 0.0, &[[1.9, 0.0], [1.9, 1.4], [0.2, 3.4]], 15.0, red, LatheOptions::segments(8))
            .block(0.0, tower_height + 3.2, 0.0, 0.6, 0.6, 0.6, 19.0, [255.0, 90.0, 80.0])
            .lathe(0.0, 9.0, 0.0, &[[1.7, 0.0], [2.9, 0.2], [2.9, 0.9], [1.7, 1.0]], 15.0, yellow, LatheOptions::segments(12));
        for i in 0..12 {
            let angle = i as f64 / 12.0 * full_turn;
            builder.block(js::cos(angle) * 3.1, 8.6, js::sin(angle) * 3.1, 0.6, 1.7, 0.6, 15.0, blue);
        }
        builder.block(0.0, 0.0, 0.0, 7.0, 0.6, 7.0, 2.0, [150.0, 146.0, 140.0]).solid(0.0, 0.0, 4.0, 4.0);
    }
    {
        builder.at(-3545.4, 3752.4, 0.0);
        builder
            .lathe(0.0, 0.0, 0.0, &[[5.4, 0.0], [5.4, 0.5]], 2.0, [150.0, 146.0, 140.0], LatheOptions::segments(20))
            .lathe(0.0, 0.5, 0.0, &[[1.1, 0.0], [0.8, 9.0]], 15.0, yellow, LatheOptions::segments(10))
            .lathe(0.0, 9.2, 0.0, &[[5.8, 0.0], [6.0, 0.3], [5.8, 1.3], [1.4, 2.9], [0.2, 4.2]], 15.0, red, LatheOptions::segments(20));
        for i in 0..20 {
            let angle = i as f64 / 20.0 * full_turn;
            let cos_a = js::cos(angle);
            let sin_a = js::sin(angle);
            builder.block(cos_a * 5.9, 9.9, sin_a * 5.9, 0.25, 0.25, 0.25, 19.0, [255.0, 220.0, 140.0]);
            if !(i % 2 != 0) {
                builder.bar([cos_a * 5.2, 9.2, sin_a * 5.2], [cos_a * 6.6, 3.4, sin_a * 6.6], 0.035, 23.0, [90.0, 92.0, 96.0]).block(
                    cos_a * 6.6,
                    2.8,
                    sin_a * 6.6,
                    0.55,
                    0.6,
                    0.55,
                    15.0,
                    if i % 4 != 0 { blue } else { green },
                );
            }
        }
        builder.round(0.0, 0.0, 5.4);
    }
    {
        builder.at(-3345.6, 3675.1, 50.0);
        for side in [-3.4, 3.4] {
            for end in [1.0, -1.0] {
                builder.bar([end * 6.0, 0.0, side], [0.0, 17.0, side], 0.34, 15.0, blue);
            }
            builder.solid(6.0, side, 1.0, 1.0).solid(-6.0, side, 1.0, 1.0);
        }
        builder.bar([0.0, 17.0, -3.8], [0.0, 17.0, 3.8], 0.5, 15.0, yellow).bar([0.0, 17.0, 0.0], [9.0, 5.2, 0.0], 0.36, 15.0, white);
        let mut gondola_ring = vec![];
        for i in 0..=16 {
            let angle = i as f64 / 16.0 * full_turn;
            gondola_ring.push([9.0 + js::cos(angle) * 2.6 * 0.8, 5.0 + js::cos(angle) * 2.6 * 0.6, js::sin(angle) * 2.6, 0.35, 0.35]);
        }
        builder.tube(&gondola_ring, 15.0, red, TubeOptions { segments: Some(5), steps: Some(1), open: true, ..TubeOptions::default() });
        for i in 0..4 {
            let angle = i as f64 * PI / 4.0;
            let dx = js::cos(angle) * 2.6;
            let dz = js::sin(angle) * 2.6;
            builder.bar([9.0 - dx * 0.8, 5.0 - dx * 0.6, -dz], [9.0 + dx * 0.8, 5.0 + dx * 0.6, dz], 0.13, 15.0, white);
        }
        builder.lathe(0.0, 0.0, 0.0, &[[7.0, 0.0], [7.0, 0.3]], 2.0, [150.0, 146.0, 140.0], LatheOptions::segments(16));
    }
    for (index, [x, y, yaw]) in [
        [-3352.0, 3703.0, 20.0],
        [-3365.0, 3707.0, 20.0],
        [-3402.0, 3752.0, 45.0],
        [-3428.0, 3716.0, -50.0],
        [-3456.0, 3757.0, 10.0],
        [-3372.0, 3727.0, -35.0],
        [-3416.0, 3700.0, 40.0],
        [-3440.0, 3705.0, 0.0],
    ]
    .into_iter()
    .enumerate()
    {
        builder.at(x, y, yaw);
        let color = [red, blue, yellow, green][index % 4];
        builder
            .block(0.0, 0.0, 0.0, 3.4, 2.5, 2.6, 15.0, [228.0, 224.0, 214.0])
            .block(0.0, 1.1, 1.32, 2.8, 1.1, 0.06, 18.0, DARK_GLASS)
            .block(0.0, 1.0, 1.5, 3.0, 0.1, 0.5, 15.0, color)
            .lathe(
                0.0,
                2.5,
                0.0,
                &[[2.7, 0.0], [2.7, 0.35], [0.05, 1.9]],
                15.0,
                color,
                LatheOptions { start_angle: PI / 4.0, flat: true, ..LatheOptions::segments(4) },
            )
            .block(0.0, 2.2, 1.4, 2.6, 0.18, 0.05, 19.0, [255.0, 220.0, 150.0])
            .solid(0.0, 0.0, 3.4, 2.6);
    }
}

fn add_wheel_hub(builder: &mut MeshBuilder, [x, y, z]: [f64; 3], radius: f64, color: Rgb, facing: f64) {
    let mut points = vec![];
    for i in 0..16 {
        let angle = facing * i as f64 / 16.0 * 6.2832;
        points.push([x + js::cos(angle) * radius, y + js::sin(angle) * radius]);
    }
    let vertices =
        points.iter().map(|&[px, py]| builder.add_vertex([px, py, z], [0.0, 0.0, facing], 15.0, color, [px, py])).collect::<Vec<_>>();
    for i in 1..15 {
        builder.add_indices(&[vertices[0], vertices[i], vertices[i + 1]]);
    }
}
