use std::f64::consts::PI;

use super::mesh::{BuiltMesh, Mesh, MeshSettings, Rgb};
use crate::js;
use crate::math::{length2, length3};

/// Пролёт решётки между двумя краями.
#[derive(Clone, Copy, Debug)]
pub struct LatticePanel {
    pub left_x: f64,
    pub right_x: f64,
    pub base_y: f64,
    pub z: f64,
    pub height: f64,
    pub pattern: u32,
    pub color: Rgb,
}

pub type LatticePanelDrawer = fn(&mut MeshBuilder, LatticePanel);

/// Сборщик сетки. Сначала [`at`](Self::at) ставит начало координат на карте, дальше фигуры кладут в местных метрах:
/// x вдоль, y вверх, z на зрителя. Методы возвращают сам сборщик, вызовы можно писать цепочкой.
#[derive(Clone, Debug, Default)]
pub struct MeshBuilder {
    pub mesh: Mesh,
    /// Отрезки препятствий на карте `[x0, y0, x1, y1]`.
    pub solids: Vec<[f64; 4]>,
    pub origin_x: f64,
    pub origin_y: f64,
    /// Поворот в радианах.
    pub angle: f64,
    pub cos_angle: f64,
    pub sin_angle: f64,
    /// Место вне круга `near`: фигуры молча пропускаются.
    pub is_out_of_range: bool,
    /// Фигуры не попадают в дальнюю сетку.
    pub is_muted: bool,
    /// Мелкие четырёхугольники из дальней сетки не выбрасываются.
    pub keeps_small_quads: bool,
    /// Решётка ограды, её ставят перед сборкой деталей.
    pub lattice_panel: Option<LatticePanelDrawer>,
    settings: MeshSettings,
    parts: Vec<Mesh>,
}

impl MeshBuilder {
    pub fn new() -> Self {
        Self::with_settings(MeshSettings::default())
    }

    pub fn with_settings(settings: MeshSettings) -> Self {
        Self { mesh: empty_mesh(&settings), cos_angle: 1.0, settings, ..Self::default() }
    }

    pub fn settings(&self) -> &MeshSettings {
        &self.settings
    }

    /// Переносит начало координат в точку карты и поворачивает оси.
    pub fn at(&mut self, x: f64, y: f64, degrees: f64) -> &mut Self {
        if self.settings.vertex_limit.is_some_and(|limit| self.vertex_count() > limit) {
            let full = std::mem::replace(&mut self.mesh, empty_mesh(&self.settings));
            self.parts.push(full);
        }
        let is_placed = x != 0.0 || y != 0.0;
        self.is_out_of_range =
            self.settings.near.is_some_and(|[near_x, near_y, radius]| is_placed && length2(x - near_x, y - near_y) > radius);
        self.origin_x = x;
        self.origin_y = y;
        self.turn_to(degrees * PI / 180.0)
    }

    /// Поворачивает оси вокруг текущего начала, угол в радианах.
    pub fn turn_to(&mut self, angle: f64) -> &mut Self {
        self.angle = angle;
        self.cos_angle = js::cos(angle);
        self.sin_angle = js::sin(angle);
        self
    }

    /// Местная точка в координатах сцены: x и z.
    pub fn to_scene(&self, x: f64, z: f64) -> [f64; 2] {
        [self.origin_x + x * self.cos_angle + z * self.sin_angle, -self.origin_y - x * self.sin_angle + z * self.cos_angle]
    }

    pub fn vertex_count(&self) -> usize {
        self.mesh.vertex_count()
    }

    /// Строится ли сейчас и дальняя сетка: тогда фигуры решают, что в неё положить.
    pub fn draws_far(&self) -> bool {
        self.mesh.far_indices.is_some() && !self.is_muted
    }

    /// Номер новой вершины. Вне круга ничего не кладёт и отвечает нулём.
    pub fn add_vertex(&mut self, position: [f64; 3], normal: [f64; 3], material: f64, color: Rgb, uv: [f64; 2]) -> u32 {
        self.add_vertex_with_alpha(position, normal, material, color, uv, 255.0)
    }

    pub fn add_vertex_with_alpha(
        &mut self,
        [x, y, z]: [f64; 3],
        [nx, ny, nz]: [f64; 3],
        material: f64,
        color: Rgb,
        uv: [f64; 2],
        alpha: f64,
    ) -> u32 {
        if self.is_out_of_range {
            return 0;
        }
        let (cos, sin) = (self.cos_angle, self.sin_angle);
        let length = js::or(length3(nx, ny, nz), 1.0);
        let place = [self.origin_x + x * cos + z * sin, y, -self.origin_y - x * sin + z * cos, material];
        let normal = [(nx * cos + nz * sin) / length * 127.0, ny / length * 127.0, (-nx * sin + nz * cos) / length * 127.0, 0.0];
        let vertex = self.vertex_count() as u32;
        self.mesh.positions.extend(place.map(|value| value as f32));
        self.mesh.normals.extend(normal.map(js::to_i8));
        self.mesh.colors.extend([color[0], color[1], color[2], alpha].map(js::to_u8));
        self.mesh.uvs.extend(uv.map(|value| value as f32));
        vertex
    }

