//! Раскладка памятников по клеткам города в целых числах, в трёх детальностях.

use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;
use shared::geometry::{DRAWN_ORIGIN_Y, DRAWN_UNIT_SIZE, Mesh, PackedIndices, PackedMesh, SIMPLIFY_TOLERANCES};
use shared::js;

use crate::geometry::mesh_processing::{CELL_SIZE, CellRange, EMPTY_BOUNDS, bake_ambient_occlusion, cell_of, split_by_cells, weld};

/// Номер клетки по x и z сцены.
pub type CellKey = [i32; 2];

/// Детальности клетки. В подробной два списка вершин: полный и чуть упрощённый.
#[derive(Clone, Copy, Debug, PartialEq, Eq, wincode::SchemaRead, wincode::SchemaWrite)]
pub enum CellLevel {
    Detailed,
    Middle,
    Far,
}

/// Что из построенного упаковывать.
pub enum CellFilter<'a> {
    All,
    /// Только эти клетки, без дальнего вида.
    Wanted(HashSet<CellKey>),
    /// Решает по середине клетки и детальности. Габариты и дальний вид собираются у всех.
    Near(&'a dyn Fn([f64; 2], CellLevel) -> bool),
}

/// Клетка сто восемьдесят на сто восемьдесят метров.
#[derive(Clone, Debug, PartialEq)]
pub struct CollectedCell {
    pub key: CellKey,
    /// Сколько вершин в списках полного вида. При отборе `Wanted` не считается.
    pub index_count: usize,
    /// Середина, от неё отсчитаны упакованные места.
    pub x: f64,
    pub z: f64,
    /// От и до по x, по высоте, по z.
    pub bounds: [f64; 6],
    parts: [Vec<PackedMesh>; 3],
}

impl CollectedCell {
    fn new(key: CellKey) -> Self {
        let [x, z] = key.map(|number| (f64::from(number) + 0.5) * CELL_SIZE);
        Self { key, index_count: 0, x, z, bounds: EMPTY_BOUNDS, parts: [const { Vec::new() }; 3] }
    }

    pub fn has(&self, level: CellLevel) -> bool {
        !self.parts[level as usize].is_empty()
    }

    /// Забирает всё, что набралось в этой детальности, одним куском.
    pub fn take(&mut self, level: CellLevel) -> Option<PackedMesh> {
        let parts = std::mem::take(&mut self.parts[level as usize]);
        (!parts.is_empty()).then(|| merge_parts(&parts))
    }

    /// Запекает затенение в материал вершин: оно лежит выше шестого бита.
    pub fn bake_occlusion(&self, mesh: &mut PackedMesh) {
        let world: Vec<f32> = mesh
            .positions
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|&[x, y, z, material]| {
                let [x, y, z] = [x, y, z].map(|value| f64::from(value) * DRAWN_UNIT_SIZE);
                [x + self.x, y + DRAWN_ORIGIN_Y, z + self.z, f64::from(material)].map(|value| value as f32)
            })
            .collect();
        let indices: Vec<u32> = match &mesh.indices[0] {
            PackedIndices::Short(indices) => indices.iter().copied().map(u32::from).collect(),
            PackedIndices::Long(indices) => indices.clone(),
        };
        let occlusion = bake_ambient_occlusion(&world, &mesh.normals, &indices, 18);
        for (place, shade) in mesh.positions.as_chunks_mut::<4>().0.iter_mut().zip(occlusion) {
            place[3] |= i16::from(shade) << 6;
        }
    }
}

/// Принимает сетки и раскладывает по клеткам.
pub struct CellCollector<'a> {
    pub cells: IndexMap<CellKey, CollectedCell>,
    filter: CellFilter<'a>,
    /// Новый номер вершины сетки в куске, `UNUSED` у не взятых.
    renumbered: Vec<u32>,
}

