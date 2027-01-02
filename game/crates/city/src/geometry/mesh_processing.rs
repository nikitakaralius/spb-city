//! Затенение вершин, упрощение сеток и раскладка треугольников по клеткам.

use std::f64::consts::PI;

use indexmap::IndexMap;
use shared::geometry::Mesh;
use shared::js;

/// Сторона клетки города в метрах.
pub const CELL_SIZE: f64 = 180.0;

const VOXEL: f64 = 0.75;
/// Дальше от середины города затенение не считают, метры в квадрате.
const FARTHEST_SQUARED: f64 = 30_000_000.0;
/// Вершины ближе этого и с похожей нормалью делят одно затенение.
const SHARED_STEP: f64 = 0.4;
/// Наклон луча от нормали и его вес.
const RAYS: [[f64; 2]; 6] = [[0.0, 1.0], [1.05, 0.75], [1.05, 0.75], [1.05, 0.75], [1.05, 0.75], [1.05, 0.75]];
/// Расстояния вдоль луча и сила затенения на них.
const SAMPLES: [[f64; 2]; 5] = [[1.1, 1.0], [1.8, 0.85], [2.7, 0.65], [4.0, 0.45], [6.0, 0.25]];
/// Места, где затенение портит вид: x от и до, z от и до.
const UNSHADED_SPOTS: [[f64; 4]; 3] =
    [[-2600.0, -2500.0, -4525.0, -4450.0], [1040.0, 1175.0, -1900.0, -1785.0], [-916.0, -836.0, -3584.0, -3490.0]];
const LEAVES_MATERIAL: f64 = 32.0;
const LATTICE_MATERIAL: f64 = 10.0;

fn hash3(x: i32, y: i32, z: i32) -> u32 {
    (x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663) ^ z.wrapping_mul(83_492_791)) as u32
}

fn hash_attribute(attribute: i32) -> u32 {
    (attribute as u32).wrapping_mul(2_654_435_761)
}

#[derive(Clone, Copy)]
struct Voxel {
    /// Отрицательный у свободного места.
    key: i32,
    high_x: i16,
    y: i16,
    high_z: i16,
}

impl Voxel {
    const FREE: Self = Self { key: -1, high_x: 0, y: 0, high_z: 0 };

    fn new([x, y, z]: [i32; 3]) -> Self {
        let key = ((i64::from(x) + 8192) * 16384 + i64::from(z) + 8192) as i32 & 0x7fff_ffff;
        Self { key, high_x: (x >> 14) as i16, y: y as i16, high_z: (z >> 14) as i16 }
    }

    fn is_same(self, other: Self) -> bool {
        self.key == other.key && self.y == other.y && self.high_x == other.high_x && self.high_z == other.high_z
    }
}

/// Занятые кубики по 75 сантиметров.
struct Voxels {
    table: Vec<Voxel>,
    filled: usize,
}

impl Voxels {
    /// Место кубика: занятое им или первое свободное.
    fn slot(&self, place: [i32; 3]) -> usize {
        let mask = self.table.len() - 1;
        let hash = hash3(place[0], place[1], place[2]);
        let mut slot = (hash ^ (hash >> 13)) as usize & mask;
        let voxel = Voxel::new(place);
        while self.table[slot].key >= 0 && !self.table[slot].is_same(voxel) {
            slot = (slot + 1) & mask;
        }
        slot
    }

    fn add(&mut self, place: [i32; 3]) {
        if self.filled as f64 > self.table.len() as f64 * 0.7 {
            return;
        }
        let slot = self.slot(place);
        if self.table[slot].key < 0 {
            self.table[slot] = Voxel::new(place);
            self.filled += 1;
        }
    }

    fn has(&self, place: [i32; 3]) -> bool {
        self.table[self.slot(place)].key >= 0
    }

