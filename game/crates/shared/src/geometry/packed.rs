//! Упакованные сетки: как они лежат в буфере и как распаковываются.

/// Больше вершин в один кусок памятников не кладут.
pub const DRAWN_VERTEX_LIMIT: usize = 120_000;
/// Метров в единице упакованного места.
pub const DRAWN_UNIT_SIZE: f64 = 0.01;
/// Высота, от которой отсчитано упакованное место.
pub const DRAWN_ORIGIN_Y: f64 = 150.0;
pub const SIMPLIFY_TOLERANCES: [f64; 3] = [0.14, 0.5, 1.7];
/// Первые четыре байта файла, сжатого кусками.
pub const CHUNKED_MAGIC: u32 = 1_514_294_347;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PackedIndices {
    Short(Vec<u16>),
    Long(Vec<u32>),
}

/// Сетка в целых числах. Списков вершин столько, сколько детальностей.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackedMesh {
    /// x, y, z, материал
    pub positions: Vec<i16>,
    pub normals: Vec<i8>,
    pub colors: Vec<u8>,
    pub uvs: Vec<i16>,
    pub indices: Vec<PackedIndices>,
}

/// Столбец упакованной сетки.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MeshColumn {
    /// Всего чисел.
    pub length: usize,
    /// Чисел на вершину.
    pub stride: usize,
    /// Байтов в числе.
    pub number_size: usize,
}

/// Столбцы по порядку в буфере. Первое из `counts` это вершины, дальше длины списков вершин.
pub fn mesh_column_layout(counts: &[usize]) -> Vec<MeshColumn> {
    let column = |length, stride, number_size| MeshColumn { length, stride, number_size };
    let vertices = counts[0];
    let index_size = if vertices < 65536 { 2 } else { 4 };
    let mut columns = vec![column(vertices * 4, 4, 2), column(vertices * 4, 4, 1), column(vertices * 4, 4, 1), column(vertices * 2, 2, 2)];
    columns.extend(counts[1..].iter().map(|&length| column(length, 1, index_size)));
    columns
}

/// Разбирает буфер на столбцы. Короткий буфер ничего не даёт.
pub fn view_mesh_buffer(counts: &[usize], buffer: &[u8]) -> Option<PackedMesh> {
    let mut rest = buffer;
    let columns: Vec<&[u8]> = mesh_column_layout(counts)
        .iter()
        .map(|column| {
            let (bytes, after) = rest.split_at_checked(column.length * column.number_size)?;
            rest = after;
            Some(bytes)
        })
        .collect::<Option<_>>()?;
    let indices = columns[4..].iter().map(|bytes| match counts[0] < 65536 {
        true => PackedIndices::Short(pairs(bytes).map(u16::from_le_bytes).collect()),
        false => PackedIndices::Long(bytes.as_chunks().0.iter().copied().map(u32::from_le_bytes).collect()),
    });
    Some(PackedMesh {
        positions: pairs(columns[0]).map(i16::from_le_bytes).collect(),
        normals: columns[1].iter().map(|&byte| i8::from_le_bytes([byte])).collect(),
        colors: columns[2].to_vec(),
        uvs: pairs(columns[3]).map(i16::from_le_bytes).collect(),
        indices: indices.collect(),
    })
}

fn pairs(bytes: &[u8]) -> impl Iterator<Item = [u8; 2]> {
    bytes.as_chunks().0.iter().copied()
}

/// Сжатые байты испорчены.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InflateError;

impl std::fmt::Display for InflateError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("сжатые данные испорчены")
    }
}

impl std::error::Error for InflateError {}

/// Распаковывает `deflate-raw`.
pub fn inflate(bytes: &[u8]) -> Result<Vec<u8>, InflateError> {
    miniz_oxide::inflate::decompress_to_vec(bytes).map_err(|_| InflateError)
}
