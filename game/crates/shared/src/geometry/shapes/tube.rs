use std::f64::consts::PI;

use crate::geometry::{MeshBuilder, Rgb};
use crate::js;
use crate::math::{length2, length3};

const RAIL_MATERIAL: f64 = 23.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TubeOptions {
    /// Граней по кругу, без числа 10.
    pub segments: Option<u32>,
    /// Промежуточных сечений между заданными, без числа 3.
    pub steps: Option<u32>,
    /// Без закруглённых концов.
    pub open: bool,
    /// Повторов рисунка по кругу.
    pub u_repeats: Option<f64>,
    /// Грани отсчитываются от оси x и у пологой трубы. В игре это даёт любая `referenceAxis`.
    pub starts_from_x: bool,
}

/// Место и два радиуса.
type Section = [f64; 5];

struct Tube<'a> {
    builder: &'a mut MeshBuilder,
    material: f64,
    color: Rgb,
    segments: u32,
    u_step: f64,
    reference: [f64; 3],
    v_distance: f64,
    previous: Option<Vec<u32>>,
}

impl Tube<'_> {
    fn add_ring(&mut self, section: Section, tangent: [f64; 3], cap_tilt: f64) {
        let reference = self.reference;
        let dot = tangent[0] * reference[0] + tangent[1] * reference[1] + tangent[2] * reference[2];
        let side: [f64; 3] = std::array::from_fn(|axis| reference[axis] - tangent[axis] * dot);
        let side_length = js::or(length3(side[0], side[1], side[2]), 1.0);
        let side = side.map(|component| component / side_length);
        let other = [
            side[1] * tangent[2] - side[2] * tangent[1],
            side[2] * tangent[0] - side[0] * tangent[2],
            side[0] * tangent[1] - side[1] * tangent[0],
        ];
        let radius_a = js::max(0.001, section[3]);
        let radius_b = js::max(0.001, section[4]);
        let ring: Vec<u32> = (0..=self.segments)
            .map(|i| {
                let angle = f64::from(i) / f64::from(self.segments) * PI * 2.0;
                let (cos, sin) = (js::cos(angle), js::sin(angle));
                let normal = std::array::from_fn(|axis| {
                    (other[axis] * cos / radius_a + side[axis] * sin / radius_b) * js::min(radius_a, radius_b)
                        + cap_tilt * tangent[axis] * 2.0
                });
                let place = std::array::from_fn(|axis| section[axis] + other[axis] * cos * radius_a + side[axis] * sin * radius_b);
                self.builder.add_vertex(place, normal, self.material, self.color, [f64::from(i) * self.u_step, self.v_distance])
            })
            .collect();
        if let Some(previous) = &self.previous {
            for i in 0..self.segments as usize {
                self.builder.add_quad([previous[i], ring[i], ring[i + 1], previous[i + 1]]);
            }
        }
        self.previous = Some(ring);
    }

    /// Кольцо закруглённого конца: отступ вдоль трубы в меньших радиусах и доля радиуса.
    fn add_cap(&mut self, section: Section, tangent: [f64; 3], offset: f64, share: f64, cap_tilt: f64) {
        let min_radius = js::min(section[3], section[4]);
        let [x, y, z] = std::array::from_fn(|axis| section[axis] + tangent[axis] * min_radius * offset);
        self.add_ring([x, y, z, section[3] * share, section[4] * share], tangent, cap_tilt);
    }
}

impl MeshBuilder {
    /// Прямой прут из восьми граней.
    pub fn bar(&mut self, from: [f64; 3], to: [f64; 3], radius: f64, material: f64, color: Rgb) -> &mut Self {
        self.tapered_bar(from, to, [radius, radius], material, color)
    }

