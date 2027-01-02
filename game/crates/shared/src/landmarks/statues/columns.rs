use std::f64::consts::PI;

use super::kit::with_far_box;
use crate::geometry::{LatheOptions, LatheUv, MeshBuilder, Rgb, TubeOptions};
use crate::js::{self, cos, sin};
use crate::math::length2;

const FLUTED_MATERIAL: f64 = 39.0;

/// Чем колонна отличается от гладкой одноцветной.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColumnShaft {
    /// Не задано: по толщине.
    pub capital_height: Option<f64>,
    /// Материал и цвет базы и капители, если они не как у ствола.
    pub base: Option<(f64, Rgb)>,
    pub capital: Option<(f64, Rgb)>,
    /// С канелюрами.
    pub is_fluted: bool,
}

/// База, ствол и капитель. `height` вместе с ними.
#[allow(clippy::too_many_arguments)]
pub fn add_column_shaft(
    builder: &mut MeshBuilder,
    [x, y, z]: [f64; 3],
    radius: f64,
    height: f64,
    material: f64,
    color: Rgb,
    options: ColumnShaft,
) {
    let capital_height = options.capital_height.unwrap_or(radius * 2.3);
    let (base_material, base_color) = options.base.unwrap_or((material, color));
    let base = [
        [radius * 1.32, 0.0],
        [radius * 1.38, radius * 0.1],
        [radius * 1.32, radius * 0.2],
        [radius * 1.14, radius * 0.24],
        [radius * 1.12, radius * 0.34],
        [radius * 1.2, radius * 0.38],
        [radius * 1.2, radius * 0.48],
        [radius * 1.02, radius * 0.54],
    ];
    builder.block(x, y, z, radius * 2.7, radius * 0.34, radius * 2.7, base_material, base_color).lathe(
        x,
        y + radius * 0.34,
        z,
        &base,
        base_material,
        base_color,
        LatheOptions::segments(14),
    );
    let shaft =
        [[radius, 0.0], [radius * 0.985, (height - capital_height) * 0.35], [radius * 0.85, height - capital_height - radius * 0.88]];
    let (shaft_material, lathe) = if options.is_fluted {
        let uv = LatheUv::Turn { u_repeats: 20.0, v_repeats: height };
        (FLUTED_MATERIAL, LatheOptions { uv, ..LatheOptions::segments(14) })
    } else {
        (material, LatheOptions::segments(if radius > 0.8 && y < 4.0 { 28 } else { 16 }))
    };
    builder.lathe(x, y + radius * 0.88, z, &shaft, shaft_material, color, lathe);
    let (capital_material, capital_color) = options.capital.unwrap_or((material, color));
    let at = [x, y + height - capital_height, z];
    add_capital(builder, at, radius * 0.86, capital_height, capital_material, capital_color, false);
}

/// Коринфская капитель: листья, завитки и плита. Половина нужна пилястрам у стены.
#[allow(clippy::too_many_arguments)]
pub fn add_capital(builder: &mut MeshBuilder, at: [f64; 3], radius: f64, height: f64, material: f64, color: Rgb, is_half: bool) {
    with_far_box(builder, |builder| Capital { builder, at, radius, height, material, color, is_half }.build());
}

struct Capital<'a> {
    builder: &'a mut MeshBuilder,
    at: [f64; 3],
    radius: f64,
    height: f64,
    material: f64,
    color: Rgb,
    is_half: bool,
}

