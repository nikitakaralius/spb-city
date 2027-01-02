use std::f64::consts::PI;

use super::kit::{FigureKit, Head, add_feather, add_head, is_low_detail, with_far_box};
use crate::geometry::{LatheOptions, MeshBuilder, Rgb, TubeOptions};
use crate::js::{self, cos, sin};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BustOptions {
    pub has_beard: bool,
    pub has_wreath: bool,
}

/// Бюст.
#[allow(clippy::too_many_arguments)]
pub fn add_bust(builder: &mut MeshBuilder, [x, y, z]: [f64; 3], scale: f64, turn: f64, material: f64, color: Rgb, options: BustOptions) {
    with_far_box(builder, |builder| {
        builder.placed(x, z, turn, |builder| {
            let kit = &mut FigureKit { builder, base_y: y - 1.02 * scale, scale, material, color, is_low: false };
            kit.tube(&[[0.0, 1.02, 0.0, 0.075, 0.085], [0.0, 1.07, 0.0, 0.06, 0.07], [0.0, 1.11, 0.0, 0.09, 0.12]], 10, 1);
            kit.cloth(
                &[
                    [0.02, 1.1, 0.0, 0.09, 0.12],
                    [0.03, 1.18, 0.0, 0.15, 0.22],
                    [0.03, 1.31, 0.0, 0.165, 0.25],
                    [0.01, 1.41, 0.0, 0.12, 0.21],
                    [0.0, 1.48, 0.0, 0.066, 0.09],
                ],
                12,
                2,
                7.0,
            );
            add_head(kit, Head { has_beard: options.has_beard, has_wreath: options.has_wreath, ..Head::default() });
        });
    });
}

/// Фигура в плаще для крыш: издалека видна только осанка.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RoofFigure {
    /// Нечётный повёрнут другим боком, у второго бита рука поднята, у второго ещё и копьё.
    pub variant: u32,
    pub has_wings: bool,
    pub is_arm_raised: bool,
    /// Не задано: грубая выше двенадцати метров.
    pub is_low_detail: Option<bool>,
}

pub fn add_roof_figure(builder: &mut MeshBuilder, at: [f64; 3], scale: f64, material: f64, color: Rgb, figure: RoofFigure) {
    let [x, y, z] = at;
    let is_low = is_low_detail(figure.is_low_detail, y);
    with_far_box(builder, |builder| {
        builder.placed(x, z, PI / 2.0, |builder| {
            let kit = &mut FigureKit { builder, base_y: y, scale: scale * 0.92, material, color, is_low };
            let mirror = if figure.variant & 1 == 1 { 1.0 } else { -1.0 };
            add_head(kit, Head { is_low: true, ..Head::default() });
            kit.cloth(
                &[
                    [-0.01, 0.0, 0.0, 0.2, 0.25],
                    [0.02, 0.3, mirror * 0.02, 0.165, 0.2],
                    [0.05, 0.62, mirror * 0.035, 0.155, 0.19],
                    [0.0, 0.93, mirror * 0.03, 0.13, 0.175],
                    [0.01, 1.12, 0.0, 0.105, 0.14],
                    [0.03, 1.3, 0.0, 0.135, 0.18],
                    [0.005, 1.42, 0.0, 0.11, 0.19],
                    [0.0, 1.49, 0.0, 0.05, 0.09],
                ],
                8,
                1,
                9.0,
            );
            kit.cloth(
                &[
                    [0.02, 1.49, mirror * 0.13, 0.06, 0.06],
                    [0.13, 1.25, 0.0, 0.05, 0.09],
                    [0.09, 1.0, -mirror * 0.12, 0.07, 0.1],
                    [-0.04, 0.7, -mirror * 0.2, 0.05, 0.1],
                ],
                5,
                1,
                3.0,
            );
            let shoulder = |side: f64| [0.0, 1.43, side * 0.19, 0.06, 0.06];
            let arm = if figure.variant & 2 == 2 {
                [shoulder(mirror), [0.1, 1.3, mirror * 0.33, 0.05, 0.05], [0.18, 1.56, mirror * 0.42, 0.035, 0.035]]
            } else {
                [shoulder(mirror), [0.06, 1.17, mirror * 0.31, 0.05, 0.05], [0.24, 1.1, mirror * 0.16, 0.035, 0.035]]
            };
            kit.cloth(&arm, 6, 1, 3.0);
            let other_arm = if figure.is_arm_raised {
                [shoulder(-mirror), [0.2, 1.45, -mirror * 0.36, 0.05, 0.05], [0.4, 1.62, -mirror * 0.42, 0.035, 0.035]]
            } else {
                [shoulder(-mirror), [-0.02, 1.14, -mirror * 0.28, 0.05, 0.05], [0.1, 0.92, -mirror * 0.25, 0.035, 0.035]]
            };
            kit.cloth(&other_arm, 6, 1, 3.0);
            if figure.variant == 2 {
                let spear = |height: f64| [0.2 * scale, y + height * scale, mirror * 0.45 * scale];
                kit.builder.bar(spear(0.05), spear(2.1), 0.03 * scale, material, color);
            }
            if figure.has_wings {
                (kit.scale, kit.is_low) = (scale, true);
                kit.wings(1.25, 0.9, 0.5);
            }
        });
    });
}

