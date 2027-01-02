//! Новогоднее убранство: перетяжки на Невском, ёлки, шатёр, скульптуры, гирлянды на деревьях.

mod garland;
mod motifs;
mod nevsky;
mod squares;
mod tree_garlands;

pub use garland::{Bulbs, Decorations};
pub use tree_garlands::{Branch, LitTrees, TREE_KINDS, TREES_AT_ONCE, TreeTile, is_in_garland_zone, tree_bulbs};

use crate::materials::MaterialOptions;
use crate::meshes::MeshKey;
use crate::night::glowing;
use crate::scene::Scene;
use garland::GarlandBuilder;
use gpu::scene::{Attribute, Geometry, GeometryKey, MaterialKey, Node, NodeKey, Store, Uniform, Uniforms};
use gpu::shaders::engine::page::render::new_year_lights::shaders::{TREE_GARLAND_FRAG, TREE_GARLAND_VERT};
use gpu::shaders::engine::page::shaders::surface::{GENERIC_FRAG, GENERIC_VERT};
use nevsky::{SideStrand, StreetPoint};
use shared::city::City;
use shared::geometry::Mesh;
use shared::math::{Mat4, Vec2, Vec3, length2};
use std::collections::VecDeque;

/// Что стоит на карте.
pub struct Surroundings<'a> {
    /// точка внутри дома или памятника
    pub is_blocked: &'a dyn Fn(f64, f64) -> bool,
    /// ближайшее свободное место такого радиуса
    pub free_spot: &'a dyn Fn(f64, f64, f64) -> Option<[f64; 2]>,
}

/// Одно украшение.
#[derive(Clone, Copy, Debug)]
enum Task {
    Nevsky(StreetPoint),
    Side(SideStrand),
    PalaceTent,
    LightTunnel,
    Fir([f64; 2], f64),
    Sculpture([f64; 2]),
}

/// Строит украшения по одному: на весь город сразу ушёл бы заметный кусок кадра.
#[derive(Debug, Default)]
pub struct DecorationsBuilder {
    garland: GarlandBuilder,
    /// None: ещё не решено, что где висит
    tasks: Option<VecDeque<Task>>,
    nevsky_hung: u32,
    sculptures_built: u32,
}

fn plan(city: &City) -> VecDeque<Task> {
    let mut tasks = VecDeque::new();
    tasks.extend(nevsky::nevsky_spans(city).into_iter().map(Task::Nevsky));
    tasks.extend(nevsky::side_strands(city).into_iter().map(Task::Side));
    tasks.extend([Task::PalaceTent, Task::LightTunnel]);
    tasks.extend(squares::FIR_TREES.map(|(place, height)| Task::Fir(place, height)));
    tasks.extend(squares::SCULPTURES.map(Task::Sculpture));
    tasks
}

impl DecorationsBuilder {
    /// Следующее украшение. Готовое отдаёт один раз, когда всё построено.
    pub fn step(&mut self, city: &City, around: &Surroundings) -> Option<Decorations> {
        let tasks = self.tasks.get_or_insert_with(|| plan(city));
        let Some(task) = tasks.pop_front() else {
            return Some(std::mem::take(&mut self.garland).finish());
        };
        match task {
            Task::Nevsky(span) => {
                let is_hung = nevsky::add_nevsky_garland(&mut self.garland, &span, self.nevsky_hung, around.is_blocked);
                self.nevsky_hung += u32::from(is_hung);
            }
            Task::Side(strand) => nevsky::add_side_strand(&mut self.garland, &strand, around.is_blocked),
            Task::PalaceTent => squares::add_palace_tent(&mut self.garland),
            Task::LightTunnel => squares::add_light_tunnel(&mut self.garland),
            Task::Fir([x, y], height) => {
                if let Some(place) = (around.free_spot)(x, y, height * 0.3 + 1.5) {
                    squares::add_fir_tree(&mut self.garland, place, height);
                }
            }
            Task::Sculpture([x, y]) => {
                if let Some(place) = (around.free_spot)(x, y, 7.) {
                    squares::add_sculpture(&mut self.garland, place, self.sculptures_built);
                    self.sculptures_built += 1;
                }
            }
        }
        None
    }
}

/// Украшения на сцене: лампочки, столбы с проводами и гирлянды деревьев.
#[derive(Debug)]
pub struct NewYearLights {
    bulbs: NodeKey,
    supports: MeshKey,
    trees: [TreeLights; TREE_KINDS],
    brightness: Uniform,
    /// где и при каком наборе плиток развешаны гирлянды
    hung_at: Option<(Vec2, u32)>,
}

