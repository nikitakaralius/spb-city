//! Рисование одним треугольником во весь экран.

use gpu::draw::Renderer;
use gpu::scene::{Attribute, Geometry, GeometryKey, Material, MaterialKey, Node, NodeKey, Store, TargetKey, Uniforms, View};
use gpu::shaders::engine::page::shaders::postprocess::SCREEN_VERT;

/// Треугольник, который закрывает весь экран, и сцена с ним одним.
#[derive(Debug)]
pub struct ScreenPass {
    scene: NodeKey,
    triangle: NodeKey,
    geometry: GeometryKey,
}

/// Материал прохода: без глубины, с общей вершинной частью.
pub fn screen_material(fragment: &str, uniforms: Uniforms) -> Material {
    Material::new(SCREEN_VERT, fragment).with_uniforms(uniforms).flat()
}

impl ScreenPass {
    pub fn new(store: &mut Store) -> Self {
        let corners = vec![-1f32, -1., 0., 3., -1., 0., -1., 3., 0.];
        let geometry = store.add_geometry(Geometry::new().with("position", Attribute::vertices(corners, 3)));
        let scene = store.add_node(Node::scene());
        let empty = store.add_material(Material::new("", ""));
        let triangle = store.add_child(scene, Node::mesh(geometry, empty).fixed());
        Self { scene, triangle, geometry }
    }

    /// Рисует поверх того, что в картинке уже есть. Без картинки рисует на экран.
    pub fn draw(&self, renderer: &mut Renderer, store: &mut Store, material: MaterialKey, target: Option<TargetKey>) {
        store[self.triangle].set_material(material);
        renderer.set_target(store, target, 0);
        renderer.render(store, self.scene, &View::default());
    }

    /// Рисует один слой стопки или объёма.
    pub fn draw_layer(&self, renderer: &mut Renderer, store: &mut Store, material: MaterialKey, target: TargetKey, layer: u32) {
        store[self.triangle].set_material(material);
        renderer.set_target(store, Some(target), layer);
        renderer.render(store, self.scene, &View::default());
    }

    /// Рисует на картинке, но старое содержимое не нужно.
    pub fn draw_fresh(&self, renderer: &mut Renderer, store: &mut Store, material: MaterialKey, target: Option<TargetKey>) {
        store[self.triangle].set_material(material);
        renderer.set_target(store, target, 0);
        if target.is_some() {
            renderer.forget_color();
        }
        renderer.render(store, self.scene, &View::default());
    }

    /// Разбирает шейдеры материала заранее.
    pub fn warm(&self, renderer: &mut Renderer, store: &mut Store, material: MaterialKey) {
        let node = store.add_node(Node::mesh(self.geometry, material));
        renderer.warm(store, node);
        store.remove_node(node);
    }
}