/// Поворачивает вершины, начиная с `first_vertex`, вокруг точки в плоскости x и высоты.
fn tilt_vertices(builder: &mut MeshBuilder, first_vertex: usize, [pivot_x, pivot_y]: [f64; 2], tilt: f64) {
    let (cos_turn, sin_turn, origin_x, origin_y) = (builder.cos_angle, builder.sin_angle, builder.origin_x, builder.origin_y);
    let (cos_tilt, sin_tilt) = (cos(tilt), sin(tilt));
    let to_local = |x: f64, z: f64| [x * cos_turn - z * sin_turn, x * sin_turn + z * cos_turn];
    let places = &mut builder.mesh.positions[first_vertex * 4..];
    let normals = &mut builder.mesh.normals[first_vertex * 4..];
    for (place, normal) in places.as_chunks_mut::<4>().0.iter_mut().zip(normals.as_chunks_mut::<4>().0) {
        let [x, z] = to_local(f64::from(place[0]) - origin_x, f64::from(place[2]) + origin_y);
        let (dx, dy) = (x - pivot_x, f64::from(place[1]) - pivot_y);
        let tilted = dx * cos_tilt - dy * sin_tilt + pivot_x;
        place[0] = (origin_x + tilted * cos_turn + z * sin_turn) as f32;
        place[1] = (dx * sin_tilt + dy * cos_tilt + pivot_y) as f32;
        place[2] = (-origin_y - tilted * sin_turn + z * cos_turn) as f32;
        let [nx, ny, nz] = [normal[0], normal[1], normal[2]].map(f64::from);
        let [nx, nz] = to_local(nx, nz);
        let tilted = nx * cos_tilt - ny * sin_tilt;
        normal[0] = js::to_i8(tilted * cos_turn + nz * sin_turn);
        normal[1] = js::to_i8(nx * sin_tilt + ny * cos_tilt);
        normal[2] = js::to_i8(-tilted * sin_turn + nz * cos_turn);
    }
}