    fn add_triangle(&mut self, [a, b, c]: [[f64; 3]; 3]) {
        let edge = |from: [f64; 3], to: [f64; 3]| {
            let [dx, dy, dz] = [from[0] - to[0], from[1] - to[1], from[2] - to[2]];
            (dx * dx + dy * dy + dz * dz).sqrt()
        };
        let (ab, bc, ca) = (edge(a, b), edge(b, c), edge(c, a));
        // первая сторона самая длинная
        let ([a, b, c], [ab, bc, ca]) = if bc >= ab && bc >= ca {
            ([b, c, a], [bc, ca, ab])
        } else if ca >= ab && ca >= bc {
            ([c, a, b], [ca, ab, bc])
        } else {
            ([a, b, c], [ab, bc, ca])
        };
        if ab < 0.12 {
            return self.add(a.map(|value| (value / VOXEL).floor() as i32));
        }
        let half = (ab + bc + ca) / 2.0;
        let altitude = 2.0 * js::max(0.0, half * (half - ab) * (half - bc) * (half - ca)).sqrt() / ab;
        let rows = js::min(160.0, (altitude / VOXEL * 1.1).ceil());
        for row in 0..=rows as u32 {
            let row_share = if rows != 0.0 { f64::from(row) / rows } else { 0.0 };
            let columns = js::min(400.0, (ab * (1.0 - row_share) / VOXEL * 1.1).ceil());
            for column in 0..=columns as u32 {
                let column_share = if columns != 0.0 { f64::from(column) / columns * (1.0 - row_share) } else { 0.0 };
                let rest = 1.0 - row_share - column_share;
                self.add(std::array::from_fn(|axis| {
                    ((a[axis] * rest + b[axis] * column_share + c[axis] * row_share) / VOXEL).floor() as i32
                }));
            }
        }
    }
}

/// Затенение от 0 до 255 на каждую вершину: лучи по сетке кубиков из `1 << table_bits` мест.
/// Места: x, y, z и материал. Нормали по четыре числа.
pub fn bake_ambient_occlusion(positions: &[f32], normals: &[i8], indices: &[u32], table_bits: u32) -> Vec<u8> {
    let corner = |vertex: usize| -> [f64; 4] { std::array::from_fn(|i| f64::from(positions[vertex * 4 + i])) };
    let mut voxels = Voxels { table: vec![Voxel::FREE; 1 << table_bits], filled: 0 };
    for triangle in indices.as_chunks::<3>().0 {
        let corners = triangle.map(|vertex| corner(vertex as usize));
        let [x, _, z, material] = corners[0];
        if material != LEAVES_MATERIAL && material != LATTICE_MATERIAL && x * x + z * z <= FARTHEST_SQUARED {
            voxels.add_triangle(corners.map(|[x, y, z, _]| [x, y, z]));
        }
    }
    let mut known: Vec<(i32, u8)> = vec![(-1, 0); 1 << (table_bits - 1)];
    (0..positions.len() / 4)
        .map(|vertex| {
            let [x, y, z, _] = corner(vertex);
            let is_unshaded = |[from_x, to_x, from_z, to_z]: &[f64; 4]| x > *from_x && x < *to_x && z < *to_z && z > *from_z;
            if x * x + z * z > FARTHEST_SQUARED || UNSHADED_SPOTS.iter().any(is_unshaded) {
                return 0;
            }
            let normal: [f64; 3] = std::array::from_fn(|axis| f64::from(normals[vertex * 4 + axis]) / 127.0);
            let [normal_x, normal_y, normal_z] = normal.map(|value| js::round(value * 2.0) as i32);
            let cell = [x, y, z].map(|value| js::int32(js::round(value / SHARED_STEP)));
            let key = ((hash3(cell[0], cell[1], cell[2]) ^ hash_attribute(normal_x * 25 + normal_y * 5 + normal_z + 99)) >> 1) as i32;
            let slot = (key ^ (key >> 12)) as usize & (known.len() - 1);
            if known[slot].0 != key {
                known[slot] = (key, js::to_u8(js::min(255.0, occlusion_at(&voxels, [x, y, z], normal) * 255.0)));
            }
            known[slot].1
        })
        .collect()
}

