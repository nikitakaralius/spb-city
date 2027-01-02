//! Склейка грубых видов: сотни памятников вдали рисуются несколькими сетками.

use indexmap::IndexMap;
use shared::geometry::{DRAWN_UNIT_SIZE, PackedIndices, PackedMesh};
use shared::js;

/// Общая сетка меряет места в восемь раз крупнее: так в неё влезает вся клетка.
pub const MERGED_SCALE: f64 = 8.0;
const CELL: f64 = 4860.0;
const PART: f64 = 180.0;
const VERTEX_LIMIT: usize = 65535;

/// Грубый вид одного памятника.
#[derive(Clone, Debug)]
pub struct FarShape {
    /// номер памятника
    pub entry: usize,
    pub x: f64,
    pub z: f64,
    pub mesh: PackedMesh,
}

/// Где в общей сетке лежат индексы памятника.
#[derive(Clone, Copy, Debug, PartialEq, Eq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct MergedPart {
    pub entry: usize,
    pub start: usize,
    pub end: usize,
}

/// Общая сетка. У места в четвёртом числе: материал и по три младших бита от x, y, z.
#[derive(Clone, Debug, PartialEq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct MergedBatch {
    /// середина клетки, x и z сцены
    pub center: [f64; 2],
    pub positions: Vec<i16>,
    pub normals: Vec<i8>,
    pub colors: Vec<u8>,
    pub uvs: Vec<i16>,
    pub indices: Vec<u16>,
    pub parts: Vec<MergedPart>,
}

struct PlacedShape {
    shape: FarShape,
    offset: [f64; 2],
    order: u32,
}

/// Номер клетки на кривой, по которой соседи лежат рядом.
fn morton(x: u32, y: u32) -> u32 {
    (0..5).fold(0, |code, bit| code | ((x >> bit) & 1) << (2 * bit) | ((y >> bit) & 1) << (2 * bit + 1))
}

/// Склеивает виды по клеткам. Вторыми отдаёт те, что в общую сетку не влезли.
pub fn merge_far_shapes(shapes: Vec<FarShape>) -> (Vec<MergedBatch>, Vec<FarShape>) {
    const REACH: f64 = 262_000.0;
    let mut cells: IndexMap<[i32; 2], Vec<PlacedShape>> = IndexMap::new();
    let mut rejected = Vec::new();
    for shape in shapes {
        let key = [shape.x, shape.z].map(|value| (value / CELL).floor() as i32);
        let center = key.map(cell_center);
        let offset = [(shape.x - center[0]) / DRAWN_UNIT_SIZE, (shape.z - center[1]) / DRAWN_UNIT_SIZE];
        let places = shape.mesh.positions.as_chunks::<4>().0;
        let fits = places.len() < 65536
            && places.iter().all(|&[x, _, z, _]| (f64::from(x) + offset[0]).abs() <= REACH && (f64::from(z) + offset[1]).abs() <= REACH);
        if !fits {
            rejected.push(shape);
            continue;
        }
        let row = |value: f64, center: f64| ((value - center + CELL / 2.0) / PART).floor() as u32;
        let order = morton(row(shape.x, center[0]), row(shape.z, center[1]));
        cells.entry(key).or_default().push(PlacedShape { shape, offset, order });
    }
    let mut batches = Vec::new();
    for (key, mut shapes) in cells {
        shapes.sort_by_key(|placed| placed.order);
        let mut batch = MergedBatch::new(key.map(cell_center));
        for placed in shapes {
            if batch.vertex_count() + placed.shape.mesh.normals.len() / 4 > VERTEX_LIMIT {
                batches.push(std::mem::replace(&mut batch, MergedBatch::new(key.map(cell_center))));
            }
            batch.add(placed);
        }
        batches.push(batch);
    }
    (batches, rejected)
}

fn cell_center(number: i32) -> f64 {
    (f64::from(number) + 0.5) * CELL
}

impl MergedBatch {
    fn new(center: [f64; 2]) -> Self {
        Self { center, positions: vec![], normals: vec![], colors: vec![], uvs: vec![], indices: vec![], parts: vec![] }
    }

    fn vertex_count(&self) -> usize {
        self.normals.len() / 4
    }

    fn add(&mut self, PlacedShape { shape, offset, .. }: PlacedShape) {
        let FarShape { entry, mesh, .. } = shape;
        let first = self.vertex_count() as u16;
        let start = self.indices.len();
        for &[x, y, z, material] in mesh.positions.as_chunks::<4>().0 {
            let place = [js::round(f64::from(x) + offset[0]) as i32, i32::from(y), js::round(f64::from(z) + offset[1]) as i32];
            self.positions.extend(place.map(|value| (value >> 3) as i16));
            let low = place.map(|value| (value & 7) as i16);
            self.positions.push(material & 63 | low[0] << 6 | low[1] << 9 | low[2] << 12);
        }
        self.normals.extend(mesh.normals);
        self.colors.extend(mesh.colors);
        self.uvs.extend(mesh.uvs);
        match mesh.indices.into_iter().next() {
            Some(PackedIndices::Short(indices)) => self.indices.extend(indices.into_iter().map(|index| index + first)),
            Some(PackedIndices::Long(indices)) => self.indices.extend(indices.into_iter().map(|index| index as u16 + first)),
            None => {}
        }
        self.parts.push(MergedPart { entry, start, end: self.indices.len() });
    }
}