    /// Прут с разными радиусами на концах.
    pub fn tapered_bar(&mut self, from: [f64; 3], to: [f64; 3], radii: [f64; 2], material: f64, color: Rgb) -> &mut Self {
        if self.is_out_of_range {
            return self;
        }
        let delta: [f64; 3] = std::array::from_fn(|axis| to[axis] - from[axis]);
        let length = length3(delta[0], delta[1], delta[2]);
        if self.draws_far() {
            let first_vertex = self.vertex_count() as u32;
            self.mute(|mesh| {
                mesh.tapered_bar(from, to, radii, material, color);
            });
            let thickest = js::max(radii[0], radii[1]);
            if length > 1.5 && (thickest > 0.14 || (thickest > 0.07 && length > 8.0)) {
                for k in (0..8).step_by(2) {
                    let base = first_vertex + k * 2;
                    self.add_far_indices(&[base, base + 4, base + 5, base, base + 5, base + 1]);
                }
            }
            return self;
        }
        let length = js::or(length, 1.0);
        let axis = delta.map(|component| component / length);
        let helper = if axis[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let side = [
            axis[1] * helper[2] - axis[2] * helper[1],
            axis[2] * helper[0] - axis[0] * helper[2],
            axis[0] * helper[1] - axis[1] * helper[0],
        ];
        let side_length = length3(side[0], side[1], side[2]);
        let side = side.map(|component| component / side_length);
        let up = [axis[1] * side[2] - axis[2] * side[1], axis[2] * side[0] - axis[0] * side[2], axis[0] * side[1] - axis[1] * side[0]];
        let mut previous: Option<[u32; 2]> = None;
        for k in 0..=8 {
            let angle = f64::from(k) * PI / 4.0;
            let (cos, sin) = (js::cos(angle), js::sin(angle));
            let normal: [f64; 3] = std::array::from_fn(|axis| side[axis] * cos + up[axis] * sin);
            let pair = [(from, radii[0], 0.0), (to, radii[1], length)].map(|(end, radius, v)| {
                let place = std::array::from_fn(|axis| end[axis] + normal[axis] * radius);
                self.add_vertex(place, normal, material, color, [f64::from(k) * 0.2, v])
            });
            if let Some(previous) = previous {
                self.add_quad([previous[0], pair[0], pair[1], previous[1]]);
            }
            previous = Some(pair);
        }
        self
    }

    /// Плавная труба по сечениям: x, y, z, радиус и, если нужно, второй радиус.
    pub fn tube<const SIZE: usize>(&mut self, sections: &[[f64; SIZE]], material: f64, color: Rgb, options: TubeOptions) -> &mut Self {
        const { assert!(SIZE == 4 || SIZE == 5, "у сечения трубы четыре или пять чисел") };
        let sections: Vec<Section> = sections.iter().map(|section| std::array::from_fn(|i| section[i.min(SIZE - 1)])).collect();
        if self.is_out_of_range {
            return self;
        }
        if !self.draws_far() {
            return self.smooth_tube(&sections, material, color, &options);
        }
        let first_vertex = self.vertex_count() as u32;
        self.mute(|mesh| {
            mesh.smooth_tube(&sections, material, color, &options);
        });
        self.add_far_tube(&sections, first_vertex, &options);
        self
    }

    fn smooth_tube(&mut self, sections: &[Section], material: f64, color: Rgb, options: &TubeOptions) -> &mut Self {
        let segments = options.segments.unwrap_or(10);
        let steps = options.steps.unwrap_or(3);
        let last = sections.len() - 1;
        let mut spline = Vec::with_capacity(last * steps as usize + 1);
        for i in 0..last {
            let (before, from, to, after) = (sections[i.saturating_sub(1)], sections[i], sections[i + 1], sections[last.min(i + 2)]);
            for step in 0..steps {
                let t = f64::from(step) / f64::from(steps);
                spline.push(std::array::from_fn(|axis| catmull_rom([before[axis], from[axis], to[axis], after[axis]], t)));
            }
        }
        spline.push(sections[last]);
        let (start, end) = (sections[0], sections[last]);
        let is_along_z = (end[2] - start[2]).abs() > length2(end[0] - start[0], end[1] - start[1]) * 1.3;
        let mut tube = Tube {
            builder: self,
            material,
            color,
            segments,
            u_step: options.u_repeats.map_or(0.2, |repeats| repeats / f64::from(segments)),
            reference: if options.starts_from_x || is_along_z { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] },
            v_distance: 0.0,
            previous: None,
        };
        for (index, &section) in spline.iter().enumerate() {
            let previous = spline[index.saturating_sub(1)];
            let next = spline[(spline.len() - 1).min(index + 1)];
            let tangent: [f64; 3] = std::array::from_fn(|axis| next[axis] - previous[axis]);
            let step_length = js::or(length3(tangent[0], tangent[1], tangent[2]), 1.0);
            let tangent = tangent.map(|component| component / step_length);
            if index == 0 && !options.open {
                tube.add_cap(section, tangent, -0.7, 0.05, -1.0);
                tube.add_cap(section, tangent, -0.45, 0.7, -0.35);
            }
            tube.add_ring(section, tangent, 0.0);
            tube.v_distance += step_length / 2.0;
            if index == spline.len() - 1 && !options.open {
                tube.add_cap(section, tangent, 0.45, 0.7, 0.35);
                tube.add_cap(section, tangent, 0.7, 0.05, 1.0);
            }
        }
        self
    }