const UNUSED: u32 = u32::MAX;
/// Рисунок дальше от нуля в целые числа не влезает, его сдвигают.
const FAR_UV: f64 = 300.0;
const UV_SHIFT: f64 = 256.0;

impl<'a> CellCollector<'a> {
    pub fn new(filter: CellFilter<'a>) -> Self {
        Self { cells: IndexMap::new(), filter, renumbered: Vec::new() }
    }

    pub fn add(&mut self, mesh: &Mesh) {
        let split = match &self.filter {
            CellFilter::Wanted(wanted) => {
                let is_wanted = |triangle: &&[u32; 3]| wanted.contains(&cell_at(mesh, triangle[0]));
                let kept: Vec<u32> = mesh.indices.as_chunks::<3>().0.iter().filter(is_wanted).flatten().copied().collect();
                split_by_cells(&mesh.positions, &kept)
            }
            _ => split_by_cells(&mesh.positions, &mesh.indices),
        };
        if split.indices.is_empty() {
            return;
        }
        let [fine, coarse] = [0, 1].map(|level| weld(mesh, &split.indices, &split.ranges, SIMPLIFY_TOLERANCES[level]));
        for (group, &CellRange { start, count }) in split.ranges.iter().enumerate() {
            let key = cell_at(mesh, split.indices[start]);
            let cell = self.cells.entry(key).or_insert_with(|| CollectedCell::new(key));
            for axis in [0, 2, 4] {
                cell.bounds[axis] = js::min(cell.bounds[axis], split.bounds[group][axis]);
                cell.bounds[axis + 1] = js::max(cell.bounds[axis + 1], split.bounds[group][axis + 1]);
            }
            if !matches!(self.filter, CellFilter::Wanted(_)) {
                cell.index_count += count;
            }
            let is_wanted = |level| match &self.filter {
                CellFilter::Near(is_near) => is_near([cell.x, cell.z], level),
                CellFilter::All | CellFilter::Wanted(_) => true,
            };
            let [is_detailed, is_middle] = [CellLevel::Detailed, CellLevel::Middle].map(is_wanted);
            if is_detailed {
                let sets = [&split.indices[start..start + count], &fine[group]];
                cell.parts[CellLevel::Detailed as usize].push(pack_part(&mut self.renumbered, mesh, [cell.x, cell.z], &sets));
            }
            if is_middle && !coarse[group].is_empty() {
                cell.parts[CellLevel::Middle as usize].push(pack_part(&mut self.renumbered, mesh, [cell.x, cell.z], &[&coarse[group]]));
            }
        }
        if let (Some(far), false) = (&mesh.far_indices, matches!(self.filter, CellFilter::Wanted(_))) {
            let split = split_by_cells(&mesh.positions, far);
            for &CellRange { start, count } in &split.ranges {
                let key = cell_at(mesh, split.indices[start]);
                let cell = self.cells.entry(key).or_insert_with(|| CollectedCell::new(key));
                let part = pack_part(&mut self.renumbered, mesh, [cell.x, cell.z], &[&split.indices[start..start + count]]);
                cell.parts[CellLevel::Far as usize].push(part);
            }
        }
    }
}

fn cell_at(mesh: &Mesh, vertex: u32) -> CellKey {
    let [x, _, z] = mesh.position(vertex as usize).map(f64::from);
    cell_of(x, z)
}

fn clamped_i16(value: f64) -> i16 {
    js::round(value.clamp(-32767.0, 32767.0)) as i16
}

