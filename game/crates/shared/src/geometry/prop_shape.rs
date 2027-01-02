use crate::js;
use crate::math::length3;

/// Сетка мелкого предмета: бруски, тела вращения и оболочки. Цвет это три доли и блеск.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PropMesh {
    pub positions: Vec<[f64; 3]>,
    pub normals: Vec<[f64; 3]>,
    pub colors: Vec<[f64; 4]>,
    pub indices: Vec<u32>,
}

/// Оболочка по кольцам точек, колец одинаковой длины.
#[derive(Clone, Copy, Debug)]
pub struct Loft<'a, Ring> {
    pub rings: &'a [Ring],
    pub color: [f64; 4],
    pub with_caps: bool,
}

impl PropMesh {
    /// Номер новой вершины.
    pub fn add_vertex(&mut self, position: [f64; 3], normal: [f64; 3], color: [f64; 4]) -> u32 {
        self.positions.push(position);
        self.normals.push(normal);
        self.colors.push(color);
        self.positions.len() as u32 - 1
    }

    pub fn add_quad(&mut self, [a, b, c, d]: [u32; 4]) {
        self.indices.extend([a, b, c, a, c, d]);
    }

    /// Веер треугольников вокруг первой вершины.
    pub fn add_fan(&mut self, vertices: &[u32]) {
        for pair in vertices.get(1..).unwrap_or_default().windows(2) {
            self.indices.extend([vertices[0], pair[0], pair[1]]);
        }
    }

    /// Брусок без дна: середина низа, ширина, высота, глубина.
    pub fn block(&mut self, base: [f64; 3], size: [f64; 3], color: [f64; 4]) {
        self.tapered_block(base, size, color, [1.0, 1.0]);
    }

    /// Брусок, у которого верх сужен: доли глубины и ширины.
    pub fn tapered_block(
        &mut self,
        [x, y, z]: [f64; 3],
        [width, height, depth]: [f64; 3],
        color: [f64; 4],
        [top_depth, top_width]: [f64; 2],
    ) {
        const FACES: [([[f64; 3]; 4], [f64; 3]); 5] = [
            ([[-1.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0], [-1.0, 1.0, 1.0]], [0.0, 0.0, 1.0]),
            ([[1.0, 0.0, -1.0], [-1.0, 0.0, -1.0], [-1.0, 1.0, -1.0], [1.0, 1.0, -1.0]], [0.0, 0.0, -1.0]),
            ([[1.0, 0.0, 1.0], [1.0, 0.0, -1.0], [1.0, 1.0, -1.0], [1.0, 1.0, 1.0]], [1.0, 0.0, 0.0]),
            ([[-1.0, 0.0, -1.0], [-1.0, 0.0, 1.0], [-1.0, 1.0, 1.0], [-1.0, 1.0, -1.0]], [-1.0, 0.0, 0.0]),
            ([[-1.0, 1.0, 1.0], [1.0, 1.0, 1.0], [1.0, 1.0, -1.0], [-1.0, 1.0, -1.0]], [0.0, 1.0, 0.0]),
        ];
        let (half_width, half_depth) = (width / 2.0, depth / 2.0);
        for (corners, normal) in FACES {
            let quad = corners.map(|[cx, cy, cz]| {
                let (across, along) = if cy == 0.0 { (1.0, 1.0) } else { (top_width, top_depth) };
                self.add_vertex([x + cx * half_width * across, y + cy * height, z + cz * half_depth * along], normal, color)
            });
            self.add_quad(quad);
        }
    }

    /// Тело вращения по профилю: радиус и высота. Обычно 8 граней и масштаб 1 по x и z.
    pub fn cylinder(&mut self, [x, y, z]: [f64; 3], profile: &[[f64; 2]], color: [f64; 4], segments: u32, [scale_x, scale_z]: [f64; 2]) {
        let mut previous: Option<Vec<u32>> = None;
        for (i, &[radius, height]) in profile.iter().enumerate() {
            let before = profile[i.saturating_sub(1)];
            let after = profile[(profile.len() - 1).min(i + 1)];
            let rise = after[1] - before[1];
            let drop = before[0] - after[0];
            let slope = js::or(crate::math::length2(rise, drop), 1.0);
            let ring: Vec<u32> = (0..=segments)
                .map(|segment| {
                    let angle = f64::from(segment) / f64::from(segments) * 6.2832;
                    let (cos, sin) = (js::cos(angle), js::sin(angle));
                    let place = [x + cos * radius * scale_x, y + height, z + sin * radius * scale_z];
                    self.add_vertex(place, [cos * rise / slope, drop / slope, sin * rise / slope], color)
                })
                .collect();
            if let Some(previous) = previous {
                for s in 0..segments as usize {
                    self.add_quad([previous[s], previous[s + 1], ring[s + 1], ring[s]]);
                }
            }
            previous = Some(ring);
        }
    }

    /// Нормали оболочки гладкие и смотрят наружу при любом порядке точек.
    pub fn loft<Ring: AsRef<[[f64; 3]]>>(&mut self, Loft { rings, color, with_caps }: Loft<Ring>) {
        let first_vertex = self.positions.len();
        let ring_size = rings[0].as_ref().len();
        let mut center = [0.0; 3];
        for ring in rings {
            for &point in &ring.as_ref()[..ring_size] {
                self.add_vertex(point, [0.0; 3], color);
            }
            for point in ring.as_ref() {
                center = std::array::from_fn(|axis| center[axis] + point[axis]);
            }
        }
        let vertex_count = rings.len() * ring_size;
        let center = center.map(|sum| sum / vertex_count as f64);
        let mut sums = vec![[0.0; 3]; vertex_count];
        let mut orientation = 0.0;
        for ring in 0..rings.len() - 1 {
            for point in 0..ring_size {
                let next = (point + 1) % ring_size;
                let (low, high) = (ring * ring_size, (ring + 1) * ring_size);
                for triangle in [[low + point, low + next, high + next], [low + point, high + next, high + point]] {
                    let [a, b, c] = triangle.map(|vertex| self.positions[first_vertex + vertex]);
                    let u: [f64; 3] = std::array::from_fn(|axis| b[axis] - a[axis]);
                    let v: [f64; 3] = std::array::from_fn(|axis| c[axis] - a[axis]);
                    let normal = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
                    orientation += normal[0] * (a[0] - center[0]) + normal[1] * (a[1] - center[1]) + normal[2] * (a[2] - center[2]);
                    for vertex in triangle {
                        sums[vertex] = std::array::from_fn(|axis| sums[vertex][axis] + normal[axis]);
                    }
                    self.indices.extend(triangle.map(|vertex| (first_vertex + vertex) as u32));
                }
            }
        }
        let orientation = js::or(js::sign(orientation), 1.0);
        for (normal, sum) in self.normals[first_vertex..].iter_mut().zip(sums) {
            let length = js::or(length3(sum[0], sum[1], sum[2]), 1.0);
            *normal = sum.map(|component| component / length * orientation);
        }
        if with_caps {
            for (ring, normal_z) in [(&rings[0], -1.0), (&rings[rings.len() - 1], 1.0)] {
                let cap: Vec<u32> = ring.as_ref().iter().map(|&point| self.add_vertex(point, [0.0, 0.0, normal_z], color)).collect();
                self.add_fan(&cap[..ring_size]);
            }
        }
    }
}