#[derive(Clone, Copy, Debug)]
struct TreeLights {
    node: NodeKey,
    geometry: GeometryKey,
}

fn points(scene: &mut Scene, geometry: GeometryKey, material: MaterialKey) -> NodeKey {
    let node = Node::points(geometry, material).fixed().with(|node| node.render_order = 3.);
    scene.store.add_child(scene.extras, node)
}

/// Столбы, провода, ёлки и подставки одной сеткой.
fn add_supports(scene: &mut Scene, mesh: Mesh) -> MeshKey {
    let geometry = Geometry::new()
        .with("aP", Attribute::vertices(mesh.positions, 4))
        .with("aN", Attribute::vertices(mesh.normals, 4))
        .with("aK", Attribute::vertices(mesh.colors, 4))
        .with("aT", Attribute::vertices(mesh.uvs, 2))
        .with_index(mesh.indices);
    let geometry = scene.store.add_geometry(geometry);
    let uniforms = Uniforms::new().with("uO", Vec3::ZERO).with("uMat", Mat4::IDENTITY).with("uS", 1);
    let options = MaterialOptions { casts_shadow: false, is_reflected: false, ..MaterialOptions::with_defines("#define LM\n") };
    scene.add_mesh(geometry, (GENERIC_VERT, GENERIC_FRAG), &uniforms, &options)
}

impl NewYearLights {
    /// branches: ветки дерева каждой породы, у ели их нет.
    pub fn new(scene: &mut Scene, decorations: Decorations, branches: [&[Branch]; TREE_KINDS]) -> Self {
        let brightness = Uniform::new(0);
        let shaders = (TREE_GARLAND_VERT, TREE_GARLAND_FRAG);
        let uniforms = Uniforms::new().with_shared("uOn", &brightness);
        let column = |bulbs: &Bulbs, geometry: Geometry| {
            geometry
                .with("aP", Attribute::vertices(bulbs.places.clone(), 3))
                .with("aL", Attribute::vertices(bulbs.looks.clone(), 4).normalized())
        };
        let geometry = scene.store.add_geometry(column(&decorations.bulbs, Geometry::new()));
        let material = scene.create_material(shaders, &uniforms, &glowing());
        let bulbs = points(scene, geometry, material);
        let supports = add_supports(scene, decorations.mesh);
        let options = MaterialOptions { defines: "#define TR\n".to_owned(), ..glowing() };
        let material = scene.create_material(shaders, &uniforms, &options);
        let mut kind = 0..;
        let trees = branches.map(|branches| {
            let bulbs = tree_bulbs(kind.next().unwrap_or_default(), branches);
            let mut trees = column(&bulbs, Geometry::instanced())
                .with("iT", Attribute::instances(vec![0f32; TREES_AT_ONCE * 4], 4))
                .with("iH", Attribute::instances(vec![0f32; TREES_AT_ONCE * 2], 2));
            trees.instances = Some(0);
            let geometry = scene.store.add_geometry(trees);
            TreeLights { node: points(scene, geometry, material), geometry }
        });
        Self { bulbs, supports, trees, brightness, hung_at: None }
    }

    /// Горят ли украшения: зимой или пока на дворе праздник. night: насколько темно.
    pub fn show(&self, scene: &mut Scene, is_on: bool, night: f64) {
        scene.meshes[self.supports].is_on = is_on;
        let store = &mut scene.store;
        store[self.bulbs].is_visible = is_on;
        for TreeLights { node, geometry } in self.trees {
            store[node].is_visible = is_on && store[geometry].instances != Some(0);
        }
        if is_on {
            self.brightness.set(0.35 + 0.65 * night);
        }
    }

    /// Пора ли перевесить гирлянды на другие деревья: игрок отошёл или плитки вокруг поменялись.
    pub fn is_due(&self, eye: Vec2, tiles_version: u32) -> bool {
        self.hung_at.is_none_or(|(place, version)| length2(eye.x - place.x, eye.y - place.y) > 50. || version != tiles_version)
    }

    pub fn hang(&mut self, store: &mut Store, trees: &LitTrees, eye: Vec2, tiles_version: u32) {
        self.hung_at = Some((eye, tiles_version));
        for (kind, TreeLights { node, geometry }) in self.trees.into_iter().enumerate() {
            let (places, looks) = (&trees.places[kind], &trees.looks[kind]);
            for (name, numbers) in [("iT", places.concat()), ("iH", looks.concat())] {
                store[geometry].get(name).expect("столбец задан при сборке сетки").buffer.write(0, &numbers);
            }
            store[geometry].instances = Some(places.len());
            store[node].is_visible = !places.is_empty();
        }
    }
}
