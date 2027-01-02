use crate::materials::MaterialOptions;
use crate::scene::Scene;
use gpu::scene::{Attribute, Blend, Blending, Buffer, Geometry, GeometryKey, MaterialKey, Node, NodeKey, Store};
use gpu::{BlendFactor, BlendOperation};

/// Свет складывается с картинкой, а не закрывает её.
pub(super) const GLOW: Blending =
    Blending::Custom(Blend { source: BlendFactor::One, target: BlendFactor::One, operation: BlendOperation::Add, alpha: None });

pub(crate) fn glowing() -> MaterialOptions {
    MaterialOptions { is_transparent: true, depth_write: false, blending: GLOW, ..MaterialOptions::default() }
}

/// После отправки в видеокарту числа больше не нужны.
pub(super) fn once(attribute: Attribute) -> Attribute {
    Attribute { buffer: attribute.buffer.freed_after_upload(), ..attribute }
}

/// Прямоугольник от -1 до 1, который рисуют много раз.
pub(super) fn repeated(corners: &[f32], size: usize, index: Vec<u16>) -> Geometry {
    Geometry::instanced().with("position", Attribute::vertices(corners.to_vec(), size)).with_index(index)
}

pub(super) fn buffer_of(store: &Store, geometry: GeometryKey, name: &str) -> Buffer {
    store[geometry].get(name).expect("столбец задан при сборке сетки").buffer.clone()
}

/// Огни, которые видны только ночью.
#[derive(Debug, Default)]
pub(super) struct LightScene {
    lights: Vec<NodeKey>,
}

impl LightScene {
    fn add(&mut self, scene: &mut Scene, node: Node, order: f64) -> NodeKey {
        let node = add_hidden(scene, node, order);
        self.lights.push(node);
        node
    }

    pub fn add_points(&mut self, scene: &mut Scene, geometry: GeometryKey, material: MaterialKey, order: f64) -> NodeKey {
        self.add(scene, Node::points(geometry, material), order)
    }

    pub fn add_mesh(&mut self, scene: &mut Scene, geometry: GeometryKey, material: MaterialKey, order: f64) -> NodeKey {
        self.add(scene, Node::mesh(geometry, material), order)
    }

    pub fn show(&self, store: &mut Store, is_night: bool) {
        for &light in &self.lights {
            store[light].is_visible = is_night;
        }
    }
}

/// Добавляет неподвижный узел, пока невидимый.
pub(super) fn add_hidden(scene: &mut Scene, node: Node, order: f64) -> NodeKey {
    let node = node.fixed().with(|node| {
        node.render_order = order;
        node.is_visible = false;
    });
    scene.store.add_child(scene.extras, node)
}
