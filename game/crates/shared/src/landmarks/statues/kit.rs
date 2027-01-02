use std::f64::consts::PI;

use crate::geometry::{LatheOptions, MeshBuilder, Rgb, TubeOptions};
use crate::js::{self, cos, sin};
use crate::math::length3;

/// Сечение трубы: место и два радиуса в метрах фигуры.
pub(super) type Ring = [f64; 5];

/// Складки ткани и волосы, у бронзы свои.
const CLOTH_MATERIAL: f64 = 34.0;
const BRONZE_CLOTH_MATERIAL: f64 = 35.0;

/// Строит, а в дальнюю сетку кладёт вместо этого один ящик.
pub fn with_far_box(builder: &mut MeshBuilder, build: impl FnOnce(&mut MeshBuilder)) {
    if !builder.draws_far() {
        return build(builder);
    }
    let first_vertex = builder.vertex_count();
    builder.mute(build);
    builder.add_far_box(first_vertex);
}

/// Выше двенадцати метров подробности не видны.
pub(super) fn is_low_detail(chosen: Option<bool>, height: f64) -> bool {
    chosen.unwrap_or(height > 12.0)
}

/// Трубы и шары в размере фигуры.
pub(super) struct FigureKit<'a> {
    pub builder: &'a mut MeshBuilder,
    pub base_y: f64,
    pub scale: f64,
    pub material: f64,
    pub color: Rgb,
    pub is_low: bool,
}

