//! Растения, которые видно: для картинки и для двух ближних карт теней списки свои.

use std::cell::RefCell;
use std::rc::Rc;

use gpu::scene::{Attribute, Buffer, Geometry, GeometryKey, Store, Uniforms};
use gpu::shaders::engine::page::props::shaders::{TREE_FRAG, TREE_VERT};
use render::materials::MaterialOptions;
use render::meshes::MeshKey;
use render::pass::{PassKind, PassLook};
use render::scene::Scene;
use render::sight::Sides;
use shared::math::{Sphere, Vec3};

use super::foliage::PlantMesh;
use super::layout::{Bucket, empty_buckets};
use super::plants::PlantKind;
use super::trees::TREE_SPECIES;

/// Картинка и две карты теней.
pub(super) const PASSES: usize = 3;
/// Запас к радиусу: между отборами взгляд успевает немного сдвинуться.
const MARGIN: f64 = 6.5;
/// У изгороди издали рисуют только короб без листьев.
const HEDGE_BOX_CORNERS: usize = 30;

/// Сетка растения для видеокарты. Буфер вершин у подробной и простой один.
#[derive(Debug)]
pub(super) struct PlantModel {
    columns: [(&'static str, Attribute); 4],
    indices: [Buffer; 2],
}

impl PlantModel {
    pub fn new(mesh: PlantMesh) -> Self {
        let index = |list: Vec<u32>| Buffer::index(list);
        let simple = if mesh.lite_indices.is_empty() { mesh.indices.clone() } else { mesh.lite_indices };
        Self {
            columns: [
                ("position", Attribute::vertices(mesh.positions, 3)),
                ("normal", Attribute::vertices(mesh.normals, 3)),
                ("color", Attribute::vertices(mesh.colors, 4)),
                ("aX", Attribute::vertices(mesh.offsets, 4)),
            ],
            indices: [index(mesh.indices), index(simple)],
        }
    }

    /// Сетка с копиями: вершины общие, копии свои.
    pub fn with_copies(&self, is_simple: bool, places: &Buffer, params: &Buffer) -> Geometry {
        let mut geometry = Geometry::instanced();
        for (name, column) in &self.columns {
            geometry.set(name, column.clone());
        }
        geometry.set("iA", Attribute::new(places.clone()));
        geometry.set("iB", Attribute::new(params.clone()));
        geometry.set_index(Some(self.indices[usize::from(is_simple)].clone()));
        geometry
    }
}

/// Растения одной корзины, видимые в одном проходе.
#[derive(Debug)]
struct SeenPlants {
    mesh: MeshKey,
    geometry: GeometryKey,
    places: Buffer,
    params: Buffer,
    capacity: usize,
    count: usize,
}

/// Взгляд, для которого проход отбирал растения в прошлый раз.
#[derive(Clone, Copy, Debug)]
struct PassMemory {
    sides: [[f64; 4]; 4],
    version: Option<u32>,
}

/// То, что отбор читает и меняет прямо посреди рисования.
#[derive(Debug)]
struct Selection {
    buckets: Vec<Bucket>,
    origin: [f64; 2],
    eye: Vec3,
    version: u32,
    passes: [PassMemory; PASSES],
    seen: Vec<[Option<SeenPlants>; PASSES]>,
}

/// Сетки растений вокруг игрока.
#[derive(Debug)]
pub(super) struct PlantCulling {
    selection: Rc<RefCell<Selection>>,
}

impl PlantCulling {
    pub fn new() -> Self {
        let buckets = empty_buckets();
        let seen = buckets.iter().map(|_| [None, None, None]).collect();
        let passes = [PassMemory { sides: [[0.0; 4]; 4], version: None }; PASSES];
        let selection = Selection { buckets, origin: [0.0; 2], eye: Vec3::ZERO, version: 0, passes, seen };
        Self { selection: Rc::new(RefCell::new(selection)) }
    }

    /// eye: камера игрока в координатах сцены.
    pub fn set_eye(&self, eye: Vec3) {
        self.selection.borrow_mut().eye = eye;
    }

    /// Раскладка сменилась: забирает её и заводит недостающие сетки. sphere: шар вокруг всех растений.
    pub fn show(
        &self,
        scene: &mut Scene,
        models: &[PlantModel],
        uniforms: &Uniforms,
        origin: [f64; 2],
        buckets: &mut Vec<Bucket>,
        sphere: Sphere,
    ) {
        let counts: Vec<_> = {
            let mut selection = self.selection.borrow_mut();
            std::mem::swap(&mut selection.buckets, buckets);
            selection.origin = origin;
            selection.version += 1;
            selection.buckets.iter().map(Bucket::len).collect()
        };
        for at in 0..counts.len() {
            for pass in 0..PASSES {
                let (kind, is_simple) = {
                    let bucket = &self.selection.borrow().buckets[at];
                    (bucket.kind, bucket.is_simple)
                };
                let is_merged = pass == 2 && kind < TREE_SPECIES;
                if is_merged && !is_simple {
                    continue;
                }
                let count = counts[at] + if is_merged { counts[at - 1] } else { 0 };
                self.fit_mesh(scene, &models[kind], uniforms, (at, pass), count);
                if let Some(seen) = &self.selection.borrow().seen[at][pass] {
                    scene.meshes[seen.mesh].is_on = count > 0;
                    scene.store[seen.geometry].sphere = Some(sphere);
                }
            }
        }
    }

    /// Заводит сетку корзины для прохода или расширяет её.
    fn fit_mesh(&self, scene: &mut Scene, model: &PlantModel, uniforms: &Uniforms, (at, pass): (usize, usize), count: usize) {
        let mut selection = self.selection.borrow_mut();
        let capacity = (count + 8).next_power_of_two().max(64);
        if let Some(seen) = &mut selection.seen[at][pass] {
            if seen.capacity < count {
                seen.places.replace(vec![0f32; capacity * 4]);
                seen.params.replace(vec![0f32; capacity * 4]);
                seen.capacity = capacity;
                scene.store[seen.geometry].instances = Some(0);
            }
            return;
        }
        if count == 0 {
            return;
        }
        let bucket = &selection.buckets[at];
        let [places, params] = [0, 1].map(|_| Buffer::instances(vec![0f32; capacity * 4], 4));
        let mut geometry = model.with_copies(bucket.is_simple, &places, &params);
        geometry.instances = Some(0);
        if bucket.kind == PlantKind::Hedge.code() && (pass > 0 || bucket.is_simple) {
            geometry.set_draw_range(0, HEDGE_BOX_CORNERS);
        }
        let geometry = scene.store.add_geometry(geometry);
        let options = MaterialOptions { is_reflected: false, alpha_to_coverage: true, ..MaterialOptions::default() };
        let mesh = scene.add_mesh(geometry, (TREE_VERT, TREE_FRAG), uniforms, &options);
        scene.meshes[mesh].last_shadow_cascade = Some(1);
        let shared = Rc::clone(&self.selection);
        scene.meshes[mesh].cut = Some(Box::new(move |look, store| {
            is_own_pass(look, pass) && {
                let mut selection = shared.borrow_mut();
                selection.select(pass, &look.sides, store);
                selection.seen[at][pass].as_ref().is_some_and(|seen| seen.count > 0)
            }
        }));
        selection.seen[at][pass] = Some(SeenPlants { mesh, geometry, places, params, capacity, count: 0 });
    }
}

fn is_own_pass(look: &PassLook<'_>, pass: usize) -> bool {
    match look.kind {
        PassKind::Main => pass == 0,
        PassKind::Shadow => look.cascade + 1 == pass,
        PassKind::Mirror => false,
    }
}

/// Шар вокруг растения: насколько выше корня середина и радиус.
fn plant_ball(kind: usize, height: f64) -> (f64, f64) {
    match kind {
        6 => (1.0, MARGIN + 2.0),
        7 => (4.0, MARGIN + 6.0),
        8.. => (1.0, MARGIN + 3.0),
        _ => (height * 0.5, MARGIN + height * 0.8),
    }
}

impl Selection {
    /// Отбирает видимые растения прохода, если взгляд или раскладка сменились.
    fn select(&mut self, pass: usize, sides: &Sides, store: &mut Store) {
        let sides = [sides.0[0], sides.0[1], sides.0[2], sides.0[3]];
        let memory = &self.passes[pass];
        if memory.version == Some(self.version) && !has_moved(&sides, &memory.sides, self.eye) {
            return;
        }
        self.passes[pass] = PassMemory { sides, version: Some(self.version) };
        for seen in self.seen.iter_mut().filter_map(|seen| seen[pass].as_mut()) {
            seen.count = 0;
        }
        for (at, bucket) in self.buckets.iter().enumerate() {
            // вдали тени подробных деревьев рисует простая сетка
            let is_merged = pass == 2 && bucket.is_tree() && !bucket.is_simple;
            if let Some(seen) = &mut self.seen[at + usize::from(is_merged)][pass] {
                copy_visible(bucket, self.origin, &sides, seen);
            }
        }
        for seen in self.seen.iter().filter_map(|seen| seen[pass].as_ref()) {
            store[seen.geometry].instances = Some(seen.count);
            if seen.count > 0 {
                seen.places.mark(0..seen.count * 4);
                seen.params.mark(0..seen.count * 4);
            }
        }
    }
}

fn copy_visible(bucket: &Bucket, [origin_x, origin_y]: [f64; 2], sides: &[[f64; 4]; 4], seen: &mut SeenPlants) {
    let origin_z = -origin_y;
    let is_visible = |place: &[f32; 4], params: &[f32; 4]| {
        let (lift, radius) = plant_ball(bucket.kind, f64::from(params[0]));
        let [x, y, z] = [f64::from(place[0]) + origin_x, f64::from(place[1]) + lift, f64::from(place[2]) + origin_z];
        sides.iter().all(|[a, b, c, d]| a * x + b * y + c * z + d >= -radius)
    };
    let count = &mut seen.count;
    seen.places.edit(|places: &mut [f32]| {
        seen.params.edit(|params: &mut [f32]| {
            for (place, param) in bucket.places.iter().zip(&bucket.params).filter(|(place, param)| is_visible(place, param)) {
                let row = *count * 4..*count * 4 + 4;
                places[row.clone()].copy_from_slice(place);
                params[row].copy_from_slice(param);
                *count += 1;
            }
        });
    });
}

/// Сдвинулся ли взгляд настолько, что отбирать пора заново.
fn has_moved(sides: &[[f64; 4]; 4], before: &[[f64; 4]; 4], eye: Vec3) -> bool {
    sides.iter().zip(before).any(|(now, old)| {
        let [a, b, c] = [now[0] - old[0], now[1] - old[1], now[2] - old[2]];
        a.abs() + b.abs() + c.abs() > 0.03 || (a * eye.x + b * eye.y + c * eye.z + now[3] - old[3]).abs() > 1.5
    })
}
