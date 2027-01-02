//! Сетки видов памятника: как они ложатся в сцену.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpu::scene::{Attribute, Buffer, Geometry, GeometryKey, Group, Numbers, Store, Uniforms};
use gpu::shaders::engine::page::shaders::surface::{GENERIC_FRAG, GENERIC_VERT};
use render::materials::MaterialOptions;
use render::meshes::{Cut, MeshKey};
use render::pass::{PassKind, PassLook};
use render::scene::Scene;
use shared::geometry::{DRAWN_ORIGIN_Y, DRAWN_UNIT_SIZE, Mesh, PackedIndices, PackedMesh};
use shared::math::{Mat4, Sphere, Vec3, length3};

use super::merger::{MERGED_SCALE, MergedBatch, MergedPart};
use super::nearness::Viewer;

fn column(numbers: impl Into<Numbers>, size: usize) -> Attribute {
    Attribute::new(Buffer::vertices(numbers, size).freed_after_upload())
}

/// Столбцы одной сетки. Виды с общими вершинами берут их копии.
struct Columns([Attribute; 4]);

impl Columns {
    fn with_index(&self, index: impl Into<Numbers>) -> Geometry {
        let [places, normals, colors, uvs] = self.0.clone();
        let mut geometry = Geometry::new().with("aP", places).with("aN", normals).with("aK", colors).with("aT", uvs);
        geometry.set_index(Some(Buffer::index(index).freed_after_upload()));
        geometry
    }
}

fn with_sphere(mut geometry: Geometry, sphere: Option<Sphere>) -> Geometry {
    geometry.sphere = sphere;
    geometry
}

/// По сетке на каждый список вершин. Пустой список: такого вида нет.
pub(super) fn packed_geometries(mesh: PackedMesh, sphere: Option<Sphere>) -> Vec<Option<Geometry>> {
    let PackedMesh { positions, normals, colors, uvs, indices } = mesh;
    let columns = Columns([column(positions, 4), column(normals, 4), column(colors, 4), column(uvs, 2)]);
    let geometry = |indices| {
        let numbers: Numbers = match indices {
            PackedIndices::Short(indices) => indices.into(),
            PackedIndices::Long(indices) => indices.into(),
        };
        (!numbers.is_empty()).then(|| with_sphere(columns.with_index(numbers), sphere))
    };
    indices.into_iter().map(geometry).collect()
}

/// Сетка в метрах: мост и корабль.
fn plain_geometry(mesh: Mesh) -> Geometry {
    let Mesh { positions, normals, colors, uvs, indices, .. } = mesh;
    Columns([column(positions, 4), column(normals, 4), column(colors, 4), column(uvs, 2)]).with_index(indices)
}

/// Ничего не рисует, стоит на месте вида, которого ещё нет.
pub(super) fn empty_geometry() -> Geometry {
    Columns([column(vec![0i16; 12], 4), column(vec![0i8; 12], 4), column(vec![0u8; 12], 4), column(vec![0i16; 6], 2)])
        .with_index(vec![0u16; 3])
}

fn add_sight(scene: &mut Scene, geometry: GeometryKey, uniforms: &Uniforms) -> MeshKey {
    scene.add_mesh(geometry, (GENERIC_VERT, GENERIC_FRAG), uniforms, &MaterialOptions::with_defines("#define LM\n"))
}

/// Ставит сетку, упакованную вокруг середины клетки.
pub(super) fn add_packed(scene: &mut Scene, geometry: GeometryKey, [x, z]: [f64; 2], matrix: Mat4) -> MeshKey {
    let uniforms = Uniforms::new().with("uO", Vec3::new(x, DRAWN_ORIGIN_Y, z)).with("uS", DRAWN_UNIT_SIZE).with("uMat", matrix);
    add_sight(scene, geometry, &uniforms)
}

/// Ставит сетку, у которой места уже в метрах сцены.
pub(super) fn add_plain(scene: &mut Scene, mesh: Mesh, sphere: Option<Sphere>, matrix: &gpu::scene::Uniform) -> MeshKey {
    let geometry = scene.store.add_geometry(with_sphere(plain_geometry(mesh), sphere));
    add_sight(scene, geometry, &Uniforms::new().with("uO", Vec3::ZERO).with("uS", 1.0).with_shared("uMat", matrix))
}

/// Что общим сеткам надо знать о кадре.
#[derive(Debug, Default)]
pub(super) struct MergedLook {
    pub viewer: Cell<Viewer>,
    /// слабая машина: прятать мелочь раньше
    pub is_lean: Cell<bool>,
    /// какие памятники сейчас показаны
    pub shown: RefCell<Vec<bool>>,
}