    /// Треугольники тройками вершин.
    pub fn add_indices(&mut self, indices: &[u32]) {
        if self.is_out_of_range {
            return;
        }
        if !self.is_muted {
            self.add_far_indices(indices);
        }
        self.mesh.indices.extend_from_slice(indices);
    }

    /// Треугольники только в дальнюю сетку.
    pub fn add_far_indices(&mut self, indices: &[u32]) {
        if let Some(far) = &mut self.mesh.far_indices {
            far.extend_from_slice(indices);
        }
    }

    /// Веер треугольников вокруг первой вершины.
    pub fn add_fan(&mut self, vertices: &[u32]) {
        for pair in vertices.get(1..).unwrap_or_default().windows(2) {
            self.add_indices(&[vertices[0], pair[0], pair[1]]);
        }
    }

    pub fn add_quad(&mut self, [a, b, c, d]: [u32; 4]) {
        let was_muted = self.is_muted;
        if self.draws_far() && !self.keeps_small_quads && !self.is_out_of_range {
            self.is_muted = js::max(self.edge_length(a, b), self.edge_length(b, c)) < 0.5;
        }
        self.add_indices(&[a, b, c, a, c, d]);
        self.is_muted = was_muted;
    }

    fn edge_length(&self, from: u32, to: u32) -> f64 {
        let (from, to) = (self.mesh.position(from as usize), self.mesh.position(to as usize));
        let [dx, dy, dz] = [0, 1, 2].map(|axis| f64::from(from[axis]) - f64::from(to[axis]));
        length3(dx, dy, dz)
    }

    /// Строит так, чтобы в дальнюю сетку не попало.
    pub fn mute(&mut self, build: impl FnOnce(&mut Self)) -> &mut Self {
        let was_muted = self.is_muted;
        self.is_muted = true;
        build(self);
        self.is_muted = was_muted;
        self
    }

    /// Строит в местных осях другой точки и возвращает начало на место: угол `turn` в радианах.
    pub fn placed(&mut self, x: f64, z: f64, turn: f64, build: impl FnOnce(&mut Self)) -> &mut Self {
        let saved = (self.origin_x, self.origin_y, self.angle, self.cos_angle, self.sin_angle);
        let [scene_x, scene_z] = self.to_scene(x, z);
        self.origin_x = scene_x;
        self.origin_y = -scene_z;
        self.turn_to(self.angle - turn);
        build(self);
        (self.origin_x, self.origin_y, self.angle, self.cos_angle, self.sin_angle) = saved;
        self
    }

    /// Прямоугольное препятствие, середина в точке.
    pub fn solid(&mut self, x: f64, y: f64, width: f64, depth: f64) -> &mut Self {
        let corners = [(-width / 2.0, -depth / 2.0), (width / 2.0, -depth / 2.0), (width / 2.0, depth / 2.0), (-width / 2.0, depth / 2.0)]
            .map(|(dx, dy)| self.to_scene(x + dx, y + dy));
        for i in 0..4 {
            self.add_wall(corners[i], corners[(i + 1) % 4]);
        }
        self
    }

    /// Круглое препятствие.
    pub fn round(&mut self, x: f64, y: f64, radius: f64) -> &mut Self {
        let points: [[f64; 2]; 13] = std::array::from_fn(|i| {
            let angle = i as f64 * PI / 6.0;
            self.to_scene(x + js::cos(angle) * radius, y + js::sin(angle) * radius)
        });
        for pair in points.windows(2) {
            self.add_wall(pair[0], pair[1]);
        }
        self
    }

    fn add_wall(&mut self, from: [f64; 2], to: [f64; 2]) {
        self.solids.push([from[0], -from[1], to[0], -to[1]]);
    }

    /// Всё построенное. Последний кусок есть всегда, даже пустой.
    pub fn finish(mut self) -> BuiltMesh {
        self.parts.push(self.mesh);
        BuiltMesh { parts: self.parts, solids: self.solids }
    }
}

fn empty_mesh(settings: &MeshSettings) -> Mesh {
    Mesh { far_indices: settings.far_detail.map(|_| Vec::new()), ..Mesh::default() }
}