/// Берёт только нужные вершины и переводит их в целые числа.
fn pack_part(renumbered: &mut Vec<u32>, mesh: &Mesh, center: [f64; 2], index_sets: &[&[u32]]) -> PackedMesh {
    if renumbered.len() < mesh.vertex_count() {
        renumbered.resize(mesh.vertex_count(), UNUSED);
    }
    let uv_of = |vertex: u32| [0, 1].map(|axis| f64::from(mesh.uvs[vertex as usize * 2 + axis]));
    let is_far_uv = |vertex: u32| uv_of(vertex).iter().any(|value| value.abs() > FAR_UV);
    // вершина сетки и сдвиг рисунка
    let mut sources: Vec<(u32, [f64; 2])> = Vec::new();
    let mut shifted: HashMap<(u32, [i64; 2]), u32> = HashMap::new();
    let mut indices = Vec::with_capacity(index_sets.len());
    for set in index_sets {
        let mut packed = Vec::with_capacity(set.len());
        for triangle in set.as_chunks::<3>().0 {
            let is_first_far = is_far_uv(triangle[0]);
            for &vertex in triangle {
                let next = sources.len() as u32;
                if is_first_far || is_far_uv(vertex) {
                    let steps = uv_of(triangle[0]).map(|value| js::round(value / UV_SHIFT));
                    let slot = *shifted.entry((vertex, steps.map(|step| step as i64))).or_insert(next);
                    if slot == next {
                        sources.push((vertex, steps.map(|step| step * UV_SHIFT)));
                    }
                    packed.push(slot);
                    continue;
                }
                let slot = &mut renumbered[vertex as usize];
                if *slot == UNUSED {
                    *slot = next;
                    sources.push((vertex, [0.0, 0.0]));
                }
                packed.push(*slot);
            }
        }
        indices.push(if sources.len() >= 65536 {
            PackedIndices::Long(packed)
        } else {
            PackedIndices::Short(packed.into_iter().map(|index| index as u16).collect())
        });
    }
    let mut part = PackedMesh { positions: Vec::new(), normals: Vec::new(), colors: Vec::new(), uvs: Vec::new(), indices };
    for (vertex, shift) in sources {
        renumbered[vertex as usize] = UNUSED;
        let [x, y, z] = mesh.position(vertex as usize).map(f64::from);
        let place = [x - center[0], y - DRAWN_ORIGIN_Y, z - center[1]].map(|value| clamped_i16(value / DRAWN_UNIT_SIZE));
        part.positions.extend(place);
        part.positions.push(js::to_i16(f64::from(mesh.material(vertex as usize))));
        let offset = vertex as usize * 4;
        part.normals.extend_from_slice(&mesh.normals[offset..offset + 4]);
        part.colors.extend_from_slice(&mesh.colors[offset..offset + 4]);
        let uv = uv_of(vertex);
        part.uvs.extend([0, 1].map(|axis| clamped_i16((uv[axis] - shift[axis]) / DRAWN_UNIT_SIZE)));
    }
    part
}

/// Сливает куски одной клетки.
fn merge_parts(parts: &[PackedMesh]) -> PackedMesh {
    let vertex_count: usize = parts.iter().map(|part| part.normals.len() / 4).sum();
    let mut merged: Vec<Vec<u32>> = vec![Vec::new(); parts[0].indices.len()];
    let mut first_vertex = 0;
    for part in parts {
        for (merged, indices) in merged.iter_mut().zip(&part.indices) {
            match indices {
                PackedIndices::Short(indices) => merged.extend(indices.iter().map(|&index| u32::from(index) + first_vertex)),
                PackedIndices::Long(indices) => merged.extend(indices.iter().map(|&index| index + first_vertex)),
            }
        }
        first_vertex += (part.normals.len() / 4) as u32;
    }
    let narrow = |indices: Vec<u32>| match vertex_count < 65536 {
        true => PackedIndices::Short(indices.into_iter().map(|index| index as u16).collect()),
        false => PackedIndices::Long(indices),
    };
    PackedMesh {
        positions: parts.iter().flat_map(|part| &part.positions).copied().collect(),
        normals: parts.iter().flat_map(|part| &part.normals).copied().collect(),
        colors: parts.iter().flat_map(|part| &part.colors).copied().collect(),
        uvs: parts.iter().flat_map(|part| &part.uvs).copied().collect(),
        indices: merged.into_iter().map(narrow).collect(),
    }
}
