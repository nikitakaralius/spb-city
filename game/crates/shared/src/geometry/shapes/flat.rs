use crate::geometry::{MeshBuilder, Rgb};
use crate::js;
use crate::math::length3;

const ROOF_MATERIAL: f64 = 3.0;
const ROOF_COLOR: Rgb = [120.0, 124.0, 122.0];

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn edge(from: [f64; 3], to: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|axis| to[axis] - from[axis])
}

impl MeshBuilder {
    /// Брусок: середина низа, ширина, высота, глубина.
    #[allow(clippy::too_many_arguments)]
    pub fn block(&mut self, x: f64, y: f64, z: f64, width: f64, height: f64, depth: f64, material: f64, color: Rgb) -> &mut Self {
        self.block_with_alpha(x, y, z, width, height, depth, material, color, 255.0)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn block_with_alpha(
        &mut self,
        x: f64,
        y: f64,
        z: f64,
        width: f64,
        height: f64,
        depth: f64,
        material: f64,
        color: Rgb,
        alpha: f64,
    ) -> &mut Self {
        if self.is_out_of_range {
            return self;
        }
        if self.draws_far() && self.is_tiny(width, height, depth) {
            return self.mute(|mesh| {
                mesh.block_with_alpha(x, y, z, width, height, depth, material, color, alpha);
            });
        }
        let half_width = width / 2.0;
        let half_depth = depth / 2.0;
        for (nx, nz, side) in [(0.0, 1.0, width), (0.0, -1.0, width), (1.0, 0.0, depth), (-1.0, 0.0, depth)] {
            let half_side = side / 2.0;
            let (tangent_x, tangent_z): (f64, f64) = (nz, -nx);
            let quad = [(-1.0, 0.0), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)].map(|(along, up)| {
                let place = [
                    x + nx * half_width + tangent_x * along * half_side,
                    y + up * height,
                    z + nz * half_depth + tangent_z * along * half_side,
                ];
                self.add_vertex_with_alpha(place, [nx, 0.0, nz], material, color, [(along + 1.0) * half_side, up * height], alpha)
            });
            self.add_quad(quad);
        }
        let mut lid = |y: f64, normal_y: f64, signs: [(f64, f64); 4]| {
            let quad = signs.map(|(sign_x, sign_z)| {
                let (dx, dz) = (sign_x * half_width, sign_z * half_depth);
                self.add_vertex_with_alpha([x + dx, y, z + dz], [0.0, normal_y, 0.0], material, color, [dx, dz], alpha)
            });
            self.add_quad(quad);
        };
        lid(y + height, 1.0, [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)]);
        if y > 1.5 && width > 1.2 && depth > 1.2 {
            lid(y, -1.0, [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]);
        }
        self
    }

    /// Мелочь, которой издалека не видно.
    fn is_tiny(&self, width: f64, height: f64, depth: f64) -> bool {
        let detail = self.settings().far_detail.unwrap_or(0.0);
        let largest = js::max(js::max(width, height), depth);
        let smallest = js::min(js::min(width, height), depth);
        let middle = width + height + depth - largest - smallest;
        largest < 1.2 * detail || (middle < 0.35 * detail && largest < 5.0 * detail) || (middle < 0.16 * detail && largest < 20.0)
    }

    /// Двускатная крыша с фронтонами. Поворот `turn` в радианах.
    #[allow(clippy::too_many_arguments)]
    pub fn pediment(
        &mut self,
        x: f64,
        y: f64,
        z: f64,
        width: f64,
        rise: f64,
        depth: f64,
        material: f64,
        color: Rgb,
        turn: f64,
    ) -> &mut Self {
        if self.draws_far() && width < 2.5 && !self.is_out_of_range {
            return self.mute(|mesh| {
                mesh.pediment(x, y, z, width, rise, depth, material, color, turn);
            });
        }
        let (cos, sin) = (js::cos(turn), js::sin(turn));
        let place = |a: f64, b: f64| (x + a * cos + b * sin, z - a * sin + b * cos);
        let rotate = |a: f64, b: f64| (a * cos + b * sin, -a * sin + b * cos);
        for side in [1.0, -1.0] {
            let (normal_x, normal_z) = rotate(0.0, side);
            let triangle = [(-width / 2.0, 0.0), (width / 2.0, 0.0), (0.0, rise)].map(|(dx, dy)| {
                let (px, pz) = place(dx, side * depth / 2.0);
                self.add_vertex([px, y + dy, pz], [normal_x, 0.0, normal_z], material, color, [dx, dy])
            });
            self.add_indices(&triangle);
        }
        for side in [1.0, -1.0] {
            let (normal_x, normal_z) = rotate(side * rise, 0.0);
            let eave = side * width / 2.0;
            let slope = [(eave, 0.0, 1.0), (0.0, rise, 1.0), (0.0, rise, -1.0), (eave, 0.0, -1.0)].map(|(dx, dy, sign)| {
                let along = sign * depth / 2.0;
                let (px, pz) = place(dx * 1.03, along * 1.03);
                self.add_vertex([px, y + dy + 0.15, pz], [normal_x, width / 2.0, normal_z], ROOF_MATERIAL, ROOF_COLOR, [along, dy])
            });
            self.add_quad(slope);
        }
        self
    }

    /// Четырёхугольник по углам, лицом в сторону `outward`.
    pub fn face(&mut self, mut corners: [[f64; 3]; 4], outward: [f64; 3], material: f64, color: Rgb) -> &mut Self {
        if self.is_out_of_range {
            return self;
        }
        let edge_u = edge(corners[0], corners[1]);
        let edge_v = edge(corners[0], corners[3]);
        let normal = cross(edge_u, edge_v);
        let length = js::or(length3(normal[0], normal[1], normal[2]), 1.0);
        let mut normal = normal.map(|component| component / length);
        if normal[0] * outward[0] + normal[1] * outward[1] + normal[2] * outward[2] < 0.0 {
            corners = [corners[1], corners[0], corners[3], corners[2]];
            normal = normal.map(|component| -component);
        }
        let width = length3(edge_u[0], edge_u[1], edge_u[2]);
        let height = length3(edge_v[0], edge_v[1], edge_v[2]);
        let uvs = [[0.0, 0.0], [width, 0.0], [width, height], [0.0, height]];
        let quad = std::array::from_fn(|i| self.add_vertex(corners[i], normal, material, color, uvs[i]));
        self.add_quad(quad);
        self
    }

    /// Балка между двумя прямоугольными сечениями, без дна. Сечение: половины ширины и глубины.
    pub fn beam(&mut self, from: [f64; 3], to: [f64; 3], from_half: [f64; 2], to_half: [f64; 2], material: f64, color: Rgb) -> &mut Self {
        let section = |[x, y, z]: [f64; 3], [half_x, half_z]: [f64; 2]| {
            [[x - half_x, y, z - half_z], [x + half_x, y, z - half_z], [x + half_x, y, z + half_z], [x - half_x, y, z + half_z]]
        };
        let bottom = section(from, from_half);
        let top = section(to, to_half);
        let normals = [[0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]];
        for i in 0..4 {
            let next = (i + 1) % 4;
            self.face([bottom[i], bottom[next], top[next], top[i]], normals[i], material, color);
        }
        self.face(top, [0.0, 1.0, 0.0], material, color)
    }

    /// Плоскость, видная с обеих сторон.
    pub fn plate(&mut self, corners: [[f64; 3]; 4], material: f64, color: Rgb) -> &mut Self {
        let normal = cross(edge(corners[0], corners[1]), edge(corners[0], corners[3]));
        self.face(corners, normal, material, color).face(corners, normal.map(|component| -component), material, color)
    }
}
