use indexmap::IndexSet;
use shared::geometry::Rgb;
use shared::js::{int32, max, min, round, to_i8, to_i16, to_u8};

/// Во сколько раз числа в сетке больше метров и где у неё начало.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Grain {
    /// Дома, земля и мосты: шаг 5 см.
    Tile,
    /// Улица вблизи: шаг 1 см, начало в середине плитки.
    Street,
}

/// Кусок стены: по нему игра рисует фасад. Смысл `details` зависит от `style`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wall {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub low: f64,
    pub high: f64,
    pub arch: f64,
    pub building: u16,
    pub color: [u8; 3],
    pub style: f64,
    pub flags: f64,
    /// Случайное число дома, 0..255.
    pub roll: f64,
    pub details: [f64; 2],
}

/// Готовая сетка плитки.
#[derive(Clone, Debug, Default, PartialEq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct TileMesh {
    /// По четыре числа на точку: место и материал.
    pub positions: Vec<i16>,
    /// По четыре числа на точку, последнее ноль.
    pub normals: Vec<i8>,
    /// Цвет и четвёртое число, его смысл у каждого материала свой.
    pub colors: Vec<u8>,
    pub uvs: Vec<i16>,
    pub indices: Vec<u32>,
    /// Только у сетки улицы.
    pub split: Option<StreetSplit>,
}

impl TileMesh {
    pub fn vertex_count(&self) -> usize {
        self.positions.len() / 4
    }

    /// Номера точек влезают в `u16`.
    pub fn has_short_indices(&self) -> bool {
        self.vertex_count() <= 65535
    }
}

/// Сетка улицы поделена на шестнадцать частей, отдельно крупное и мелочи.
#[derive(Clone, Debug, PartialEq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct StreetSplit {
    /// Сколько номеров в крупном, дальше мелочи, которые вдали не рисуются.
    pub main_count: usize,
    /// Начала частей: семнадцать чисел для крупного, семнадцать для мелочей.
    pub block_starts: [u32; 34],
    pub top: f64,
}

/// До какого места собрана сетка: сюда её можно откатить.
#[derive(Clone, Copy, Debug)]
pub struct MeshMark {
    vertices: usize,
    main: usize,
    details: usize,
}

/// Собирает сетку плитки в целых числах. Вызовы в метрах от угла плитки, ось z смотрит на юг.
#[derive(Clone, Debug)]
pub struct TileMeshBuilder {
    grain: Grain,
    positions: Vec<i16>,
    normals: Vec<i8>,
    colors: Vec<u8>,
    uvs: Vec<i16>,
    pub indices: Vec<u32>,
    details: Vec<u32>,
    /// Стены домов. Их собирает только плитка города, у остальных `None`.
    pub walls: Option<Vec<Wall>>,
    /// Номер треугольника и его класс размера, если он не по размеру.
    pub size_classes: Vec<(usize, u8)>,
}

fn packed_uv(value: f64, scale: f64) -> i16 {
    to_i16(max(-32767.0, min(32767.0, value * scale)))
}

impl TileMeshBuilder {
    fn with_grain(grain: Grain) -> Self {
        Self {
            grain,
            positions: Vec::new(),
            normals: Vec::new(),
            colors: Vec::new(),
            uvs: Vec::new(),
            indices: Vec::new(),
            details: Vec::new(),
            walls: None,
            size_classes: Vec::new(),
        }
    }

    /// Сетка домов и земли.
    pub fn for_tile() -> Self {
        Self::with_grain(Grain::Tile)
    }

    /// Сетка улицы: точнее, с отдельным слоем мелочей.
    pub fn for_street() -> Self {
        Self::with_grain(Grain::Street)
    }

    pub fn vertex_count(&self) -> usize {
        self.positions.len() / 4
    }

    pub fn positions(&self) -> &[i16] {
        &self.positions
    }

    pub fn normals(&self) -> &[i8] {
        &self.normals
    }

    pub fn add_vertex(&mut self, at: [f64; 3], material: i16, normal: [f64; 3], color: Rgb, uv: [f64; 2]) -> u32 {
        self.add_vertex_with_alpha(at, material, normal, color, uv, 255.0)
    }

    pub fn add_vertex_with_alpha(
        &mut self,
        [x, y, z]: [f64; 3],
        material: i16,
        normal: [f64; 3],
        color: Rgb,
        uv: [f64; 2],
        alpha: f64,
    ) -> u32 {
        let (scale, at) = match self.grain {
            Grain::Tile => (20.0, [x, y, z]),
            Grain::Street => (100.0, [x - 250.0, y, z + 250.0]),
        };
        let index = self.vertex_count() as u32;
        let [x, y, z] = at.map(|v| to_i16(round(v * scale)));
        self.positions.extend([x, y, z, material]);
        let [nx, ny, nz] = normal.map(|v| to_i8(v * 127.0));
        self.normals.extend([nx, ny, nz, 0]);
        let [r, g, b] = color.map(to_u8);
        self.colors.extend([r, g, b, to_u8(alpha)]);
        self.uvs.extend(uv.map(|v| packed_uv(v, scale)));
        index
    }

    pub fn add_triangle(&mut self, a: u32, b: u32, c: u32) {
        self.indices.extend([a, b, c]);
    }