impl FigureKit<'_> {
    pub fn cloth_material(&self) -> f64 {
        if self.material == 23.0 || self.material == 35.0 { BRONZE_CLOTH_MATERIAL } else { CLOTH_MATERIAL }
    }

    pub fn tube(&mut self, rings: &[Ring], segments: u32, steps: u32) {
        self.tube_of(rings, segments, steps, self.material, None);
    }

    /// Труба из ткани: сколько складок по кругу.
    pub fn cloth(&mut self, rings: &[Ring], segments: u32, steps: u32, folds: f64) {
        self.tube_of(rings, segments, steps, self.cloth_material(), Some(folds));
    }

    pub fn tube_of(&mut self, rings: &[Ring], segments: u32, steps: u32, material: f64, u_repeats: Option<f64>) {
        let (base_y, scale) = (self.base_y, self.scale);
        let rings: Vec<Ring> =
            rings.iter().map(|[x, y, z, rx, rz]| [x * scale, base_y + y * scale, z * scale, rx * scale, rz * scale]).collect();
        let (segments, steps) = if self.is_low { (((f64::from(segments) * 0.62) as u32).max(5), 1) } else { (segments, steps) };
        let options = TubeOptions { segments: Some(segments), steps: Some(steps), u_repeats, ..TubeOptions::default() };
        self.builder.tube(&rings, material, self.color, options);
    }

    pub fn ball(&mut self, [x, y, z]: [f64; 3], [radius_x, radius_y, radius_z]: [f64; 3], segments: u32) {
        let scale = self.scale;
        let (stacks, segments) = if self.is_low { (4, 6) } else { (6, segments) };
        let point = |i| {
            let angle = -PI / 2.0 + (f64::from(i) / f64::from(stacks)) * PI;
            [cos(angle) + 0.0005, sin(angle) * radius_y * scale]
        };
        let profile: Vec<[f64; 2]> = (0..=stacks).map(point).collect();
        let options = LatheOptions { scale_x: radius_x * scale, scale_z: radius_z * scale, ..LatheOptions::segments(segments) };
        self.builder.lathe(x * scale, self.base_y + y * scale, z * scale, &profile, self.material, self.color, options);
    }

    /// Крылья за спиной. `height` и `spread` в метрах фигуры.
    pub fn wings(&mut self, height: f64, spread: f64, raise: f64) {
        let (scale, material) = (self.scale, self.cloth_material());
        for side in [1.0, -1.0] {
            let root = [-0.1 * scale, self.base_y + height * scale, side * 0.07 * scale];
            add_wing(self.builder, Wing { root, side, span: scale * spread, raise, is_low: self.is_low }, material, self.color);
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Head {
    /// Сдвиг вверх у сидящих и вперёд у атлантов.
    pub up: f64,
    pub forward: f64,
    pub is_low: bool,
    pub has_beard: bool,
    pub has_wreath: bool,
}

/// Шея, голова, нос, волосы, борода и венок.
pub(super) fn add_head(kit: &mut FigureKit, head: Head) {
    let shift = |[x, y, z, rx, rz]: Ring| [x + head.forward, y + head.up, z, rx, rz];
    let neck = [[0.0, 1.47, 0.0, 0.052, 0.056], [0.02, 1.56, 0.0, 0.048, 0.05]];
    kit.tube(&neck.map(shift), 8, 1);
    let skull = [
        [0.055, 1.553, 0.0, 0.03, 0.028],
        [0.052, 1.585, 0.0, 0.062, 0.05],
        [0.04, 1.65, 0.0, 0.088, 0.07],
        [0.025, 1.72, 0.0, 0.1, 0.077],
        [0.005, 1.785, 0.0, 0.075, 0.062],
    ];
    kit.tube(&skull.map(shift), 9, 2);
    kit.tube(&[[0.122, 1.69, 0.0, 0.012, 0.014], [0.142, 1.645, 0.0, 0.016, 0.017]].map(shift), 5, 1);
    kit.ball([0.108 + head.forward, 1.706 + head.up, 0.0], [0.026, 0.012, 0.055], 6);
    if head.is_low {
        return;
    }
    let hair =
        [[-0.075, 1.6, 0.0, 0.035, 0.055], [-0.06, 1.68, 0.0, 0.07, 0.085], [-0.02, 1.77, 0.0, 0.09, 0.085], [0.05, 1.8, 0.0, 0.05, 0.06]];
    kit.cloth(&hair.map(shift), 9, 2, 5.0);
    if head.has_beard {
        kit.cloth(&[[0.075, 1.6, 0.0, 0.05, 0.055], [0.085, 1.52, 0.0, 0.035, 0.035]].map(shift), 7, 1, 4.0);
    }
    if head.has_wreath {
        let wreath: [Ring; 9] = std::array::from_fn(|i| {
            let angle = (i as f64 * PI) / 4.0;
            [0.015 + head.forward + cos(angle) * 0.105, 1.735 + head.up + cos(angle) * 0.02, sin(angle) * 0.09, 0.018, 0.018]
        });
        kit.cloth(&wreath, 5, 1, 3.0);
    }
}

/// Перо: выпуклая лопасть, видна с обеих сторон.
pub(super) fn add_feather(
    builder: &mut MeshBuilder,
    base: [f64; 3],
    tip: [f64; 3],
    width: f64,
    normal: [f64; 3],
    material: f64,
    color: Rgb,
) {
    let axis: [f64; 3] = std::array::from_fn(|i| tip[i] - base[i]);
    let length = js::or(length3(axis[0], axis[1], axis[2]), 1.0);
    let direction = axis.map(|component| component / length);
    let side = [
        direction[1] * normal[2] - direction[2] * normal[1],
        direction[2] * normal[0] - direction[0] * normal[2],
        direction[0] * normal[1] - direction[1] * normal[0],
    ];
    let point_at = |[along, across, lift]: [f64; 3]| -> [f64; 3] {
        std::array::from_fn(|i| base[i] + axis[i] * along + side[i] * width * across + normal[i] * lift * width)
    };
    for face in [1.0, -1.0] {
        let outline = [[0.0, 0.0, 0.1], [0.25, face * 0.85, 0.0], [0.8, face, 0.0], [1.0, 0.0, 0.0], [0.6, 0.0, 0.28]].map(point_at);
        for facing in [1.0, -1.0] {
            let face_normal: [f64; 3] = std::array::from_fn(|i| facing * (normal[i] + side[i] * face * 0.55));
            let vertices: [u32; 5] = std::array::from_fn(|i| {
                let u = if i == 1 || i == 2 { 1.0 } else { 0.0 };
                builder.add_vertex(outline[i], face_normal, material, color, [u, i as f64])
            });
            for i in 0..3 {
                let [a, b, c] = [vertices[i], vertices[i + 1], vertices[4]];
                builder.add_indices(&if face * facing > 0.0 { [a, c, b] } else { [a, b, c] });
            }
        }
    }
}

struct Wing {
    root: [f64; 3],
    side: f64,
    span: f64,
    raise: f64,
    is_low: bool,
}

/// Крыло: кость и ряды перьев, издалека один ряд.
fn add_wing(builder: &mut MeshBuilder, Wing { root, side, span, raise, is_low }: Wing, material: f64, color: Rgb) {
    let bone = |t: f64| {
        let rise = raise * sin((js::min(1.0, t * 1.5) * PI) / 2.0) - 0.25 * t * t;
        [root[0] - span * (0.16 + 0.32 * t), root[1] + span * rise, root[2] + side * span * (0.12 + 0.68 * t)]
    };
    let normal = [-0.8, 0.1, side * -0.55];
    let length = length3(normal[0], normal[1], normal[2]);
    let normal = normal.map(|component| component / length);
    // длина перьев, ширина, вынос ряда вперёд, сколько их
    let rows: &[(f64, f64, f64, u32)] =
        if is_low { &[(1.0, 0.16, 0.0, 6)] } else { &[(1.05, 0.085, 0.0, 11), (0.58, 0.09, 0.03, 10), (0.3, 0.085, 0.06, 9)] };
    for &(length_scale, width, layer, count) in rows {
        for i in 0..count {
            let t = (f64::from(i) + 0.5) / f64::from(count);
            let base = bone(t);
            let angle = 0.18 + 0.9 * t * t;
            let length = span * length_scale * (0.72 + 0.42 * sin(t * 2.2));
            let tip = [base[0] - length * 0.22 * (1.0 - t), base[1] - length * cos(angle), base[2] + side * length * sin(angle) * 0.75];
            let lift = |point: [f64; 3]| std::array::from_fn(|axis| point[axis] + normal[axis] * layer * span);
            add_feather(builder, lift(base), lift(tip), width * span, normal, material, color);
        }
    }
    let mut rings = vec![[root[0] + span * 0.06, root[1] - span * 0.04, root[2], span * 0.07, span * 0.07]];
    rings.extend([0.0, 0.3, 0.6, 1.0].map(|t| {
        let [x, y, z] = bone(t);
        [x, y, z, span * (0.085 - 0.05 * t), span * (0.07 - 0.04 * t)]
    }));
    let options = TubeOptions { segments: Some(6), steps: Some(1), u_repeats: Some(2.0), ..TubeOptions::default() };
    builder.tube(&rings, material, color, options);
}