/// Памятник внутри общей сетки.
struct PartPlace {
    part: MergedPart,
    sphere: Sphere,
    bounds: [f64; 6],
    node: gpu::scene::NodeKey,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PartView {
    /// рисовать нельзя: его показывает своя сетка
    Forbidden,
    /// не виден, но попасть в кадр может: разрывать участок из-за него не надо
    Skipped,
    Seen,
}

impl MergedLook {
    fn look_at(&self, place: &PartPlace, look: &PassLook<'_>, store: &Store, placeholder: GeometryKey) -> PartView {
        /// Мельче этой доли расстояния часть не рисуют, квадрат отношения.
        const TINY: f64 = 8.1e-7;
        const TINY_WHEN_LEAN: f64 = 0.0006;
        if !self.shown.borrow()[place.part.entry] {
            return PartView::Forbidden;
        }
        let is_merged = store[place.node].geometry() == Some(placeholder);
        if !look.sides.see_sphere(&place.sphere) {
            return if is_merged { PartView::Skipped } else { PartView::Forbidden };
        }
        if !is_merged {
            return PartView::Forbidden;
        }
        if look.kind == PassKind::Shadow {
            return PartView::Seen;
        }
        let (viewer, Sphere { center, radius }) = (self.viewer.get(), place.sphere);
        let (dx, dy, dz) = (center.x - viewer.x, center.y - viewer.eye_height, center.z + viewer.y);
        let tiny = if self.is_lean.get() { TINY_WHEN_LEAN } else { TINY };
        if radius * radius < tiny * (dx * dx + dy * dy + dz * dz) {
            return PartView::Skipped;
        }
        let [min_x, max_x, _, top, min_z, max_z] = place.bounds;
        if look.occlusion.is_box_hidden([min_x, -max_z], [max_x, -min_z], top + 1.0) { PartView::Skipped } else { PartView::Seen }
    }
}

/// Участки индексов видимых частей. Короткие промежутки между ними рисуются заодно.
fn choose_groups(views: impl Iterator<Item = (MergedPart, PartView)>, groups: &mut Vec<Group>) {
    const SMALL_GAP: usize = 900;
    groups.clear();
    let mut gap = 0;
    for (part, view) in views {
        match view {
            PartView::Forbidden => gap = usize::MAX,
            PartView::Skipped => gap = gap.saturating_add(part.end - part.start),
            PartView::Seen => {
                match groups.last_mut() {
                    Some(group) if gap < SMALL_GAP => group.count = part.end - group.start,
                    _ => groups.push(Group { start: part.start, count: part.end - part.start, material: 0 }),
                }
                gap = 0;
            }
        }
    }
}

/// Памятник, который вошёл в общую сетку: его шар, границы и узел сцены.
pub(super) struct MergedEntry {
    pub sphere: Sphere,
    pub bounds: [f64; 6],
    pub node: gpu::scene::NodeKey,
}

/// Ставит общую сетку. Каждый проход она сама выбирает, какие памятники рисовать.
pub(super) fn add_merged(
    scene: &mut Scene,
    batch: MergedBatch,
    entry_of: impl Fn(usize) -> MergedEntry,
    look: &Rc<MergedLook>,
    placeholder: GeometryKey,
) -> MeshKey {
    let MergedBatch { center: [x, z], positions, normals, colors, uvs, indices, parts } = batch;
    let columns = Columns([column(positions, 4), column(normals, 4), column(colors, 4), column(uvs, 2)]);
    let geometry = scene.store.add_geometry(columns.with_index(indices));
    let middle = Vec3::new(x, DRAWN_ORIGIN_Y, z);
    let mut radius: f64 = 0.0;
    let places: Vec<PartPlace> = parts
        .into_iter()
        .map(|part| {
            let MergedEntry { sphere, bounds, node } = entry_of(part.entry);
            let away = sphere.center - middle;
            radius = shared::js::max(radius, length3(away.x, away.y, away.z) + sphere.radius);
            PartPlace { part, sphere, bounds, node }
        })
        .collect();
    let whole = Sphere { center: middle, radius };
    let key = add_packed(scene, geometry, [x, z], Mat4::scaling(MERGED_SCALE, MERGED_SCALE, MERGED_SCALE));
    let look = Rc::clone(look);
    let cut: Cut = Box::new(move |pass, store| {
        if !pass.sides.see_sphere(&whole) {
            return false;
        }
        let mut groups = std::mem::take(&mut store[geometry].groups);
        choose_groups(places.iter().map(|place| (place.part, look.look_at(place, pass, store, placeholder))), &mut groups);
        let is_seen = !groups.is_empty();
        store[geometry].groups = groups;
        is_seen
    });
    let mesh = &mut scene.meshes[key];
    mesh.is_merged = true;
    mesh.distance = 1500.0;
    mesh.cut = Some(cut);
    key
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(entry: usize, start: usize, end: usize) -> MergedPart {
        MergedPart { entry, start, end }
    }

    #[test]
    fn choose_groups_small_gap_joins_neighbours() {
        // Arrange
        let views = [
            (part(0, 0, 300), PartView::Seen),
            (part(1, 300, 900), PartView::Skipped),
            (part(2, 900, 1200), PartView::Seen),
            (part(3, 1200, 1230), PartView::Forbidden),
            (part(4, 1230, 1500), PartView::Seen),
            (part(5, 1500, 2400), PartView::Skipped),
            (part(6, 2400, 2700), PartView::Seen),
        ];
        let mut groups = Vec::new();

        // Act
        choose_groups(views.into_iter(), &mut groups);

        // Assert
        let ranges: Vec<[usize; 2]> = groups.iter().map(|group| [group.start, group.count]).collect();
        assert_eq!(ranges, [[0, 1200], [1230, 270], [2400, 300]]);
    }
}
