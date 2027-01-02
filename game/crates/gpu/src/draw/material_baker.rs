use super::Renderer;
use crate::scene::{
    Blending, Geometry, Material, MaterialKey, Node, NodeKey, Sampling, Shape, Store, TargetKey, TargetOptions, TextureKey, Uniform,
    Uniforms, View,
};
use shared::math::{Color, Vec2, Vec4};
use std::collections::VecDeque;

const FLAT_LAYER: usize = 13;
const WET_LAYER: usize = 16;
const ORDER: [usize; 17] = [13, 3, 0, 4, 5, 2, 1, 6, 9, 8, 10, 12, 16, 7, 11, 14, 15];

/// Как испечь один слой узоров.
#[derive(Clone, Debug)]
pub struct Recipe {
    /// метров в плитке
    pub tile: f64,
    /// глубина рельефа
    pub depth: f64,
    /// сила затенения
    pub occlusion: f64,
    /// сила уклона
    pub slope: f64,
    /// готовый фрагментный шейдер слоя
    pub shader: String,
}

/// Шейдеры, общие для всех слоёв.
#[derive(Clone, Copy, Debug)]
pub struct BakeShaders {
    /// треугольник на весь экран
    pub vertex: &'static str,
    /// превращает высоты в уклоны и затенение
    pub slopes: &'static str,
}

/// Печёт слои узоров (штукатурка, гранит, асфальт) по одному за вызов.
#[derive(Debug)]
pub struct MaterialBaker {
    recipes: Vec<Recipe>,
    vertex: &'static str,
    mesh: NodeKey,
    slopes: MaterialKey,
    layers: Vec<Option<MaterialKey>>,
    size: Uniform,
    strength: Uniform,
    height: Uniform,
    baked: Option<TargetKey>,
    heights: Option<TargetKey>,
    queue: VecDeque<usize>,
}

fn create_material(vertex: &str, fragment: &str, [size, strength, height]: [&Uniform; 3]) -> Material {
    let uniforms = Uniforms::new().with_shared("uZ", size).with_shared("uK", strength).with_shared("tH", height);
    Material::new(vertex, fragment).with_uniforms(uniforms).flat().with(|material| material.blending = Blending::None)
}

impl MaterialBaker {
    /// Рецепты идут в порядке слоёв, их семнадцать.
    pub fn new(store: &mut Store, shaders: BakeShaders, recipes: Vec<Recipe>) -> Self {
        let (size, strength, height) = (Uniform::new(Vec2::ZERO), Uniform::new(Vec4::ZERO), Uniform::new(None::<TextureKey>));
        let slopes = store.add_material(create_material(shaders.vertex, shaders.slopes, [&size, &strength, &height]));
        let mut triangle = Geometry::new();
        triangle.set_draw_range(0, 3);
        let triangle = store.add_geometry(triangle);
        let mesh = store.add_node(Node::mesh(triangle, slopes).with(|mesh| mesh.is_culled = false));
        let layers = vec![None; recipes.len()];
        let (baked, heights, queue) = (None, None, VecDeque::new());
        Self { recipes, vertex: shaders.vertex, mesh, slopes, layers, size, strength, height, baked, heights, queue }
    }

    fn draw(&self, renderer: &mut Renderer, store: &mut Store, material: MaterialKey, target: TargetKey, layer: u32) {
        store[self.mesh].set_material(material);
        renderer.set_target(store, Some(target), layer);
        renderer.render_list(store, &[self.mesh], &View::default());
    }

    fn create_targets(&mut self, renderer: &mut Renderer, store: &mut Store, pixels: u32) {
        for old in [self.baked.take(), self.heights.take()].into_iter().flatten() {
            store.remove_target(old);
        }
        let count = self.recipes.len() as u32;
        let (shape, sampling) = (Shape::Layers(count), Sampling::SMOOTH.repeated());
        let baked = store.add_target(pixels, pixels, TargetOptions { shape, sampling, has_mips: true, ..TargetOptions::default() });
        let sampling = Sampling::NEAREST.repeated();
        self.heights = Some(store.add_target(pixels, pixels, TargetOptions { sampling, ..TargetOptions::default() }));
        for layer in 0..count {
            let alpha = if layer as usize == WET_LAYER { 1. } else { 0.5 };
            renderer.set_target(store, Some(baked), layer);
            // рендер сам умножит цвет на прозрачность
            renderer.set_clear_color(Color::new(0.5 / alpha, 0.5 / alpha, 1. / alpha), alpha);
            renderer.clear();
        }
        self.baked = Some(baked);
    }

    /// Начинает заново, если размер сменился.
    pub fn start(&mut self, renderer: &mut Renderer, store: &mut Store, pixels: u32, anisotropy: u16) {
        if self.baked.is_none_or(|baked| store[baked].width() != pixels) {
            self.create_targets(renderer, store, pixels);
            self.size.set(Vec2::new(f64::from(pixels), 0.));
            self.queue = ORDER.into();
        }
        self.set_anisotropy(store, anisotropy);
    }

    /// Печёт один слой и отдаёт картинку со всеми; None: печь больше нечего.
    pub fn step(&mut self, renderer: &mut Renderer, store: &mut Store) -> Option<TextureKey> {
        let (baked, heights) = (self.baked?, self.heights?);
        let layer = self.queue.pop_front()?;
        let Recipe { tile, depth, occlusion, slope, shader } = &self.recipes[layer];
        self.size.set(Vec2::new(f64::from(store[baked].width()), *depth));
        let material = *self.layers[layer]
            .get_or_insert_with(|| store.add_material(create_material(self.vertex, shader, [&self.size, &self.strength, &self.height])));
        if layer == FLAT_LAYER {
            self.draw(renderer, store, material, baked, layer as u32);
        } else {
            self.draw(renderer, store, material, heights, 0);
            self.strength.set(Vec4::new(*tile, *occlusion, *slope, 0.));
            self.height.set(store[heights].color);
            self.draw(renderer, store, self.slopes, baked, layer as u32);
        }
        Some(store[baked].color)
    }

    /// Сколько слоёв ещё не испечено.
    pub fn left(&self) -> usize {
        self.queue.len()
    }

    /// Стопка, в которую печём; None: ещё не начинали.
    pub fn target(&self) -> Option<TargetKey> {
        self.baked
    }

    pub fn texture(&self, store: &Store) -> Option<TextureKey> {
        self.baked.map(|baked| store[baked].color)
    }

    pub fn set_anisotropy(&self, store: &mut Store, anisotropy: u16) {
        if let Some(texture) = self.texture(store) {
            store[texture].sampling.anisotropy = anisotropy;
        }
    }
}
