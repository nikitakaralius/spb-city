use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::geometry::{MeshBuilder, Rgb};
use crate::js;
use crate::math::length2;

/// Чем мерить рисунок на теле вращения.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum LatheUv {
    /// Метрами по окружности и высоте.
    #[default]
    Meters,
    /// Повторами на весь оборот и на всю высоту.
    Turn { u_repeats: f64, v_repeats: f64 },
}

/// Тело вращения: чего не задано, берётся как у полного круглого тела из 24 граней.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LatheOptions {
    pub segments: Option<u32>,
    pub scale_x: f64,
    pub scale_z: f64,
    pub start_angle: f64,
    /// Дуга в радианах вместо полного оборота.
    pub arc: Option<f64>,
    /// Закрутка на метр высоты.
    pub twist: f64,
    pub alpha: f64,
    /// Гранёное: у каждой грани своя нормаль.
    pub flat: bool,
    /// Рёбра между поясами не сглаживаются.
    pub hard: bool,
    pub uv: LatheUv,
}

impl Default for LatheOptions {
    fn default() -> Self {
        Self {
            segments: None,
            scale_x: 1.0,
            scale_z: 1.0,
            start_angle: 0.0,
            arc: None,
            twist: 0.0,
            alpha: 255.0,
            flat: false,
            hard: false,
            uv: LatheUv::Meters,
        }
    }
}

