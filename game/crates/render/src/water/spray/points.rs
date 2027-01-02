use crate::materials::{MaterialOptions, ShaderText};
use crate::scene::Scene;
use gpu::scene::{Geometry, Node, NodeKey, Uniforms};

/// Добавляет в сцену прозрачные точки. Показывают их только в проходе игрока.
pub(super) fn add_points(scene: &mut Scene, geometry: Geometry, shaders: (ShaderText, ShaderText)) -> NodeKey {
    let options = MaterialOptions { is_transparent: true, depth_write: false, ..MaterialOptions::default() };
    let material = scene.create_material(shaders, &Uniforms::new(), &options);
    let geometry = scene.store.add_geometry(geometry);
    add_hidden(scene, Node::points(geometry, material), 4.0)
}

pub(super) fn add_hidden(scene: &mut Scene, node: Node, order: f64) -> NodeKey {
    let node = node.fixed().with(|node| {
        node.render_order = order;
        node.is_visible = false;
    });
    scene.store.add_child(scene.extras, node)
}
