/// Цвет: красный, зелёный, синий от 0 до 255. Дробные и чужие числа заворачиваются при записи, как в JS.
pub type Rgb = [f64; 3];

/// Готовая сетка. У вершины четыре числа места (четвёртое это материал), нормаль, цвет с долей прозрачности и место на рисунке.
#[derive(Clone, Debug, Default, PartialEq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct Mesh {
    /// x, y, z, материал
    pub positions: Vec<f32>,
    /// x, y, z от -127 до 127 и ноль
    pub normals: Vec<i8>,
    /// r, g, b, a
    pub colors: Vec<u8>,
    /// u, v
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    /// Упрощённая сетка на тех же вершинах, если её просили.
    pub far_indices: Option<Vec<u32>>,
}

impl Mesh {
    pub fn vertex_count(&self) -> usize {
        self.uvs.len() / 2
    }

    /// Место вершины: x, y, z.
    pub fn position(&self, vertex: usize) -> [f32; 3] {
        let offset = vertex * 4;
        [self.positions[offset], self.positions[offset + 1], self.positions[offset + 2]]
    }

    pub fn material(&self, vertex: usize) -> f32 {
        self.positions[vertex * 4 + 3]
    }
}

/// Как строить: целиком или рядом с игроком, с дальней сеткой или без.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MeshSettings {
    /// Строить только в круге: x, y, радиус.
    pub near: Option<[f64; 3]>,
    /// Насколько упрощать дальнюю сетку. Без числа она не строится.
    pub far_detail: Option<f64>,
    /// Когда вершин больше, следующее место начинает новый кусок.
    pub vertex_limit: Option<usize>,
}

/// Что вышло из сборщика: куски сетки по порядку и стены для столкновений `[x0, y0, x1, y1]`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BuiltMesh {
    pub parts: Vec<Mesh>,
    pub solids: Vec<[f64; 4]>,
}