impl Capital<'_> {
    fn build(&mut self) {
        let &mut Self { at: [x, y, z], radius, height, is_half, .. } = self;
        let bell = [[radius * 1.02, 0.0], [radius * 0.88, height * 0.08], [radius * 0.92, height * 0.55], [radius * 1.3, height * 0.86]];
        let options = if is_half {
            LatheOptions { start_angle: -0.25, arc: Some(PI + 0.5), ..LatheOptions::segments(6) }
        } else {
            LatheOptions { arc: Some(PI * 2.0), ..LatheOptions::segments(10) }
        };
        self.builder.lathe(x, y, z, &bell, self.material, self.color, options);
        let (leaf_count, upper_leaf_count, angle_step) = if is_half { (6, 5, PI / 5.0) } else { (8, 8, (PI * 2.0) / 8.0) };
        for i in 0..leaf_count {
            self.add_leaf(f64::from(i) * angle_step, y + height * 0.06, height * 0.38, radius * 0.95);
        }
        // высоко второй ряд уже не виден
        if y < 35.0 {
            for i in 0..upper_leaf_count {
                self.add_leaf((f64::from(i) + 0.5) * angle_step, y + height * 0.08, height * 0.62, radius * 0.9);
            }
        }
        for quarter in [1.0, 3.0, 5.0, 7.0].into_iter().take(if is_half { 2 } else { 4 }) {
            let angle = (quarter * PI) / 4.0;
            let (cos, sin) = (cos(angle), sin(angle));
            let scroll = [[1.15, 0.62, 0.1], [1.66, 0.86, 0.17], [1.68, 0.7, 0.12], [1.5, 0.72, 0.05]]
                .map(|[reach, up, size]| [x + cos * radius * reach, y + height * up, z + sin * radius * reach, radius * size]);
            let options = TubeOptions { segments: Some(4), steps: Some(1), ..TubeOptions::default() };
            self.builder.tube(&scroll, self.material, self.color, options);
        }
        self.add_slab();
    }

    fn add_leaf(&mut self, angle: f64, base_y: f64, leaf_height: f64, base_radius: f64) {
        let &mut Self { at: [x, _, z], radius, material, color, .. } = self;
        let half_width = radius * 0.3;
        let (cos, sin) = (cos(angle), sin(angle));
        let profile = [
            [base_radius * 0.98, 0.0, 0.85],
            [base_radius * 1.1, 0.7, 1.0],
            [base_radius * 1.4, 1.0, 0.55],
            [base_radius * 1.47, 0.86, 0.15],
        ];
        let mut previous: Option<[u32; 3]> = None;
        for (i, [reach, rise, width_scale]) in profile.into_iter().enumerate() {
            let y = base_y + leaf_height * rise;
            let normal_y = if i > 1 { 0.7 } else { 0.12 };
            let row = [(-1.0, radius * 0.1), (0.0, 0.0), (1.0, radius * 0.1)].map(|(across, pull)| {
                let place = [
                    x + cos * (reach - pull) - sin * across * width_scale * half_width,
                    y,
                    z + sin * (reach - pull) + cos * across * width_scale * half_width,
                ];
                let normal = [cos * 0.8 - sin * across * 0.6, normal_y, sin * 0.8 + cos * across * 0.6];
                self.builder.add_vertex(place, normal, material, color, [across * 0.2, y])
            });
            if let Some(below) = previous {
                self.builder.add_quad([row[0], row[1], below[1], below[0]]);
                self.builder.add_quad([row[1], row[2], below[2], below[1]]);
            }
            previous = Some(row);
        }
    }

    /// Плита сверху с вогнутыми сторонами.
    fn add_slab(&mut self) {
        let &mut Self { at: [x, y, z], radius, height, material, color, is_half, .. } = self;
        let corner = |angle: f64, reach: f64| {
            let side = sin(angle) * radius * reach;
            [cos(angle) * radius * reach, if is_half { js::max(side, -radius * 0.6) } else { side }]
        };
        let outline: Vec<[f64; 2]> = (0..4)
            .map(|i| PI / 4.0 + (f64::from(i) * PI) / 2.0)
            .flat_map(|angle| [corner(angle - 0.1, 1.95), corner(angle + 0.1, 1.95), corner(angle + PI / 4.0, 1.22)])
            .collect();
        let (bottom, top) = (y + height * 0.87, y + height);
        for (i, &from) in outline.iter().enumerate() {
            let to = outline[(i + 1) % outline.len()];
            let (normal_x, normal_z) = (to[1] - from[1], from[0] - to[0]);
            let length = js::or(length2(normal_x, normal_z), 1.0);
            let normal = [normal_x / length, 0.0, normal_z / length];
            let side = [(to, bottom), (from, bottom), (from, top), (to, top)]
                .map(|(point, y)| self.builder.add_vertex([x + point[0], y, z + point[1]], normal, material, color, [point[0], y]));
            self.builder.add_quad(side);
            let under = [[0.0, 0.0], from, to]
                .map(|[dx, dz]| self.builder.add_vertex([x + dx, bottom, z + dz], [0.0, -1.0, 0.0], material, color, [dx, dz]));
            self.builder.add_indices(&under);
        }
    }
}