/// Доля закрытого неба.
fn occlusion_at(voxels: &Voxels, [x, y, z]: [f64; 3], [normal_x, normal_y, normal_z]: [f64; 3]) -> f64 {
    let (tangent_x, tangent_z) = if normal_y.abs() > 0.8 {
        (1.0, 0.0)
    } else {
        let flat_length = js::or((normal_x * normal_x + normal_z * normal_z).sqrt(), 1.0);
        (normal_z / flat_length, -normal_x / flat_length)
    };
    let tangent_y = 0.0;
    let bitangent = [
        normal_y * tangent_z - normal_z * tangent_y,
        normal_z * tangent_x - normal_x * tangent_z,
        normal_x * tangent_y - normal_y * tangent_x,
    ];
    let mut occluded = 0.0;
    let mut total_weight = 0.0;
    for (ray, [tilt, weight]) in RAYS.into_iter().enumerate() {
        let angle = ray as f64 * 1.2566 + 0.3;
        let (u, v) = (js::cos(angle) * tilt, js::sin(angle) * tilt);
        let direction = [
            normal_x + tangent_x * u + bitangent[0] * v,
            normal_y + tangent_y * u + bitangent[1] * v,
            normal_z + tangent_z * u + bitangent[2] * v,
        ];
        let length = js::or((direction[0] * direction[0] + direction[1] * direction[1] + direction[2] * direction[2]).sqrt(), 1.0);
        let direction = direction.map(|value| value / length);
        total_weight += weight;
        let mut hit = 0.0;
        for [distance, strength] in SAMPLES {
            let sample_y = y + normal_y * 0.45 + direction[1] * distance;
            if sample_y < 0.0 {
                hit = strength * 0.55;
                break;
            }
            let sample_x = x + normal_x * 0.45 + direction[0] * distance;
            let sample_z = z + normal_z * 0.45 + direction[2] * distance;
            if voxels.has([sample_x, sample_y, sample_z].map(|value| (value / VOXEL).floor() as i32)) {
                hit = strength;
                break;
            }
        }
        occluded += hit * weight;
    }
    occluded / total_weight
}

/// Упрощённая сетка: вершины в одной ячейке с похожей нормалью сливаются, схлопнутые треугольники пропадают.
/// Отвечает списком вершин на каждый диапазон `groups` (начало и длина в `indices`).
pub fn weld(mesh: &Mesh, indices: &[u32], groups: &[CellRange], cell_size: f64) -> Vec<Vec<u32>> {
    let vertex_count = mesh.vertex_count();
    let table_bits = match vertex_count {
        800_001.. => 22,
        200_001.. => 21,
        _ => 19,
    };
    let mask = (1_usize << table_bits) - 1;
    let mut table = vec![-1_i32; mask + 1];
    let mut welded = Vec::with_capacity(vertex_count);
    let mut places: Vec<([i32; 3], i32)> = Vec::with_capacity(vertex_count);
    for vertex in 0..vertex_count {
        let position = mesh.position(vertex).map(f64::from);
        let normal: [i8; 3] = std::array::from_fn(|axis| mesh.normals[vertex * 4 + axis]);
        let side = |value: i8| match value {
            64.. => 2,
            ..-63 => 1,
            _ => 0,
        };
        let mut attribute =
            js::int32(js::round(f64::from(mesh.material(vertex)))) * 27 + side(normal[0]) * 9 + side(normal[1]) * 3 + side(normal[2]);
        if cell_size < 1.0 {
            let [x, y, z]: [f64; 3] = std::array::from_fn(|axis| f64::from(normal[axis]) * position[axis]);
            attribute += js::int32(js::round((x + y + z) / 5.0)) * 1024;
        }
        let place = (position.map(|value| js::int32(js::round(value / cell_size))), attribute);
        let [x, y, z] = place.0;
        let hash = hash3(x, y, z) ^ hash_attribute(attribute);
        let mut slot = (hash ^ (hash >> 15)) as usize & mask;
        places.push(place);
        loop {
            let other = table[slot];
            if other < 0 {
                table[slot] = vertex as i32;
                welded.push(vertex as u32);
                break;
            }
            if places[other as usize] == place {
                welded.push(other as u32);
                break;
            }
            slot = (slot + 1) & mask;
        }
    }
    let is_same_cell = |a: u32, b: u32| places[a as usize].0 == places[b as usize].0;
    let distance_squared = |a: u32, b: u32| {
        let (a, b) = (mesh.position(a as usize).map(f64::from), mesh.position(b as usize).map(f64::from));
        let [dx, dy, dz] = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        dx * dx + dy * dy + dz * dz
    };
    let is_large = |[a, b, c]: [u32; 3]| {
        let sides = [distance_squared(a, b), distance_squared(b, c), distance_squared(a, c)];
        sides.iter().all(|&side| side > 0.000001) && sides.iter().any(|&side| side > 4.0)
    };
    let survives = |triangle: [u32; 3]| {
        let [a, b, c] = triangle;
        (!is_same_cell(a, b) && !is_same_cell(b, c) && !is_same_cell(a, c))
            || (cell_size < 1.0 && is_large(triangle.map(|vertex| welded[vertex as usize])))
    };
    groups
        .iter()
        .map(|group| {
            let triangles = indices[group.start..group.start + group.count].as_chunks::<3>().0;
            triangles
                .iter()
                .filter(|&&triangle| survives(triangle))
                .flat_map(|triangle| triangle.map(|vertex| welded[vertex as usize]))
                .collect()
        })
        .collect()
}