    pub fn add_quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.indices.extend([a, b, c, a, c, d]);
    }

    /// Повторяет последний четырёхугольник изнанкой наружу.
    pub fn repeat_last_quad_reversed(&mut self) {
        let start = self.indices.len() - 6;
        self.indices.extend_from_within(start..);
        self.indices[start + 6..].reverse();
    }

    /// Меняет четвёртое число цвета у вершин, добавленных после первых `first`.
    pub fn set_alpha_from(&mut self, first: usize, alpha: u8) {
        for color in self.colors[first * 4..].as_chunks_mut::<4>().0 {
            color[3] = alpha;
        }
    }

    /// Сливает вершины, у которых совпало всё: место, нормаль, цвет и развёртка.
    pub fn merge_equal_vertices(&mut self) {
        let (positions, normals, colors) =
            (self.positions.as_chunks::<4>().0, self.normals.as_chunks::<4>().0, self.colors.as_chunks::<4>().0);
        let mut vertices = IndexSet::new();
        let places: Vec<u32> = (0..positions.len())
            .map(|i| vertices.insert_full((positions[i], normals[i], colors[i], self.uvs.as_chunks::<2>().0[i])).0 as u32)
            .collect();
        for index in self.indices.iter_mut().chain(&mut self.details) {
            *index = places[*index as usize];
        }
        self.positions = vertices.iter().flat_map(|vertex| vertex.0).collect();
        self.normals = vertices.iter().flat_map(|vertex| vertex.1).collect();
        self.colors = vertices.iter().flat_map(|vertex| vertex.2).collect();
        self.uvs = vertices.iter().flat_map(|vertex| vertex.3).collect();
    }

    pub fn mark(&self) -> MeshMark {
        MeshMark { vertices: self.vertex_count(), main: self.indices.len(), details: self.details.len() }
    }

    /// Треугольники, добавленные после отметки: крупное и мелочи.
    pub fn triangles_since(&self, mark: MeshMark) -> [&[u32]; 2] {
        [&self.indices[mark.main..], &self.details[mark.details..]]
    }

    pub fn positions_since(&self, mark: MeshMark) -> &[i16] {
        &self.positions[mark.vertices * 4..]
    }

    /// Выбрасывает всё, что добавлено после отметки.
    pub fn rewind(&mut self, mark: MeshMark) {
        self.positions.truncate(mark.vertices * 4);
        self.uvs.truncate(mark.vertices * 2);
        self.normals.truncate(mark.vertices * 4);
        self.colors.truncate(mark.vertices * 4);
        self.indices.truncate(mark.main);
        self.details.truncate(mark.details);
    }

    /// Всё, что соберёт `draw`, пойдёт в мелочи.
    pub fn add_details(&mut self, draw: impl FnOnce(&mut Self)) {
        std::mem::swap(&mut self.indices, &mut self.details);
        draw(self);
        std::mem::swap(&mut self.indices, &mut self.details);
    }

    fn add_parts(&mut self, positions: &[i16], normals: &[i8], colors: &[u8], uvs: &[i16], indices: &[u32]) {
        let base = self.vertex_count() as u32;
        self.positions.extend_from_slice(positions);
        self.normals.extend_from_slice(normals);
        self.colors.extend_from_slice(colors);
        self.uvs.extend_from_slice(uvs);
        self.indices.extend(indices.iter().map(|index| index + base));
    }

    /// Приклеивает другую сетку в конец.
    pub fn join(&mut self, other: Self) {
        self.add_parts(&other.positions, &other.normals, &other.colors, &other.uvs, &other.indices);
    }

    pub fn add_mesh(&mut self, part: &TileMesh) {
        self.add_parts(&part.positions, &part.normals, &part.colors, &part.uvs, &part.indices);
    }

    /// `None`, если в сетке нет ни одного треугольника.
    pub fn finish(mut self) -> Option<TileMesh> {
        let main_count = self.indices.len();
        self.indices.append(&mut self.details);
        if self.indices.is_empty() {
            return None;
        }
        let split = (self.grain == Grain::Street).then(|| split_street(&self.positions, &mut self.indices, main_count));
        Some(TileMesh {
            positions: self.positions,
            normals: self.normals,
            colors: self.colors,
            uvs: self.uvs,
            indices: self.indices,
            split,
        })
    }
}

fn split_street(positions: &[i16], indices: &mut [u32], main_count: usize) -> StreetSplit {
    let quarter = |value: i16| int32((f64::from(value) / 100.0 + 250.0) / 125.0).clamp(0, 3) as usize;
    let mut blocks = Vec::with_capacity(indices.len() / 3);
    let mut block_starts = [0u32; 34];
    let mut highest = 0;
    for (number, triangle) in indices.as_chunks::<3>().0.iter().enumerate() {
        let vertex = triangle[0] as usize * 4;
        let block = quarter(positions[vertex + 2]) * 4 + quarter(positions[vertex]) + if number * 3 < main_count { 0 } else { 17 };
        blocks.push(block);
        block_starts[block + 1] += 3;
        highest = highest.max(positions[vertex + 1]);
    }
    block_starts[17] = main_count as u32;
    for i in (1..34).filter(|&i| i != 17) {
        block_starts[i] += block_starts[i - 1];
    }
    let mut cursors = block_starts;
    let source = indices.to_vec();
    for (triangle, &block) in source.as_chunks::<3>().0.iter().zip(&blocks) {
        let cursor = cursors[block] as usize;
        indices[cursor..cursor + 3].copy_from_slice(triangle);
        cursors[block] += 3;
    }
    StreetSplit { main_count, block_starts, top: f64::from(highest) / 100.0 }
}
