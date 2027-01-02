//! Снимки деревьев с пяти сторон: из них собраны плоские деревья вдали.

use gpu::draw::Renderer;
use gpu::scene::{Buffer, DepthKind, Node, NodeKey, Sampling, Store, TargetKey, TargetOptions, Uniform, Uniforms, View};
use gpu::shaders::engine::page::props::shaders::{TREE_FRAG, TREE_VERT};
use render::materials::MaterialOptions;
use render::scene::Scene;
use render::stage::Stage;
use shared::js;
use shared::math::{Color, Mat4, Vec3, Vec4};

use super::culling::PlantModel;
use super::trees::TREE_SPECIES;

/// На какой высоте над горизонтом стоит съёмка, в градусах.
const ELEVATIONS: [f64; 5] = [8.0, 8.0, 40.0, 40.0, 80.0];
const COLUMNS: u32 = 8;
const ROWS: u32 = 4;

/// Атлас снимков.
#[derive(Debug)]
pub(super) struct ImpostorAtlas {
    /// картинка атласа; пусто, пока не снят
    pub picture: Uniform,
    pub target: Option<TargetKey>,
    /// зимний ли снимок
    is_winter: Option<bool>,
    frame_side: u32,
    matrix: Uniform,
    scene: NodeKey,
    trees: Vec<NodeKey>,
}

/// Матрица съёмки дерева: середина и радиус кроны.
fn frame_matrix(side: usize, [center, radius]: [f64; 2]) -> Mat4 {
    let elevation = ELEVATIONS[side] * std::f64::consts::PI / 180.0;
    let azimuth = if side % 2 == 1 { 1.7 } else { 0.0 };
    let ahead = Vec3::new(js::sin(azimuth) * js::cos(elevation), js::sin(elevation), js::cos(azimuth) * js::cos(elevation));
    let right = Vec3::new(0.0, 1.0, 0.0).cross(ahead).normalized();
    let up = ahead.cross(right);
    let scale = 0.98 / radius;
    let row = |axis: Vec3, scale: f64| [axis.x * scale, axis.y * scale, axis.z * scale, -axis.y * scale * center];
    let rows = [row(right, scale), row(up, scale), row(ahead, -scale * 0.5), [0.0, 0.0, 0.0, 1.0]];
    Mat4 { elements: std::array::from_fn(|at| rows[at % 4][at / 4]) }
}

impl ImpostorAtlas {
    pub fn new(scene: &mut Scene, models: &[PlantModel], tree_uniforms: &Uniforms, is_small: bool) -> Self {
        let matrix = Uniform::new(Mat4::IDENTITY);
        let mut uniforms = tree_uniforms.clone();
        uniforms.insert("uBk", matrix.clone());
        let material = scene.create_material((TREE_VERT, TREE_FRAG), &uniforms, &MaterialOptions::with_defines("#define BAKE\n"));
        let studio = scene.store.add_node(Node::scene());
        let trees = (0..TREE_SPECIES)
            .map(|species| {
                let places = Buffer::instances(vec![0f32; 4], 4);
                let params = Buffer::instances(vec![10f32, 0.0, species as f32, 0.31], 4);
                let geometry = scene.store.add_geometry(models[species].with_copies(false, &places, &params));
                let node = Node::mesh(geometry, material).fixed().with(|node| (node.is_visible, node.is_culled) = (false, false));
                scene.store.add_child(studio, node)
            })
            .collect();
        Self {
            picture: Uniform::new(None),
            target: None,
            is_winter: None,
            frame_side: if is_small { 128 } else { 256 },
            matrix,
            scene: studio,
            trees,
        }
    }

    pub fn is_baked(&self) -> bool {
        self.is_winter.is_some()
    }

    pub fn is_for(&self, is_winter: bool) -> bool {
        self.is_winter == Some(is_winter)
    }

    /// Снимает все породы заново. spheres: середина и радиус крон; lod: дальности деревьев.
    pub fn bake(&mut self, stage: &mut Stage, spheres: &[[f64; 2]], lod: &Uniform, is_winter: bool) {
        let Stage { renderer, scene } = stage;
        let store = &mut scene.store;
        let side = self.frame_side;
        if let Some(target) = self.target.take() {
            store.remove_target(target);
        }
        let options = TargetOptions {
            sampling: Sampling::SMOOTH.with_anisotropy(2),
            depth: DepthKind::Buffer,
            is_smooth: true,
            has_mips: true,
            ..TargetOptions::default()
        };
        let target = store.add_target(side * COLUMNS, side * ROWS, options);
        self.target = Some(target);
        let (previous, (color, alpha)) = (renderer.target(), renderer.clear_color());
        renderer.set_target(store, Some(target), 0);
        renderer.set_clear_color(Color::BLACK, 0.0);
        renderer.clear();
        let distances = lod.vec3();
        lod.set(Vec3::new(1e6, distances.y, distances.z));
        for (species, &sphere) in spheres.iter().enumerate() {
            self.show_only(store, species);
            for view in 0..ELEVATIONS.len() {
                let frame = (species * ELEVATIONS.len() + view) as u32;
                self.matrix.set(frame_matrix(view, sphere));
                let [x, y, side] = [frame % COLUMNS * side, frame / COLUMNS * side, side].map(f64::from);
                store[target].viewport = Vec4::new(x, y, side, side);
                self.shoot(renderer, store, target);
            }
        }
        lod.set(distances);
        renderer.set_target(store, previous, 0);
        renderer.set_clear_color(color, alpha);
        self.picture.set(store[target].color);
        self.is_winter = Some(is_winter);
    }

    fn show_only(&self, store: &mut Store, species: usize) {
        for (at, &tree) in self.trees.iter().enumerate() {
            store[tree].is_visible = at == species;
        }
    }

    fn shoot(&self, renderer: &mut Renderer, store: &mut Store, target: TargetKey) {
        renderer.set_target(store, Some(target), 0);
        renderer.render(store, self.scene, &View::default());
    }

    /// Разбирает шейдеры заранее.
    pub fn warm(&self, renderer: &mut Renderer, store: &Store) {
        renderer.warm(store, self.scene);
    }
}
