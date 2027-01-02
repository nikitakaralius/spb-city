//! Общая сетка предметов и птиц: у каждого свой слот со своей матрицей, спрятанные выпадают из индексов.

use std::ops::Range;

use shared::geometry::PropMesh;
use shared::js;
use shared::math::Vec3;

/// Дальше этого от начала координат дробей в матрицах уже не хватает.
const MAX_OFFSET: f64 = 300.0;

/// Вершины всех слотов подряд.
#[derive(Clone, Debug, Default)]
pub struct SlotVertices {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub colors: Vec<f32>,
    /// По три числа: номер слота дважды и вес.
    pub bones: Vec<f32>,
}

/// Сетка без видеокарты: вершины не меняются, меняются матрицы и список видимых треугольников.
#[derive(Clone, Debug)]
pub struct SlotMesh {
    pub vertices: SlotVertices,
    all_indices: Vec<u16>,
    ranges: Vec<Range<usize>>,
    is_visible: Vec<bool>,
    /// Матрица слота: 16 чисел по столбцам.
    pub matrices: Vec<f32>,
    /// Треугольники видимых слотов.
    pub indices: Vec<u16>,
    /// Где в сцене начало координат сетки, по x и z.
    pub origin: [f64; 2],
    /// Матрицы изменились после последнего `take_changes`.
    has_moved: bool,
    needs_reindex: bool,
    is_reindexed: bool,
}

/// Что залить на видеокарту.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SlotChanges {
    pub matrices: bool,
    pub indices: bool,
}

impl SlotMesh {
    /// Нулевой слот пустой.
    pub(super) fn new() -> Self {
        Self {
            vertices: SlotVertices::default(),
            all_indices: Vec::new(),
            ranges: vec![Range::default()],
            is_visible: vec![false],
            matrices: vec![0.0; 16],
            indices: Vec::new(),
            origin: [0.0; 2],
            has_moved: true,
            needs_reindex: true,
            is_reindexed: false,
        }
    }

    /// Новый слот с этой моделью.
    pub(super) fn append(&mut self, mesh: &PropMesh) -> usize {
        let slot = self.ranges.len();
        let first_vertex = self.vertex_count();
        let vertices = &mut self.vertices;
        vertices.positions.extend(mesh.positions.as_flattened().iter().map(|&v| v as f32));
        vertices.normals.extend(mesh.normals.as_flattened().iter().map(|&v| v as f32));
        vertices.colors.extend(mesh.colors.as_flattened().iter().map(|&v| v as f32));
        vertices.bones.extend(mesh.positions.iter().flat_map(|_| [slot as f32, slot as f32, 0.0]));
        let first_index = self.all_indices.len();
        self.all_indices.extend(mesh.indices.iter().map(|&index| (index as usize + first_vertex) as u16));
        assert!(self.vertex_count() <= 65535, "предметы: больше 65535 вершин");
        self.ranges.push(first_index..self.all_indices.len());
        self.is_visible.push(false);
        self.matrices.extend([0.0; 16]);
        slot
    }

    pub fn vertex_count(&self) -> usize {
        self.vertices.positions.len() / 3
    }

    pub fn slot_count(&self) -> usize {
        self.ranges.len()
    }

    pub fn triangle_count(&self) -> usize {
        self.all_indices.len() / 3
    }

    /// Ставит слот: поворот по строкам и место в сцене.
    pub fn set(&mut self, slot: usize, r: &[f64; 9], place: Vec3) {
        let [origin_x, origin_z] = self.origin;
        let columns = [r[0], r[3], r[6], 0.0, r[1], r[4], r[7], 0.0, r[2], r[5], r[8], 0.0];
        let matrix = &mut self.matrices[slot * 16..slot * 16 + 16];
        for (to, from) in matrix.iter_mut().zip(columns.into_iter().chain([place.x - origin_x, place.y, place.z - origin_z, 1.0])) {
            *to = from as f32;
        }
        self.has_moved = true;
        if !self.is_visible[slot] {
            self.is_visible[slot] = true;
            self.needs_reindex = true;
        }
    }

    pub fn hide(&mut self, slot: usize) {
        if self.is_visible[slot] {
            self.is_visible[slot] = false;
            self.needs_reindex = true;
            self.matrices[slot * 16 + 15] = 0.0;
        }
    }

    pub fn is_visible(&self, slot: usize) -> bool {
        self.is_visible[slot]
    }

    /// Переносит начало координат к игроку, когда он ушёл далеко.
    pub(super) fn move_origin_to(&mut self, x: f64, z: f64) {
        if (x - self.origin[0]).abs() <= MAX_OFFSET && (z - self.origin[1]).abs() <= MAX_OFFSET {
            return;
        }
        let origin = [js::round(x), js::round(z)];
        for matrix in self.matrices.as_chunks_mut::<16>().0.iter_mut().filter(|matrix| matrix[15] != 0.0) {
            matrix[12] = (f64::from(matrix[12]) + (self.origin[0] - origin[0])) as f32;
            matrix[14] = (f64::from(matrix[14]) + (self.origin[1] - origin[1])) as f32;
        }
        self.origin = origin;
        self.has_moved = true;
    }

    /// Собирает треугольники видимых слотов заново, если слоты появились или пропали.
    pub(super) fn reindex(&mut self) {
        if !self.needs_reindex {
            return;
        }
        self.needs_reindex = false;
        self.is_reindexed = true;
        self.indices.clear();
        for (range, _) in self.ranges.iter().zip(&self.is_visible).filter(|(_, is_visible)| **is_visible) {
            self.indices.extend_from_slice(&self.all_indices[range.clone()]);
        }
    }

    /// Что изменилось с прошлого вопроса.
    pub fn take_changes(&mut self) -> SlotChanges {
        SlotChanges { matrices: std::mem::take(&mut self.has_moved), indices: std::mem::take(&mut self.is_reindexed) }
    }
}