/// Летящая Слава с венком в руке. `side` 1 или -1: куда летит.
pub fn add_winged_glory(builder: &mut MeshBuilder, [x, y, z]: [f64; 3], scale: f64, side: f64, material: f64, color: Rgb) {
    with_far_box(builder, |builder| {
        let first_vertex = builder.vertex_count();
        let variant = if side > 0.0 { 0 } else { 1 };
        let figure = RoofFigure { variant, has_wings: true, is_arm_raised: true, is_low_detail: Some(true) };
        add_roof_figure(builder, [x, y, z], scale, material, color, figure);
        let wreath: [[f64; 4]; 25] = std::array::from_fn(|i| {
            let angle = (i as f64 * PI) / 12.0;
            let (bump, thickness) = if i % 2 == 1 { (0.02, 0.062) } else { (0.0, 0.036) };
            let radius = (0.2 + bump) * scale;
            [x - side * 0.41 * scale + cos(angle) * radius, y + 1.69 * scale + sin(angle) * radius, z + 0.37 * scale, thickness * scale]
        });
        builder.tube(&wreath, material, color, TubeOptions { segments: Some(5), steps: Some(1), ..TubeOptions::default() });
        tilt_vertices(builder, first_vertex, [x, y + 0.9 * scale], side * 0.95);
    });
}

/// Двуглавый орёл с расправленными крыльями и короной.
pub fn add_double_eagle(builder: &mut MeshBuilder, [x, y, z]: [f64; 3], scale: f64, material: f64, color: Rgb) {
    with_far_box(builder, |builder| {
        let tube = |builder: &mut MeshBuilder, sections: &[[f64; 5]], segments: u32, steps: u32| {
            let place = |&[along, up, forward, rx, rz]: &[f64; 5]| {
                [x + along, y + up * scale, if forward == 0.0 { z } else { z + forward * scale }, rx * scale, rz * scale]
            };
            let sections: Vec<[f64; 5]> = sections.iter().map(place).collect();
            let options = TubeOptions { segments: Some(segments), steps: Some(steps), ..TubeOptions::default() };
            builder.tube(&sections, material, color, options);
        };
        let body = [[0.0, 0.02, 0.0, 0.05, 0.05], [0.0, 0.25, 0.0, 0.15, 0.12], [0.0, 0.5, 0.02, 0.17, 0.13], [0.0, 0.64, 0.0, 0.09, 0.08]];
        tube(builder, &body, 9, 2);
        for side in [1.0, -1.0] {
            let head = [
                [side * 0.03 * scale, 0.58, 0.0, 0.07, 0.07],
                [side * 0.1 * scale, 0.74, 0.02, 0.05, 0.05],
                [side * 0.12 * scale, 0.86, 0.02, 0.052, 0.052],
                [side * 0.18 * scale, 0.87, 0.02, 0.034, 0.034],
                [side * 0.25 * scale, 0.83, 0.02, 0.008, 0.008],
            ];
            tube(builder, &head, 7, 2);
            for i in 0..7 {
                let t = f64::from(i) / 6.0;
                let angle = 1.35 - t * 2.1;
                let length = (0.62 - 0.2 * t) * scale;
                let root = [x + side * (0.1 + 0.1 * (1.0 - t)) * scale, y + (0.42 + 0.14 * (1.0 - t)) * scale, z];
                let tip = [root[0] + side * cos(angle) * length, root[1] + sin(angle) * length, z - 0.03 * scale];
                add_feather(builder, root, tip, 0.055 * scale, [0.0, 0.0, 1.0], material, color);
            }
            let wing = [
                [side * 0.08 * scale, 0.5, 0.0, 0.07, 0.05],
                [side * 0.24 * scale, 0.7, 0.0, 0.045, 0.04],
                [side * 0.36 * scale, 0.86, 0.0, 0.02, 0.02],
            ];
            tube(builder, &wing, 6, 1);
            let claw = [x + side * 0.13 * scale, y - 0.1 * scale, z];
            add_feather(builder, [x, y + 0.24 * scale, z], claw, 0.07 * scale, [0.0, 0.0, 1.0], material, color);
        }
        let crown = [[0.05, 0.0], [0.075, 0.08], [0.02, 0.13], [0.005, 0.18]].map(|point| point.map(|size| size * scale));
        builder.lathe(x, y + 0.92 * scale, z + 0.02 * scale, &crown, material, color, LatheOptions::segments(8));
    });
}