    fn add_far_tube(&mut self, sections: &[Section], first_vertex: u32, options: &TubeOptions) {
        let segments = options.segments.unwrap_or(10);
        let ring_size = segments + 1;
        let ring_count = (self.vertex_count() as u32 - first_vertex) / ring_size;
        let (start, end) = (sections[0], sections[sections.len() - 1]);
        let span = length3(start[0] - end[0], start[1] - end[1], start[2] - end[2]);
        let max_radius = sections.iter().fold(0.0, |most, section| js::max(js::max(most, section[3]), section[4]));
        if js::max(span, max_radius * 2.0) < 1.6 || max_radius < 0.15 || ring_count < 2 {
            return;
        }
        let steps = options.steps.unwrap_or(3);
        let cap_rings = if options.open { 0 } else { 2 };
        let mut rings: Vec<u32> = (0..sections.len() as u32).map(|i| (ring_count - 1).min(cap_rings + i * steps)).collect();
        if !options.open {
            rings.insert(0, 0);
            rings.push(ring_count - 1);
        }
        let far_segments = segments.min(6);
        let segment_at = |s: u32| js::round(f64::from(s * segments) / f64::from(far_segments)) as u32;
        for pair in rings.windows(2) {
            let (base, next_base) = (first_vertex + pair[0] * ring_size, first_vertex + pair[1] * ring_size);
            for s in 0..far_segments {
                let (from, to) = (segment_at(s), segment_at(s + 1));
                self.add_far_indices(&[base + from, next_base + from, next_base + to, base + from, next_base + to, base + to]);
            }
        }
    }

    /// Перила по точкам x и z. В игре обычно высота 1,05 и цвет 190, 192, 188.
    pub fn rail(&mut self, path: &[[f64; 2]], y: f64, rail_height: f64, color: Rgb) -> &mut Self {
        for pair in path.windows(2) {
            let ([x0, z0], [x1, z1]) = (pair[0], pair[1]);
            self.bar([x0, y + rail_height, z0], [x1, y + rail_height, z1], 0.035, RAIL_MATERIAL, color);
            self.bar([x0, y + rail_height * 0.5, z0], [x1, y + rail_height * 0.5, z1], 0.02, RAIL_MATERIAL, color);
            let posts = js::max(1.0, js::round(length2(x1 - x0, z1 - z0) / 2.2));
            for j in 0..posts as u32 {
                let j = f64::from(j);
                self.block(x0 + (x1 - x0) * j / posts, y, z0 + (z1 - z0) * j / posts, 0.05, rail_height, 0.05, RAIL_MATERIAL, color);
            }
        }
        self
    }
}

fn catmull_rom([p0, p1, p2, p3]: [f64; 4], t: f64) -> f64 {
    0.5 * (2.0 * p1 + (-p0 + p2) * t + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t * t + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t * t * t)
}
