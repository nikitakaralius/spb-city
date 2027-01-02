use std::f64::consts::PI;

use crate::landmarks::facade_kit::add_pediment;
use shared::geometry::{LatheOptions, Medallion, MeshBuilder, Polygon, Rgb, WallSlab, add_flat_polygon, add_medallion, add_wall_slab};
use shared::js;

use super::kit::{DARK_GLASS, add_round_panel};

fn pointed_arch_outline(y: f64, width: f64, height: f64, rise: f64) -> Vec<[f64; 2]> {
    const SEGMENTS: u32 = 5;
    let rim = |side: f64, i: u32| {
        let t = f64::from(i) / f64::from(SEGMENTS);
        [side * width / 2.0 * (1.0 - js::pow(t, 1.7)), y + height - rise + rise * js::sin(t * 1.5708)]
    };
    let mut outline = vec![[-width / 2.0, y], [width / 2.0, y], [width / 2.0, y + height - rise]];
    outline.extend((1..=SEGMENTS).map(|i| rim(1.0, i)));
    outline.extend((0..SEGMENTS).rev().map(|i| rim(-1.0, i)));
    outline
}

/// Чесменская церковь: розовые башни с белыми полосами
pub fn add_chesme_church(mesh: &mut MeshBuilder) {
    let pink = [222.0, 156.0, 144.0];
    let white = [238.0, 232.0, 222.0];
    let church_x = 841.8;
    let church_y = -9147.8;
    let heading = 221.0;
    let tower_radius = 5.6;
    let tower_offset = 6.0;
    let polar = |angle: f64, radius: f64| [js::cos(angle) * radius, js::sin(angle) * radius];
    let add_pilaster = |mesh: &mut MeshBuilder,
                        angle: f64,
                        width: f64,
                        y0: f64,
                        y1: f64,
                        radius: f64,
                        color: Rgb,
                        peak_height: f64,
                        is_double_sided: bool| {
        let facing = polar(angle, 1.0);
        let half_angle = width / radius;
        let corners = [[angle + half_angle, y0], [angle - half_angle, y0], [angle - half_angle, y1], [angle + half_angle, y1]]
            .map(|[angle, y]| [polar(angle, radius)[0], polar(angle, radius)[1], y]);
        let add_vertex = |mesh: &mut MeshBuilder, point: [f64; 3], sign: f64| {
            mesh.add_vertex(
                [point[0], point[2], point[1] + 0.0],
                [facing[0] * sign, 0.0, facing[1] * sign],
                15.0,
                color,
                [point[0] + point[1], point[2]],
            )
        };
        let front = corners.map(|corner| add_vertex(mesh, corner, 1.0));
        mesh.add_quad([front[0], front[1], front[2], front[3]]);
        let apex = [polar(angle, radius)[0], polar(angle, radius)[1], y1 + peak_height];
        if peak_height != 0.0 {
            let peak = add_vertex(mesh, apex, 1.0);
            mesh.add_indices(&[front[3], front[2], peak]);
        }
        if is_double_sided {
            let back = corners.map(|corner| add_vertex(mesh, corner, -1.0));
            mesh.add_quad([back[1], back[0], back[3], back[2]]);
            if peak_height != 0.0 {
                let peak = add_vertex(mesh, apex, -1.0);
                mesh.add_indices(&[back[2], back[3], peak]);
            }
        }
    };
    let add_pinnacle = |mesh: &mut MeshBuilder, [x, y, z]: [f64; 3], scale: f64| {
        mesh.block(x, y, z, 0.85 * scale, 1.9 * scale, 0.85 * scale, 15.0, pink);
        for side in [1.0, -1.0] {
            for side2 in [1.0, -1.0] {
                mesh.block(x + side * 0.4 * scale, y, z + side2 * 0.4 * scale, 0.16 * scale, 2.0 * scale, 0.16 * scale, 15.0, white);
            }
        }
        mesh.block(x, y + 1.9 * scale, z, 1.1 * scale, 0.2 * scale, 1.1 * scale, 15.0, white).lathe(
            x,
            y + 2.1 * scale,
            z,
            &[[0.5 * scale, 0.0], [0.02, 2.6 * scale]],
            15.0,
            white,
            LatheOptions::segments(6),
        );
    };
    let add_turret_dome = |mesh: &mut MeshBuilder, [x, y, z]: [f64; 3], radius: f64, height: f64, window_count: f64| {
        mesh.lathe(x, y, z, &[[radius, 0.0], [radius, height]], 15.0, pink, LatheOptions::segments(12));
        mesh.lathe(
            x,
            y + height,
            z,
            &[
                [radius * 1.1, 0.0],
                [radius * 1.22, 0.25],
                [radius * 1.22, 0.5],
                [radius * 0.95, 0.55],
                [radius * 0.8, radius * 0.75],
                [radius * 0.42, radius * 1.25],
                [radius * 0.18, radius * 1.6],
                [0.16, radius * 2.1],
                [0.2, radius * 2.5],
                [0.05, radius * 2.9],
            ],
            15.0,
            white,
            LatheOptions::segments(14),
        )
        .cross(x, y + height + radius * 2.9, z, radius * 0.5);
        mesh.lathe(x, y, z, &[[radius * 1.18, 0.0], [radius * 1.18, 0.35], [radius, 0.5]], 15.0, white, LatheOptions::segments(14));
        for i in 0..window_count as usize {
            let angle = i as f64 / window_count * 6.2832 + 0.39;
            let between = angle + PI / window_count;
            mesh.lathe(
                x,
                y + height * 0.22,
                z,
                &[[radius + 0.05, 0.0], [radius + 0.05, height * 0.55]],
                18.0,
                DARK_GLASS,
                LatheOptions { start_angle: angle - 0.24, arc: Some(0.48), ..LatheOptions::segments(2) },
            );
            let [dx, dz] = polar(between, radius * 1.04);
            mesh.bar([x + dx, y, z + dz], [x + dx, y + height + 0.5, z + dz], 0.12, 15.0, white).lathe(
                x + dx,
                y + height + 0.5,
                z + dz,
                &[[0.16, 0.0], [0.02, radius * 0.95]],
                15.0,
                white,
                LatheOptions::segments(5),
            );
        }
    };
    mesh.at(church_x, church_y, heading);
    mesh.block(0.0, 0.0, 0.0, 11.6, 14.0, 11.6, 15.0, pink).lathe(
        0.0,
        14.0,
        0.0,
        &[[6.6, 0.0], [5.4, 1.4], [2.4, 2.6]],
        3.0,
        [168.0, 174.0, 176.0],
        LatheOptions::segments(20),
    );
    mesh.solid(0.0, 0.0, 13.0, 13.0);
    for side in 0..4 {
        mesh.at(church_x, church_y, heading + side as f64 * 90.0);
        let point = mesh.to_scene(0.0, tower_offset);
        mesh.at(point[0], -point[1], heading + side as f64 * 90.0);
        let front_angle = PI / 2.0;
        let wall_top = if side != 0 { 12.8 } else { 13.6 };
        mesh.lathe(
            0.0,
            0.0,
            0.0,
            &[[tower_radius + 0.2, 0.0], [tower_radius + 0.2, 0.9], [tower_radius, 1.0]],
            15.0,
            [204.0, 128.0, 116.0],
            LatheOptions::segments(28),
        )
        .lathe(0.0, 1.0, 0.0, &[[tower_radius, 0.0], [tower_radius, wall_top - 1.0]], 15.0, pink, LatheOptions::segments(28))
        .lathe(
            0.0,
            0.95,
            0.0,
            &[[tower_radius + 0.02, 0.0], [tower_radius + 0.2, 0.05], [tower_radius + 0.2, 0.3], [tower_radius + 0.02, 0.35]],
            15.0,
            white,
            LatheOptions::segments(28),
        )
        .lathe(
            0.0,
            wall_top - 0.5,
            0.0,
            &[[tower_radius + 0.02, 0.0], [tower_radius + 0.35, 0.3], [tower_radius + 0.35, 0.6], [tower_radius - 0.3, 0.65]],
            15.0,
            white,
            LatheOptions::segments(28),
        )
        .lathe(
            0.0,
            wall_top,
            0.0,
            &[[tower_radius - 0.2, 0.0], [tower_radius * 0.75, 1.0], [1.6, 1.8]],
            3.0,
            [168.0, 174.0, 176.0],
            LatheOptions::segments(16),
        );
        for y in [8.7, 10.8] {
            mesh.lathe(
                0.0,
                y,
                0.0,
                &[[tower_radius + 0.02, 0.0], [tower_radius + 0.12, 0.05], [tower_radius + 0.12, 0.22], [tower_radius + 0.02, 0.26]],
                15.0,
                white,
                LatheOptions::segments(28),
            );
        }
        let pilaster_count = 23.0;
        let pilaster_step = 0.15;
        for i in 0..pilaster_count as usize {
            let angle = front_angle + (i as f64 - 11.0) * pilaster_step;
            let from_front = (i as f64 - 11.0).abs();
            let bottom_y = if side != 0 {
                if from_front < 2.0 { 8.8 } else { 1.3 }
            } else {
                if from_front < 3.0 { 11.6 } else { if from_front < 4.0 { 7.4 } else { 1.3 } }
            };
            add_pilaster(mesh, angle, 0.085, bottom_y, wall_top - 0.4, tower_radius + 0.1, white, 0.0, false);
            add_pilaster(mesh, angle, 0.24, wall_top - 0.2, wall_top + 0.75, tower_radius + 0.3, white, 0.55, true);
            if (i as f64) < pilaster_count - 1.0 {
                add_pilaster(
                    mesh,
                    angle + pilaster_step / 2.0,
                    0.17,
                    wall_top + 0.1,
                    wall_top + 0.55,
                    tower_radius + 0.22,
                    white,
                    0.3,
                    true,
                );
                for y in [9.7, wall_top - 1.5] {
                    if side != 0 || from_front > 3.0 && (i as f64 - 10.0).abs() > 3.0 || y > 11.7 {
                        add_pilaster(mesh, angle + pilaster_step / 2.0, 0.38, y, y + 0.12, tower_radius + 0.13, white, 0.55, false);
                    }
                }
            }
        }
        if side != 0 {
            add_flat_polygon(mesh, Polygon::new(&pointed_arch_outline(1.5, 2.5, 6.9, 1.9), tower_radius + 0.12, white));
            add_flat_polygon(
                mesh,
                Polygon::new(&pointed_arch_outline(1.9, 1.7, 6.0, 1.5), tower_radius + 0.16, DARK_GLASS).of(18.0).tiled([4.0, 12.0]),
            );
        } else {
            for step in 0..3 {
                mesh.block(
                    0.0,
                    0.0,
                    tower_radius + 0.8,
                    6.4 - step as f64 * 0.8,
                    0.16 + step as f64 * 0.16,
                    3.4 - step as f64 * 0.7,
                    2.0,
                    [150.0, 140.0, 134.0],
                );
            }
            add_wall_slab(mesh, WallSlab::new(0.0, 0.4, 4.3, 5.0, tower_radius - 1.0, tower_radius + 0.7, pink));
            for side in [1.0, -1.0] {
                add_wall_slab(mesh, WallSlab::new(side * 1.95, 0.4, 0.42, 5.0, tower_radius - 0.6, tower_radius + 0.9, white));
                for i in 0..7 {
                    add_wall_slab(
                        mesh,
                        WallSlab::new(side * 1.95, 0.9 + i as f64 * 0.65, 0.62, 0.2, tower_radius - 0.6, tower_radius + 0.98, white),
                    );
                }
                mesh.lathe(
                    side * 1.95,
                    5.4,
                    tower_radius + 0.4,
                    &[[0.4, 0.0], [0.42, 0.2], [0.28, 0.3], [0.3, 1.4], [0.16, 1.6], [0.02, 2.4]],
                    15.0,
                    white,
                    LatheOptions::segments(7),
                );
            }
            add_wall_slab(mesh, WallSlab::new(0.0, 5.3, 4.5, 0.3, tower_radius - 0.8, tower_radius + 1.0, white));
            add_flat_polygon(mesh, Polygon::new(&[[-2.1, 5.6], [2.1, 5.6], [0.0, 7.0]], tower_radius + 0.8, pink));
            add_pediment(mesh, 0.0, 5.6, 4.5, 1.5, tower_radius - 0.8, tower_radius + 0.74, white, false);
            for [x, y, radius] in [[0.0, 6.05, 0.42], [-0.75, 5.9, 0.26], [0.75, 5.9, 0.26]] {
                add_medallion(mesh, [x, y, tower_radius + 0.8], [radius, radius * 0.9], Medallion::Oval(white), 0.14, 8);
            }
            add_flat_polygon(mesh, Polygon::new(&pointed_arch_outline(0.5, 3.0, 4.6, 1.7), tower_radius + 0.74, white));
            add_flat_polygon(mesh, Polygon::new(&pointed_arch_outline(0.5, 2.3, 4.1, 1.5), tower_radius + 0.78, [112.0, 66.0, 38.0]));
            add_wall_slab(mesh, WallSlab::new(0.0, 0.5, 0.08, 3.3, tower_radius + 0.7, tower_radius + 0.83, [70.0, 40.0, 26.0]));
            add_round_panel(mesh, [0.0, 9.5, tower_radius + 0.16], 1.95, white);
            for i in 0..20 {
                let angle = i as f64 / 20.0 * 6.2832;
                add_medallion(
                    mesh,
                    [js::cos(angle) * 1.98, 9.5 + js::sin(angle) * 1.98, tower_radius + 0.12],
                    [0.17, 0.17],
                    Medallion::Oval(white),
                    0.1,
                    5,
                );
            }
            add_round_panel(mesh, [0.0, 9.5, tower_radius + 0.2], 1.5, pink);
            add_round_panel(mesh, [0.0, 9.5, tower_radius + 0.24], 1.32, white);
            add_flat_polygon(
                mesh,
                Polygon::new(
                    &(0..14)
                        .map(|i| [js::cos(i as f64 / 14.0 * 6.2832) * 1.15, 9.5 + js::sin(i as f64 / 14.0 * 6.2832) * 1.15])
                        .collect::<Vec<_>>(),
                    tower_radius + 0.28,
                    DARK_GLASS,
                )
                .of(18.0)
                .tiled([4.0, 4.0]),
            );
        }
        add_turret_dome(mesh, [0.0, wall_top + 0.6, 1.2], if side != 0 { 1.5 } else { 1.7 }, 3.4, 6.0);
        mesh.round(0.0, 0.0, 5.7);
    }
    for side in 0..4 {
        mesh.at(church_x, church_y, heading + side as f64 * 90.0);
        add_pinnacle(mesh, [5.4, 13.0, 5.4], 1.25);
        for side2 in [1.0, -1.0] {
            let x = side2 * 4.3;
            let z = tower_offset + 3.4;
            if side != 0 {
                add_pinnacle(mesh, [x, 12.6, z], 0.8);
            }
        }
    }
    mesh.at(church_x, church_y, heading);
    add_turret_dome(mesh, [0.0, 15.8, 0.0], 2.2, 5.0, 8.0);
}