/// Кусок списка вершин, который попал в одну клетку.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellRange {
    pub start: usize,
    pub count: usize,
}

/// Треугольники, переставленные по клеткам.
#[derive(Clone, Debug, PartialEq)]
pub struct CellSplit {
    pub indices: Vec<u32>,
    pub ranges: Vec<CellRange>,
    /// От и до по x, по высоте, по z на каждую клетку.
    pub bounds: Vec<[f64; 6]>,
}

/// Клетка точки сцены.
pub fn cell_of(x: f64, z: f64) -> [i32; 2] {
    [x, z].map(|value| (value / CELL_SIZE).floor() as i32)
}

/// Клетку треугольника решает его первая вершина. Клетки идут в порядке встречи.
pub fn split_by_cells(positions: &[f32], indices: &[u32]) -> CellSplit {
    let triangles = indices.as_chunks::<3>().0;
    let mut cells: IndexMap<[i32; 2], usize> = IndexMap::new();
    let triangle_cells: Vec<usize> = triangles
        .iter()
        .map(|triangle| {
            let offset = triangle[0] as usize * 4;
            let entry = cells.entry(cell_of(f64::from(positions[offset]), f64::from(positions[offset + 2])));
            let slot = entry.index();
            *entry.or_default() += 3;
            slot
        })
        .collect();
    let mut total = 0;
    let ranges: Vec<CellRange> = cells
        .values()
        .map(|&count| {
            let start = total;
            total += count;
            CellRange { start, count }
        })
        .collect();
    let mut cursors: Vec<usize> = ranges.iter().map(|range| range.start).collect();
    let mut sorted = vec![0; total];
    for (triangle, &slot) in triangles.iter().zip(&triangle_cells) {
        sorted[cursors[slot]..cursors[slot] + 3].copy_from_slice(triangle);
        cursors[slot] += 3;
    }
    let bounds = ranges
        .iter()
        .map(|range| {
            let mut bounds = EMPTY_BOUNDS;
            for &vertex in &sorted[range.start..range.start + range.count] {
                for axis in 0..3 {
                    let value = f64::from(positions[vertex as usize * 4 + axis]);
                    bounds[axis * 2] = js::min(bounds[axis * 2], value);
                    bounds[axis * 2 + 1] = js::max(bounds[axis * 2 + 1], value);
                }
            }
            bounds
        })
        .collect();
    CellSplit { indices: sorted, ranges, bounds }
}

pub const EMPTY_BOUNDS: [f64; 6] = [1e9, -1e9, 1e9, -1e9, 1e9, -1e9];

/// Высота моста вдоль пути, пары: доля пути и высота. Без точек обычная горка в пять метров.
pub fn height_along(profile: &[[f64; 2]], t: f64) -> f64 {
    let (Some(first), Some(last)) = (profile.first(), profile.last()) else {
        return 5.0 * js::sin(PI * js::min(1.0, js::max(0.0, t)));
    };
    if t <= first[0] {
        return first[1];
    }
    for pair in profile.windows(2) {
        let ([from, from_height], [to, to_height]) = (pair[0], pair[1]);
        if t < to {
            return from_height + (to_height - from_height) * ((t - from) / (to - from));
        }
    }
    last[1]
}
