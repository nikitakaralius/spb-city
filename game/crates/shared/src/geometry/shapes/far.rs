use crate::geometry::{MeshBuilder, Rgb};
use crate::js;

impl MeshBuilder {
    /// Ставит вместо сложной фигуры, начатой с этой вершины, сужающийся кверху ящик для дальней сетки.
    pub fn add_far_box(&mut self, first_vertex: usize) {
        if !self.draws_far() || self.is_out_of_range || self.vertex_count() <= first_vertex {
            return;
        }
        let mut min = [1e9; 3];
        let mut max = [-1e9; 3];
        for place in self.mesh.positions[first_vertex * 4..].as_chunks::<4>().0 {
            for axis in 0..3 {
                min[axis] = js::min(min[axis], f64::from(place[axis]));
                max[axis] = js::max(max[axis], f64::from(place[axis]));
            }
        }
        let [min_x, min_y, min_z] = min;
        let [max_x, max_y, max_z] = max;
        if js::max(js::max(max_x - min_x, max_y - min_y), max_z - min_z) < 1.6 {
            return;
        }
        let material = f64::from(self.mesh.material(first_vertex));
        let color: Rgb = std::array::from_fn(|i| f64::from(self.mesh.colors[first_vertex * 4 + i]));
        let (cos, sin) = (self.cos_angle, self.sin_angle);
        let to_local = |x: f64, z: f64| (x * cos - z * sin, x * sin + z * cos);
        let (half_x, half_z) = ((max_x - min_x) * 0.32, (max_z - min_z) * 0.32);
        let (local_x, local_z) = to_local((min_x + max_x) / 2.0 - self.origin_x, (min_z + max_z) / 2.0 + self.origin_y);
        let mut corner = |sign_x: f64, sign_z: f64, is_top: bool, face: [f64; 3]| {
            let taper = if is_top { 0.7 } else { 1.0 };
            let (shift_x, shift_z) = to_local(sign_x * half_x * taper, sign_z * half_z * taper);
            let (normal_x, normal_z) = to_local(face[0], face[2]);
            let y = if is_top { max_y - (max_y - min_y) * 0.04 } else { min_y };
            let uv = [0.0, f64::from(u8::from(is_top))];
            self.add_vertex([local_x + shift_x, y, local_z + shift_z], [normal_x, face[1], normal_z], material, color, uv)
        };
        let mut quads = Vec::with_capacity(5);
        for [ax, az, bx, bz] in [[-1.0, 1.0, 1.0, 1.0], [1.0, 1.0, 1.0, -1.0], [1.0, -1.0, -1.0, -1.0], [-1.0, -1.0, -1.0, 1.0]] {
            let face = [(ax + bx) / 2.0, 0.0, (az + bz) / 2.0];
            quads.push([corner(ax, az, false, face), corner(bx, bz, false, face), corner(bx, bz, true, face), corner(ax, az, true, face)]);
        }
        quads.push([(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].map(|(x, z)| corner(x, z, true, [0.0, 1.0, 0.0])));
        for [a, b, c, d] in quads {
            self.add_far_indices(&[a, b, c, a, c, d]);
        }
    }
}
