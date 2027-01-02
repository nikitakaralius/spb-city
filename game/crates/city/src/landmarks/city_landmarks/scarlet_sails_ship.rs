use std::f64::consts::PI;

use crate::landmarks::city_landmarks::kit::add_man;
use shared::geometry::{HullOptions, MeshBuilder};
use shared::js::{max, pow, sin};

/// Сетка корабля с алыми парусами: корпус, мачты, паруса, команда
pub fn add_scarlet_sails_ship(mesh: &mut MeshBuilder) {
    let hull_color = [52.0, 36.0, 28.0];
    let gold_color = [196.0, 150.0, 72.0];
    let wood_color = [126.0, 88.0, 54.0];
    let iron_color = [30.0, 28.0, 28.0];
    let sail_scarlet = [206.0, 14.0, 24.0];
    let lamp_glow = [255.0, 206.0, 140.0];
    let half_beam_at = |x: f64| {
        4.1 * pow(max(0.0, 1.0 - pow((x + 1.0).abs() / (if x > -1.0 { 17.6 } else { 19.0 }), if x > -1.0 { 2.6 } else { 4.5 })), 0.6)
    };
    let deck_height_at = |x: f64| 1.5 + pow((x + 1.0) / 17.0, 2.0) * 1.5;
    let mut hull_sections = vec![];
    for i in (0..=22).map(f64::from) {
        let x = -16.0 + (i * 32.0) / 22.0;
        let beam = max(0.14, half_beam_at(x));
        hull_sections.push([x, beam * 0.93, beam, deck_height_at(x) + 0.9]);
    }
    mesh.hull(&hull_sections, -2.1, hull_color, HullOptions { below_waterline: [70.0, 34.0, 26.0], deck: wood_color });
    for side in [1.0, -1.0] {
        for i in 0..22 {
            let section = hull_sections[i as usize];
            let next_section = hull_sections[(i + 1) as usize];
            mesh.bar(
                [section[0], section[3] - 1.05, side * (section[2] + 0.02)],
                [next_section[0], next_section[3] - 1.05, side * (next_section[2] + 0.02)],
                0.17,
                15.0,
                gold_color,
            )
            .bar(
                [section[0], section[3], side * section[2]],
                [next_section[0], next_section[3], side * next_section[2]],
                0.1,
                15.0,
                gold_color,
            );
        }
        for i in (0..8).map(f64::from) {
            let x = -10.5 + i * 2.7;
            mesh.block(x, deck_height_at(x) - 0.75, side * (half_beam_at(x) + 0.02), 0.7, 0.62, 0.12, 18.0, iron_color);
        }
    }
    mesh.block(-15.9, 0.5, 0.0, 0.3, 2.8, 4.6, 15.0, hull_color);
    for i in (0..5).map(f64::from) {
        mesh.block(-16.08, 1.6, -1.7 + i * 0.85, 0.08, 0.8, 0.6, 19.0, lamp_glow);
    }
    mesh.block(-16.1, 2.75, 0.0, 0.1, 0.22, 4.4, 11.0, [255.0, 190.0, 70.0]);
    mesh.block(-10.0, deck_height_at(-10.0) + 0.9, 0.0, 5.0, 1.5, 4.0, 15.0, wood_color)
        .block(-10.0, deck_height_at(-10.0) + 2.4, 0.0, 5.4, 0.16, 4.4, 15.0, gold_color)
        .block(1.0, deck_height_at(1.0) + 0.9, 0.0, 3.0, 0.8, 2.2, 15.0, wood_color);
    mesh.tapered_bar([14.0, 3.2, 0.0], [24.0, 7.2, 0.0], [0.26, 0.12], 15.0, wood_color);
    let bowsprit_tip = [23.6, 7.1];
    let add_square_sail =
        |mesh: &mut MeshBuilder, mast_x: f64, low_y: f64, high_y: f64, half_width_low: f64, half_width_high: f64, billow: f64| {
            for layer in [0.0, 1.0] {
                let mut verts = vec![];
                for row in (0..=5).map(f64::from) {
                    for col in (0..=7).map(f64::from) {
                        let u = (col / 7.0) * 2.0 - 1.0;
                        let v = row / 5.0;
                        let half_width = half_width_low + (half_width_high - half_width_low) * v;
                        let bulge = (1.0 - u * u) * sin(PI * (0.12 + 0.8 * v));
                        let sag = (1.0 - v) * (1.0 - u * u) * -0.5 + (1.0 - v) * 0.5;
                        verts.push(mesh.add_vertex(
                            [mast_x + billow * bulge + layer * 0.03, low_y + (high_y - low_y) * v + sag * 0.7, u * half_width],
                            [1.0, -0.25 * (0.5 - v) * 2.0, ((u * billow * 1.1) / half_width) * 2.0],
                            26.0,
                            sail_scarlet,
                            [u * half_width, v],
                        ));
                    }
                }
                for row in 0..5 {
                    for col in 0..7 {
                        let base = row * 8 + col;
                        mesh.add_quad([verts[base], verts[base + 1], verts[base + 9], verts[base + 8]]);
                    }
                }
            }
        };
    let add_jib = |mesh: &mut MeshBuilder, head: [f64; 2], tack: [f64; 2], clew: [f64; 2]| {
        let mut previous: Option<[u32; 3]> = None;
        for i in (0..=8).map(f64::from) {
            let t = i / 8.0;
            let belly = sin(PI * t) * 0.7;
            let left_point = [head[0] + (tack[0] - head[0]) * t, head[1] + (tack[1] - head[1]) * t];
            let right_point = [clew[0] + (tack[0] - clew[0]) * t, clew[1] + (tack[1] - clew[1]) * t];
            let strip = [
                mesh.add_vertex([left_point[0], left_point[1], 0.0], [0.2, 0.0, 1.0], 26.0, sail_scarlet, [0.0, t]),
                mesh.add_vertex(
                    [(left_point[0] + right_point[0]) / 2.0, (left_point[1] + right_point[1]) / 2.0, belly],
                    [0.2, 0.0, 1.0],
                    26.0,
                    sail_scarlet,
                    [2.0, t],
                ),
                mesh.add_vertex([right_point[0], right_point[1], 0.0], [0.2, 0.0, 1.0], 26.0, sail_scarlet, [4.0, t]),
            ];
            if let Some(previous) = previous {
                mesh.add_quad([previous[0], previous[1], strip[1], strip[0]]);
                mesh.add_quad([previous[1], previous[2], strip[2], strip[1]]);
            }
            previous = Some(strip);
        }
    };
    let add_rope = |mesh: &mut MeshBuilder, from: [f64; 3], to: [f64; 3]| {
        mesh.bar(from, to, 0.045, 23.0, iron_color);
    };
    for [mast_x, mast_height] in [[6.4, 28.0], [-4.4, 30.0]] {
        let deck_y = deck_height_at(mast_x);
        mesh.tapered_bar([mast_x, deck_y, 0.0], [mast_x, deck_y + 15.0, 0.0], [0.34, 0.26], 15.0, wood_color)
            .tapered_bar([mast_x, deck_y + 14.0, 0.0], [mast_x, deck_y + mast_height, 0.0], [0.2, 0.07], 15.0, wood_color)
            .block(mast_x, deck_y + 12.6, 0.0, 1.7, 0.2, 2.2, 15.0, wood_color);
        let sail_scale = if mast_height > 29.0 { 1.05 } else { 1.0 };
        for [low_offset, high_offset, half_width_low, half_width_high, billow] in
            [[5.2, 11.4, 6.9, 7.2, 1.9], [12.2, 17.6, 6.6, 5.9, 1.7], [18.2, 22.4, 5.4, 4.6, 1.25], [22.9, 26.0, 4.1, 3.2, 0.8]]
        {
            add_square_sail(
                mesh,
                mast_x + 0.5,
                deck_y + low_offset * sail_scale,
                deck_y + high_offset * sail_scale,
                half_width_low,
                half_width_high,
                billow,
            );
            mesh.tapered_bar(
                [mast_x + 0.45, deck_y + high_offset * sail_scale + 0.12, -half_width_high - 0.7],
                [mast_x + 0.45, deck_y + high_offset * sail_scale + 0.12, half_width_high + 0.7],
                [0.13, 0.13],
                15.0,
                wood_color,
            );
        }
        mesh.bar([mast_x + 0.45, deck_y + 5.0 * sail_scale, -7.4], [mast_x + 0.45, deck_y + 5.0 * sail_scale, 7.4], 0.05, 23.0, iron_color);
        for side in [1.0, -1.0] {
            for shroud_offset in [-2.4, -1.2, 0.0] {
                add_rope(
                    mesh,
                    [mast_x + shroud_offset, deck_height_at(mast_x + shroud_offset) + 0.9, side * half_beam_at(mast_x + shroud_offset)],
                    [mast_x, deck_y + 12.8, side * 0.6],
                );
            }
            for k in (1..7).map(f64::from) {
                let t = k / 7.5;
                let z = side * (half_beam_at(mast_x) * (1.0 - t) + 0.6 * t);
                let y = deck_height_at(mast_x) + 0.9 + t * (deck_y + 11.9 - deck_height_at(mast_x) - 0.9);
                add_rope(mesh, [mast_x - 2.4 * (1.0 - t), y, z], [mast_x, y, z]);
            }
        }
        mesh.block(mast_x - 0.75, deck_y + mast_height - 0.6, 0.0, 1.5, 0.8, 0.03, 26.0, sail_scarlet);
    }
    add_jib(mesh, [22.6, 6.8], [7.2, 23.5], [13.0, 6.0]);
    add_jib(mesh, [18.6, 5.4], [7.0, 17.8], [9.6, 5.0]);
    add_jib(mesh, [-5.0, 6.4], [-5.2, 20.0], [-15.6, 8.4]);
    mesh.tapered_bar([-4.8, deck_height_at(-4.0) + 4.0, 0.0], [-16.6, deck_height_at(-4.0) + 5.6, 0.0], [0.14, 0.1], 15.0, wood_color);
    add_rope(mesh, [bowsprit_tip[0], bowsprit_tip[1], 0.0], [6.4, 28.0, 0.0]);
    add_rope(mesh, [20.0, 5.7, 0.0], [6.4, 17.0, 0.0]);
    add_rope(mesh, [6.4, 28.0, 0.0], [-4.4, 30.5, 0.0]);
    add_rope(mesh, [-4.4, 30.5, 0.0], [-15.6, 3.6, 0.0]);
    add_rope(mesh, [6.4, 14.0, 0.0], [-4.4, 3.0, 0.0]);
    for (stay_from, stay_to, lamp_count) in
        [(bowsprit_tip, [6.4, 28.0], 16.0), ([6.4, 28.0], [-4.4, 30.5], 9.0), ([-4.4, 30.5], [-15.6, 3.6], 20.0)]
    {
        for i in (1..lamp_count as i32).map(f64::from) {
            let t = i / lamp_count;
            mesh.ball(
                stay_from[0] + (stay_to[0] - stay_from[0]) * t,
                stay_from[1] + (stay_to[1] - stay_from[1]) * t - 0.12,
                0.0,
                [0.1, 0.1, 0.1],
                19.0,
                lamp_glow,
                5,
            );
        }
    }
    for section in hull_sections[1..22].iter().step_by(2) {
        for side in [1.0, -1.0] {
            mesh.ball(section[0], section[3] + 0.22, side * section[2], [0.09, 0.09, 0.09], 19.0, lamp_glow, 5);
        }
    }
    for [sailor_x, sailor_z] in [[-12.0, 1.2], [-7.0, -1.4], [2.5, 1.6], [9.0, -1.0], [11.0, 0.8]] {
        add_man(mesh, [sailor_x, deck_height_at(sailor_x) + 0.9, sailor_z], 1.1, 15.0, [42.0, 52.0, 74.0]);
    }
}
