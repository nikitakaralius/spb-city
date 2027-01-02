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

#[derive(Clone, Debug, PartialEq, Eq, wincode::SchemaRead, wincode::SchemaWrite)]
pub enum PackedIndices {
    Short(Vec<u16>),
    Long(Vec<u32>),
}

/// Сетка в целых числах. Списков вершин столько, сколько детальностей.
#[derive(Clone, Debug, PartialEq, Eq, wincode::SchemaRead, wincode::SchemaWrite)]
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

impl PackedMesh {
    /// Число вершин, дальше длины списков вершин.
    pub fn counts(&self) -> Vec<usize> {
        let lengths = self.indices.iter().map(|indices| match indices {
            PackedIndices::Short(indices) => indices.len(),
            PackedIndices::Long(indices) => indices.len(),
        });
        std::iter::once(self.normals.len() / 4).chain(lengths).collect()
    }

    /// Буфер, который разбирает [`view_mesh_buffer`].
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes: Vec<u8> = self.positions.iter().flat_map(|value| value.to_le_bytes()).collect();
        bytes.extend(self.normals.iter().flat_map(|value| value.to_le_bytes()));
        bytes.extend_from_slice(&self.colors);
        bytes.extend(self.uvs.iter().flat_map(|value| value.to_le_bytes()));
        for indices in &self.indices {
            match indices {
                PackedIndices::Short(indices) => bytes.extend(indices.iter().flat_map(|index| index.to_le_bytes())),
                PackedIndices::Long(indices) => bytes.extend(indices.iter().flat_map(|index| index.to_le_bytes())),
            }
        }
        bytes
    }
}

/// Сжатая сетка: в памяти держат её, пока памятник далеко.
#[derive(Clone, Debug, PartialEq, Eq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct CompressedMesh {
    counts: Vec<usize>,
    bytes: Vec<u8>,
}

impl CompressedMesh {
    pub fn new(mesh: &PackedMesh) -> Self {
        let counts = mesh.counts();
        let bytes = miniz_oxide::deflate::compress_to_vec(&shuffle_mesh_bytes(&counts, &mesh.to_bytes()), 6);
        Self { counts, bytes }
    }

    pub fn size(&self) -> usize {
        self.bytes.len()
    }

    pub fn unpack(&self) -> Result<PackedMesh, InflateError> {
        view_mesh_buffer(&self.counts, &unshuffle_mesh_bytes(&self.counts, &inflate(&self.bytes)?)?).ok_or(InflateError)
    }
}

/// Перед сжатием: вместо чисел разницы с прошлой вершиной, байты одного старшинства подряд.
pub fn shuffle_mesh_bytes(counts: &[usize], bytes: &[u8]) -> Vec<u8> {
    let mut shuffled = vec![0; bytes.len()];
    for plane in component_planes(counts) {
        let mut previous = 0;
        for row in 0..plane.rows {
            let value = plane.numbers(row).rev().fold(0, |value: u32, at| value << 8 | u32::from(bytes[at]));
            let delta = plane.fold_sign(value.wrapping_sub(previous));
            previous = value;
            for (at, byte) in plane.shuffled(row).zip(delta.to_le_bytes()) {
                shuffled[at] = byte;
            }
        }
    }
    shuffled
}

fn unshuffle_mesh_bytes(counts: &[usize], shuffled: &[u8]) -> Result<Vec<u8>, InflateError> {
    let length = mesh_column_layout(counts).iter().map(|column| column.length * column.number_size).sum();
    if shuffled.len() != length {
        return Err(InflateError);
    }
    let mut bytes = vec![0; length];
    for plane in component_planes(counts) {
        let mut value: u32 = 0;
        for row in 0..plane.rows {
            let delta = plane.shuffled(row).rev().fold(0, |delta: u32, at| delta << 8 | u32::from(shuffled[at]));
            value = value.wrapping_add(if plane.size == 1 { delta } else { delta >> 1 ^ (delta & 1).wrapping_neg() });
            for (at, byte) in plane.numbers(row).zip(value.to_le_bytes()) {
                bytes[at] = byte;
            }
        }
    }
    Ok(bytes)
}

/// Одна составляющая столбца, например все x.
struct ComponentPlane {
    start: usize,
    component: usize,
    stride: usize,
    rows: usize,
    size: usize,
}

impl ComponentPlane {
    /// Где лежат байты числа в обычном буфере.
    fn numbers(&self, row: usize) -> std::ops::Range<usize> {
        let first = self.start + (row * self.stride + self.component) * self.size;
        first..first + self.size
    }

    /// Где они лежат в переставленном.
    fn shuffled(&self, row: usize) -> impl DoubleEndedIterator<Item = usize> + ExactSizeIterator + use<> {
        let first = self.start + self.component * self.rows * self.size + row;
        let rows = self.rows;
        (0..self.size).map(move |byte| first + byte * rows)
    }

    /// Прячет знак в младший бит, чтобы малые разницы остались малыми. У однобайтовых чисел не нужно.
    fn fold_sign(&self, delta: u32) -> u32 {
        if self.size == 1 {
            return delta;
        }
        let unused = 32 - self.size as u32 * 8;
        let delta = ((delta << unused) as i32) >> unused;
        (delta << 1 ^ delta >> 31) as u32
    }
}

fn component_planes(counts: &[usize]) -> Vec<ComponentPlane> {
    let mut start = 0;
    let mut planes = Vec::new();
    for MeshColumn { length, stride, number_size: size } in mesh_column_layout(counts) {
        planes.extend((0..stride).map(|component| ComponentPlane { start, component, stride, rows: length / stride, size }));
        start += length * size;
    }
    planes
}