impl LatheOptions {
    /// Круглое тело из стольких граней.
    pub fn segments(count: u32) -> Self {
        Self { segments: Some(count), ..Self::default() }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OnionOptions {
    pub lathe: LatheOptions,
    pub without_cross: bool,
}

const GOLD_MATERIAL: f64 = 11.0;
const GOLD: Rgb = [255.0, 190.0, 70.0];

impl MeshBuilder {
    /// Тело вращения вокруг вертикальной оси, профиль из пар: радиус и высота.
    #[allow(clippy::too_many_arguments)]
    pub fn lathe(&mut self, x: f64, y: f64, z: f64, profile: &[[f64; 2]], material: f64, color: Rgb, options: LatheOptions) -> &mut Self {
        if self.is_out_of_range {
            return self;
        }
        if !self.draws_far() {
            self.lathe_rings([x, y, z], profile, material, color, &options);
            return self;
        }
        self.is_muted = true;
        let ring_starts = self.lathe_rings([x, y, z], profile, material, color, &options);
        self.is_muted = false;
        self.add_far_lathe(profile, &options, &ring_starts);
        self
    }

    /// Кладёт пояса и возвращает номера их первых вершин. У вырожденного пояса номера нет.
    fn lathe_rings(
        &mut self,
        [x, y, z]: [f64; 3],
        profile: &[[f64; 2]],
        material: f64,
        color: Rgb,
        options: &LatheOptions,
    ) -> Vec<Option<u32>> {
        let segment_count = options.segments.unwrap_or(24);
        let segments = f64::from(segment_count);
        let LatheOptions { scale_x, scale_z, start_angle, twist, alpha, .. } = *options;
        let arc = options.arc.unwrap_or(TAU);
        let mut ring_starts = Vec::with_capacity(profile.len());
        for ring in 0..profile.len().saturating_sub(1) {
            let [radius0, y0] = profile[ring];
            let [radius1, y1] = profile[ring + 1];
            if radius0 == radius1 && y0 == y1 {
                ring_starts.push(None);
                continue;
            }
            ring_starts.push(Some(self.vertex_count() as u32));
            let rise = y1 - y0;
            let inset = radius0 - radius1;
            let slope = |from: usize| [profile[from + 1][1] - profile[from][1], profile[from][0] - profile[from + 1][0]];
            let lower = smooth_normal([rise, inset], (ring > 0 && !options.hard).then(|| slope(ring - 1)));
            let upper = smooth_normal([rise, inset], (ring + 2 < profile.len() && !options.hard).then(|| slope(ring + 1)));
            let widest = js::max(radius0, radius1);
            let bottom = |cos: f64, sin: f64| [x + radius0 * cos * scale_x, y + y0, z + radius0 * sin * scale_z];
            let top = |cos: f64, sin: f64| [x + radius1 * cos * scale_x, y + y1, z + radius1 * sin * scale_z];
            let mut previous: Option<[u32; 2]> = None;
            for s in 0..=segment_count {
                let t = f64::from(s) / segments;
                let angle0 = start_angle + t * arc + twist * y0;
                let angle1 = start_angle + t * arc + twist * y1;
                let (cos0, sin0) = (js::cos(angle0), js::sin(angle0));
                let (cos1, sin1) = (js::cos(angle1), js::sin(angle1));
                if options.flat {
                    if s == segment_count {
                        continue;
                    }
                    let s = f64::from(s);
                    let middle = start_angle + ((s + 0.5) / segments) * arc;
                    let normal = [js::cos(middle + twist * y0) * rise, inset, js::sin(middle + twist * y0) * rise];
                    let next0 = start_angle + ((s + 1.0) / segments) * arc + twist * y0;
                    let next1 = start_angle + ((s + 1.0) / segments) * arc + twist * y1;
                    let face_width = 2.0 * widest * js::sin(arc / segments / 2.0);
                    let quad = [
                        (bottom(cos0, sin0), [s * face_width, y0]),
                        (bottom(js::cos(next0), js::sin(next0)), [(s + 1.0) * face_width, y0]),
                        (top(js::cos(next1), js::sin(next1)), [(s + 1.0) * face_width, y1]),
                        (top(cos1, sin1), [s * face_width, y1]),
                    ]
                    .map(|(place, uv)| self.add_vertex_with_alpha(place, normal, material, color, uv, alpha));
                    self.add_quad(quad);
                    continue;
                }
                let [uv0, uv1] = match options.uv {
                    LatheUv::Meters => [y0, y1].map(|height| [t * arc * js::max(widest, 0.1), height]),
                    LatheUv::Turn { u_repeats, v_repeats } => {
                        [ring, ring + 1].map(|ring| [t * u_repeats, ring as f64 / (profile.len() - 1) as f64 * v_repeats])
                    }
                };
                let normal = |cos: f64, sin: f64, [across, up]: [f64; 2]| [cos * across / scale_x, up, sin * across / scale_z];
                let column = [
                    self.add_vertex_with_alpha(bottom(cos0, sin0), normal(cos0, sin0, lower), material, color, uv0, alpha),
                    self.add_vertex_with_alpha(top(cos1, sin1), normal(cos1, sin1, upper), material, color, uv1, alpha),
                ];
                if let Some(previous) = previous {
                    self.add_quad([previous[0], column[0], column[1], previous[1]]);
                }
                previous = Some(column);
            }
        }
        ring_starts
    }

    /// Та же форма для дальней сетки: реже пояса, меньше граней, вершины те же.
    fn add_far_lathe(&mut self, profile: &[[f64; 2]], options: &LatheOptions, ring_starts: &[Option<u32>]) {
        let segments = options.segments.unwrap_or(24);
        let widest_scale = js::max(options.scale_x, options.scale_z);
        let mut max_radius = 0.0;
        let mut min_y = 1e9;
        let mut max_y = -1e9;
        for &[radius, height] in profile {
            max_radius = js::max(max_radius, radius * widest_scale);
            min_y = js::min(min_y, height);
            max_y = js::max(max_y, height);
        }
        let height = max_y - min_y;
        let is_empty = ring_starts.iter().all(Option::is_none);
        if js::max(max_radius * 2.0, height) < 1.4 || max_radius < 0.13 || (max_radius < 0.3 && height < 4.0) || is_empty {
            return;
        }
        let tolerance = js::min(0.3, js::max(0.1, max_radius * 0.2));
        let mut kept_rings = vec![0];
        simplify_profile(profile, widest_scale, tolerance, 0, profile.len() - 1, &mut kept_rings);
        let full_turn = match max_radius {
            radius if radius > 12.0 => 20.0,
            radius if radius > 5.0 => 12.0,
            radius if radius > 1.5 => 8.0,
            _ => 6.0,
        };
        let wanted = js::round(full_turn * options.arc.unwrap_or(6.2832) / 6.2832);
        let far_segments = js::min(f64::from(segments), js::max(if options.arc.is_some() { 2.0 } else { 4.0 }, wanted));
        let segment_at = |s: u32| js::round(f64::from(s) * f64::from(segments) / far_segments) as u32;
        for pair in kept_rings.windows(2) {
            let mut rings = ring_starts[pair[0]..pair[1]].iter().flatten();
            let Some(&start) = rings.next() else { continue };
            let end = rings.next_back().copied().unwrap_or(start);
            for s in 0..far_segments as u32 {
                let (from, to) = (segment_at(s), segment_at(s + 1));
                let [a, b, c, d] = if options.flat {
                    [start + from * 4, start + (to - 1) * 4 + 1, end + (to - 1) * 4 + 2, end + from * 4 + 3]
                } else {
                    [start + from * 2, start + to * 2, end + to * 2 + 1, end + from * 2 + 1]
                };
                self.add_far_indices(&[a, b, c, a, c, d]);
            }
        }
    }

    /// Гладкая колонна с базой и капителью.
    #[allow(clippy::too_many_arguments)]
    pub fn column(&mut self, x: f64, y: f64, z: f64, radius: f64, height: f64, material: f64, color: Rgb) -> &mut Self {
        let profile = [
            [radius * 1.35, 0.0],
            [radius * 1.35, radius * 0.5],
            [radius * 1.05, radius * 0.8],
            [radius, radius * 1.1],
            [radius * 0.98, height * 0.4],
            [radius * 0.84, height - radius * 2.2],
            [radius * 1.0, height - radius * 1.7],
            [radius * 1.35, height - radius * 0.35],
            [radius * 1.35, height],
        ];
        self.lathe(x, y, z, &profile, material, color, LatheOptions::segments(12))
    }

    /// Ряд колонн от одной точки до другой, точки это x и z.
    #[allow(clippy::too_many_arguments)]
    pub fn columns(
        &mut self,
        [x0, z0]: [f64; 2],
        [x1, z1]: [f64; 2],
        count: u32,
        y: f64,
        radius: f64,
        height: f64,
        material: f64,
        color: Rgb,
    ) -> &mut Self {
        for i in 0..count {
            let t = if count > 1 { f64::from(i) / f64::from(count - 1) } else { 0.5 };
            self.column(x0 + (x1 - x0) * t, y, z0 + (z1 - z0) * t, radius, height, material, color);
        }
        self
    }

    /// Купол, без числа граней их 32.
    #[allow(clippy::too_many_arguments)]
    pub fn dome(
        &mut self,
        x: f64,
        y: f64,
        z: f64,
        radius: f64,
        height: f64,
        material: f64,
        color: Rgb,
        options: LatheOptions,
    ) -> &mut Self {
        let profile: [[f64; 2]; 13] = std::array::from_fn(|i| {
            let angle = i as f64 / 12.0 * PI / 2.0;
            [js::cos(angle) * radius + 0.001, js::sin(angle) * height]
        });
        let segments = options.segments.or(Some(32));
        self.lathe(x, y, z, &profile, material, color, LatheOptions { segments, ..options })
    }

    /// Луковица с крестом.
    #[allow(clippy::too_many_arguments)]
    pub fn onion(
        &mut self,
        x: f64,
        y: f64,
        z: f64,
        radius: f64,
        height: f64,
        material: f64,
        color: Rgb,
        options: OnionOptions,
    ) -> &mut Self {
        let profile = [
            [0.72, 0.0],
            [0.86, 0.05],
            [0.98, 0.12],
            [1.04, 0.2],
            [1.03, 0.28],
            [0.93, 0.38],
            [0.74, 0.48],
            [0.5, 0.58],
            [0.3, 0.67],
            [0.17, 0.77],
            [0.08, 0.88],
            [0.03, 1.0],
        ]
        .map(|[radius_share, height_share]| [radius_share * radius, height_share * height]);
        self.lathe(x, y, z, &profile, material, color, options.lathe);
        if options.without_cross { self } else { self.cross(x, y + height, z, radius * 0.75) }
    }

    /// Золотой крест на шаре.
    pub fn cross(&mut self, x: f64, y: f64, z: f64, size: f64) -> &mut Self {
        let size = js::max(0.7, size);
        let ball = [[0.01, 0.0], [size * 0.13, size * 0.13], [0.01, size * 0.26]];
        self.lathe(x, y - 0.1, z, &ball, GOLD_MATERIAL, GOLD, LatheOptions::segments(8))
            .block(x, y, z, size * 0.07, size * 1.5, size * 0.07, GOLD_MATERIAL, GOLD)
            .block(x, y + size * 0.95, z, size * 0.8, size * 0.07, size * 0.07, GOLD_MATERIAL, GOLD)
            .block(x, y + size * 1.2, z, size * 0.4, size * 0.06, size * 0.06, GOLD_MATERIAL, GOLD)
    }

    /// Эллипсоид, середина в точке. В игре граней обычно 14.
    #[allow(clippy::too_many_arguments)]
    pub fn ball(&mut self, x: f64, y: f64, z: f64, radii: [f64; 3], material: f64, color: Rgb, segments: u32) -> &mut Self {
        let [scale_x, radius_y, scale_z] = radii;
        let profile: [[f64; 2]; 11] = std::array::from_fn(|i| {
            let angle = -FRAC_PI_2 + i as f64 / 10.0 * PI;
            [js::cos(angle) + 0.0005, js::sin(angle) * radius_y]
        });
        // нулевой радиус в игре значит единичный
        let options = LatheOptions { scale_x: js::or(scale_x, 1.0), scale_z: js::or(scale_z, 1.0), ..LatheOptions::segments(segments) };
        self.lathe(x, y, z, &profile, material, color, options)
    }
}

/// Нормаль края пояса: сглаживается с соседним, если излом небольшой.
fn smooth_normal([rise, inset]: [f64; 2], neighbour: Option<[f64; 2]>) -> [f64; 2] {
    let Some(neighbour) = neighbour else { return [rise, inset] };
    let length = length2(rise, inset);
    let other_length = js::or(length2(neighbour[0], neighbour[1]), 1.0);
    if (rise * neighbour[0] + inset * neighbour[1]) / length / other_length > 0.6 {
        [rise / length + neighbour[0] / other_length, inset / length + neighbour[1] / other_length]
    } else {
        [rise, inset]
    }
}

fn simplify_profile(profile: &[[f64; 2]], widest_scale: f64, tolerance: f64, from: usize, to: usize, kept: &mut Vec<usize>) {
    let [from_radius, from_y] = profile[from];
    let [to_radius, to_y] = profile[to];
    let dr = (to_radius - from_radius) * widest_scale;
    let dy = to_y - from_y;
    let chord = js::or(length2(dr, dy), 1.0);
    let mut worst = tolerance;
    let mut worst_index = None;
    for (i, [radius, y]) in profile.iter().enumerate().take(to).skip(from + 1) {
        let deviation = ((radius - from_radius) * widest_scale * dy - (y - from_y) * dr).abs() / chord;
        if deviation > worst {
            worst = deviation;
            worst_index = Some(i);
        }
    }
    match worst_index {
        Some(middle) => {
            simplify_profile(profile, widest_scale, tolerance, from, middle, kept);
            simplify_profile(profile, widest_scale, tolerance, middle, to, kept);
        }
        None => kept.push(to),
    }
}
